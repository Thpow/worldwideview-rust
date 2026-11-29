#![forbid(unsafe_code)]

//! Rust translation of the upstream plugin registry/manager, polling, and cache runtime.

use chrono::{DateTime, Utc};
use futures_util::future::BoxFuture;
use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use tokio::sync::{broadcast, Mutex};
use tokio::task::JoinHandle;
use wwv_core::{GeoEntity, PluginManifest};
use wwv_plugin_sdk::{Edition, PluginContext, PluginError, TimeRange, WorldPlugin};

pub type SharedPlugin = Arc<Mutex<Box<dyn WorldPlugin>>>;
pub type PollingCallback =
    Arc<dyn Fn() -> BoxFuture<'static, Result<(), PluginError>> + Send + Sync>;

#[derive(Debug, Clone)]
pub enum PluginRuntimeEvent {
    PluginRegistered {
        plugin_id: String,
        default_interval: u64,
    },
    PluginUnregistered {
        plugin_id: String,
    },
    DataUpdated {
        plugin_id: String,
        entities: Vec<GeoEntity>,
    },
    LayerToggled {
        plugin_id: String,
        enabled: bool,
    },
    LayerLoadingChanged {
        plugin_id: String,
        loading: bool,
    },
    PluginError {
        plugin_id: Option<String>,
        message: String,
    },
}

#[derive(Clone)]
pub struct RuntimeEventBus {
    sender: broadcast::Sender<PluginRuntimeEvent>,
}

impl Default for RuntimeEventBus {
    fn default() -> Self {
        let (sender, _) = broadcast::channel(512);
        Self { sender }
    }
}

impl RuntimeEventBus {
    pub fn emit(&self, event: PluginRuntimeEvent) {
        let _ = self.sender.send(event);
    }

    pub fn subscribe(&self) -> broadcast::Receiver<PluginRuntimeEvent> {
        self.sender.subscribe()
    }
}

#[derive(Debug, Clone)]
struct CacheEntry {
    entities: Vec<GeoEntity>,
    timestamp: DateTime<Utc>,
    ttl_ms: u64,
}

/// Memory tier of upstream CacheLayer. Browser IndexedDB persistence is a
/// frontend concern; server-side persistence belongs behind a storage trait in
/// the persistence translation wave.
#[derive(Clone, Default)]
pub struct CacheLayer {
    entries: Arc<RwLock<HashMap<String, CacheEntry>>>,
}

impl CacheLayer {
    pub fn set(&self, plugin_id: &str, entities: Vec<GeoEntity>, ttl_ms: u64) {
        self.entries.write().expect("cache poisoned").insert(
            plugin_id.into(),
            CacheEntry {
                entities,
                timestamp: Utc::now(),
                ttl_ms,
            },
        );
    }

    pub fn get(&self, plugin_id: &str) -> Option<Vec<GeoEntity>> {
        let mut entries = self.entries.write().expect("cache poisoned");
        let expired = entries.get(plugin_id).is_some_and(|entry| {
            let age = Utc::now()
                .signed_duration_since(entry.timestamp)
                .num_milliseconds();
            age > entry.ttl_ms as i64
        });
        if expired {
            entries.remove(plugin_id);
            return None;
        }
        entries.get(plugin_id).map(|entry| entry.entities.clone())
    }

    pub fn invalidate(&self, plugin_id: &str) {
        self.entries
            .write()
            .expect("cache poisoned")
            .remove(plugin_id);
    }

    pub fn clear(&self) {
        self.entries.write().expect("cache poisoned").clear();
    }
}

struct PollingTask {
    interval_ms: u64,
    callback: PollingCallback,
    handle: Option<JoinHandle<()>>,
    paused: Arc<std::sync::atomic::AtomicBool>,
}

/// Tokio translation of upstream PollingManager registration/start/stop/pause
/// semantics. Unlike browser `setInterval`, backoff is applied when scheduling
/// each subsequent run, which implements the documented exponential-backoff intent.
#[derive(Default)]
pub struct PollingManager {
    tasks: HashMap<String, PollingTask>,
}

impl PollingManager {
    pub fn register(&mut self, plugin_id: &str, interval_ms: u64, callback: PollingCallback) {
        self.tasks.insert(
            plugin_id.into(),
            PollingTask {
                interval_ms,
                callback,
                handle: None,
                paused: Arc::new(false.into()),
            },
        );
    }

    pub fn start(&mut self, plugin_id: &str) {
        let Some(task) = self.tasks.get_mut(plugin_id) else {
            return;
        };
        if task.handle.is_some() {
            return;
        }
        let callback = task.callback.clone();
        let paused = task.paused.clone();
        let interval_ms = task.interval_ms;
        task.handle = Some(tokio::spawn(async move {
            let mut error_count = 0u32;
            loop {
                if paused.load(std::sync::atomic::Ordering::Relaxed) {
                    tokio::time::sleep(std::time::Duration::from_millis(100)).await;
                    continue;
                }
                match callback().await {
                    Ok(()) => error_count = 0,
                    Err(err) => {
                        error_count = error_count.saturating_add(1);
                        tracing::warn!(error = %err, error_count, "plugin polling callback failed");
                    }
                }
                if interval_ms == 0 {
                    break;
                }
                let backoff = if error_count == 0 {
                    interval_ms
                } else {
                    interval_ms
                        .saturating_mul(2u64.saturating_pow(error_count.min(20)))
                        .min(60_000)
                };
                tokio::time::sleep(std::time::Duration::from_millis(backoff)).await;
            }
        }));
    }

    pub fn stop(&mut self, plugin_id: &str) {
        if let Some(task) = self.tasks.get_mut(plugin_id) {
            if let Some(handle) = task.handle.take() {
                handle.abort();
            }
        }
    }

    pub fn pause(&self, plugin_id: &str) {
        if let Some(task) = self.tasks.get(plugin_id) {
            task.paused
                .store(true, std::sync::atomic::Ordering::Relaxed);
        }
    }

    pub fn resume(&mut self, plugin_id: &str) {
        let needs_start = if let Some(task) = self.tasks.get_mut(plugin_id) {
            task.paused
                .store(false, std::sync::atomic::Ordering::Relaxed);
            task.handle.is_none()
        } else {
            false
        };
        if needs_start {
            self.start(plugin_id);
        }
    }

    pub fn unregister(&mut self, plugin_id: &str) {
        self.stop(plugin_id);
        self.tasks.remove(plugin_id);
    }

    pub fn stop_all(&mut self) {
        for task in self.tasks.values_mut() {
            if let Some(handle) = task.handle.take() {
                handle.abort();
            }
        }
    }
}

#[derive(Clone, Default)]
pub struct PluginRegistry {
    plugins: Arc<RwLock<HashMap<String, SharedPlugin>>>,
}

impl PluginRegistry {
    pub fn register(&self, plugin: SharedPlugin) -> bool {
        let mut plugins = self.plugins.write().expect("registry poisoned");
        let id = {
            // The lock is only needed for the id. This synchronous trait method
            // uses try_lock to avoid blocking arbitrary async callers.
            let guard = plugin.try_lock();
            match guard {
                Ok(plugin) => plugin.id().to_owned(),
                Err(_) => return false,
            }
        };
        if plugins.contains_key(&id) {
            return false;
        }
        plugins.insert(id, plugin);
        true
    }

    pub fn get(&self, plugin_id: &str) -> Option<SharedPlugin> {
        self.plugins
            .read()
            .expect("registry poisoned")
            .get(plugin_id)
            .cloned()
    }

    pub fn unregister(&self, plugin_id: &str) {
        self.plugins
            .write()
            .expect("registry poisoned")
            .remove(plugin_id);
    }

    pub fn has(&self, plugin_id: &str) -> bool {
        self.plugins
            .read()
            .expect("registry poisoned")
            .contains_key(plugin_id)
    }

    pub fn ids(&self) -> Vec<String> {
        self.plugins
            .read()
            .expect("registry poisoned")
            .keys()
            .cloned()
            .collect()
    }

    /// Mirrors upstream `getAll` — used by the PluginManager during init and
    /// by UI components rendering the full list of available data layers.
    pub fn get_all(&self) -> Vec<SharedPlugin> {
        self.plugins
            .read()
            .expect("registry poisoned")
            .values()
            .cloned()
            .collect()
    }

    /// Mirrors upstream `getByCategory` — powers categorical grouping in the
    /// layer dashboard.
    pub async fn get_by_category(&self, category: &str) -> Vec<SharedPlugin> {
        let mut matched = Vec::new();
        for plugin in self.get_all() {
            if plugin.lock().await.category() == category {
                matched.push(plugin);
            }
        }
        matched
    }
}

#[derive(Clone)]
pub struct ManagedState {
    pub enabled: bool,
    pub entities: Vec<GeoEntity>,
    pub time_range: TimeRange,
}

pub struct ManagedPlugin {
    pub plugin: SharedPlugin,
    pub state: Arc<RwLock<ManagedState>>,
    pub context: PluginContext,
}

/// Mirrors `routes.rs::normalize_engine_base_url`: strips a `/stream` suffix
/// and maps ws(s) scheme to http(s) so plugin contexts get the REST base.
fn normalize_engine_base_url(raw: &str) -> String {
    let trimmed = raw.trim().trim_end_matches('/');
    let lower = trimmed.to_ascii_lowercase();
    let http = if lower.starts_with("wss://") {
        format!("https://{}", &trimmed[6..])
    } else if lower.starts_with("ws://") {
        format!("http://{}", &trimmed[5..])
    } else {
        trimmed.to_owned()
    };
    http.strip_suffix("/stream")
        .map(str::to_owned)
        .unwrap_or(http)
}

/// Mirrors upstream `resolveEngineUrl`'s env chain for plugin contexts:
/// `WWV_DATA_ENGINE_URL` → `NEXT_PUBLIC_WWV_PLUGIN_DATA_ENGINE_URL` →
/// `http://localhost:{NEXT_PUBLIC_WWV_LOCAL_ENGINE_PORT|5000}` — the same
/// chain `routes.rs::engine_url` uses for server-side engine probing.
fn plugin_engine_url() -> String {
    if let Ok(raw) = std::env::var("WWV_DATA_ENGINE_URL") {
        if !raw.trim().is_empty() {
            return normalize_engine_base_url(&raw);
        }
    }
    if let Ok(raw) = std::env::var("NEXT_PUBLIC_WWV_PLUGIN_DATA_ENGINE_URL") {
        if !raw.trim().is_empty() {
            return normalize_engine_base_url(&raw);
        }
    }
    let port = std::env::var("NEXT_PUBLIC_WWV_LOCAL_ENGINE_PORT")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| "5000".into());
    format!("http://localhost:{port}")
}

fn emit_data_update(
    state: &Arc<RwLock<ManagedState>>,
    cache: &CacheLayer,
    events: &RuntimeEventBus,
    cache_max_age: u64,
    plugin_id: &str,
    entities: Vec<GeoEntity>,
) {
    state.write().expect("managed state poisoned").entities = entities.clone();
    cache.set(plugin_id, entities.clone(), cache_max_age);
    events.emit(PluginRuntimeEvent::DataUpdated {
        plugin_id: plugin_id.into(),
        entities,
    });
    events.emit(PluginRuntimeEvent::LayerLoadingChanged {
        plugin_id: plugin_id.into(),
        loading: false,
    });
}

pub struct PluginManager {
    plugins: HashMap<String, ManagedPlugin>,
    loaded_manifests: HashMap<String, PluginManifest>,
    pub registry: PluginRegistry,
    pub polling: PollingManager,
    pub cache: CacheLayer,
    pub events: RuntimeEventBus,
    cache_max_age: u64,
}

impl Default for PluginManager {
    fn default() -> Self {
        Self {
            plugins: HashMap::new(),
            loaded_manifests: HashMap::new(),
            registry: PluginRegistry::default(),
            polling: PollingManager::default(),
            cache: CacheLayer::default(),
            events: RuntimeEventBus::default(),
            cache_max_age: 3_600_000,
        }
    }
}

impl PluginManager {
    pub async fn register_plugin(
        &mut self,
        plugin: Box<dyn WorldPlugin>,
    ) -> Result<(), PluginError> {
        let plugin_id = plugin.id().to_owned();
        if self.plugins.contains_key(&plugin_id) {
            return Ok(());
        }
        let shared: SharedPlugin = Arc::new(Mutex::new(plugin));
        let state = Arc::new(RwLock::new(ManagedState {
            enabled: false,
            entities: vec![],
            time_range: TimeRange {
                start: Utc::now() - chrono::Duration::hours(24),
                end: Utc::now(),
            },
        }));

        let update_plugin = plugin_id.clone();
        let error_plugin = plugin_id.clone();
        let update_events = self.events.clone();
        let error_events = self.events.clone();
        let cache_for_update = self.cache.clone();
        let state_for_update = state.clone();
        let cache_age = self.cache_max_age;
        let context = PluginContext {
            api_base_url: plugin_engine_url(),
            get_engine_url: Arc::new(plugin_engine_url),
            env: std::env::vars()
                .filter(|(key, _)| key.starts_with("NEXT_PUBLIC_WWV_PLUGIN_"))
                .map(|(key, value)| (key.replace("NEXT_PUBLIC_WWV_PLUGIN_", ""), value))
                .collect(),
            edition: Edition::Local,
            time_range: state
                .read()
                .expect("managed state poisoned")
                .time_range
                .clone(),
            on_data_update: Arc::new(move |entities| {
                emit_data_update(
                    &state_for_update,
                    &cache_for_update,
                    &update_events,
                    cache_age,
                    &update_plugin,
                    entities,
                )
            }),
            on_error: Arc::new(move |err| {
                error_events.emit(PluginRuntimeEvent::PluginError {
                    plugin_id: Some(error_plugin.clone()),
                    message: err.to_string(),
                });
            }),
            get_plugin_settings: Arc::new(|_| None),
            is_playback_mode: Arc::new(|| false),
            get_current_time: Arc::new(Utc::now),
        };

        let plugin_for_init = shared.clone();
        if let Err(err) = plugin_for_init
            .lock()
            .await
            .initialize(context.clone())
            .await
        {
            tracing::warn!(plugin = %plugin_id, error = %err, "plugin initialization failed");
        }

        self.events.emit(PluginRuntimeEvent::PluginRegistered {
            plugin_id: plugin_id.clone(),
            default_interval: shared.lock().await.get_polling_interval(),
        });

        let poll_plugin = shared.clone();
        let poll_state = state.clone();
        let poll_cache = self.cache.clone();
        let poll_events = self.events.clone();
        let poll_id = plugin_id.clone();
        self.polling.register(
            &plugin_id,
            shared.lock().await.get_polling_interval(),
            Arc::new(move || {
                let plugin = poll_plugin.clone();
                let state = poll_state.clone();
                let cache = poll_cache.clone();
                let events = poll_events.clone();
                let plugin_id = poll_id.clone();
                Box::pin(async move {
                    let (enabled, time_range) = {
                        let guard = state.read().expect("managed state poisoned");
                        (guard.enabled, guard.time_range.clone())
                    };
                    if !enabled {
                        return Ok(());
                    }
                    match plugin.lock().await.fetch(&time_range).await {
                        Ok(entities) => {
                            emit_data_update(
                                &state, &cache, &events, cache_age, &plugin_id, entities,
                            );
                            Ok(())
                        }
                        Err(err) => {
                            events.emit(PluginRuntimeEvent::LayerLoadingChanged {
                                plugin_id: plugin_id.clone(),
                                loading: false,
                            });
                            events.emit(PluginRuntimeEvent::PluginError {
                                plugin_id: Some(plugin_id),
                                message: err.to_string(),
                            });
                            Err(err)
                        }
                    }
                }) as BoxFuture<'static, Result<(), PluginError>>
            }),
        );

        self.registry.register(shared.clone());
        self.plugins.insert(
            plugin_id,
            ManagedPlugin {
                plugin: shared,
                state,
                context,
            },
        );
        Ok(())
    }

    pub async fn enable_plugin(&mut self, plugin_id: &str) {
        let Some(managed) = self.plugins.get_mut(plugin_id) else {
            return;
        };
        managed
            .state
            .write()
            .expect("managed state poisoned")
            .enabled = true;
        self.events.emit(PluginRuntimeEvent::LayerLoadingChanged {
            plugin_id: plugin_id.into(),
            loading: true,
        });
        if let Some(cached) = self.cache.get(plugin_id) {
            managed
                .state
                .write()
                .expect("managed state poisoned")
                .entities = cached.clone();
            self.events.emit(PluginRuntimeEvent::DataUpdated {
                plugin_id: plugin_id.into(),
                entities: cached,
            });
        }
        self.polling.start(plugin_id);
        self.events.emit(PluginRuntimeEvent::LayerToggled {
            plugin_id: plugin_id.into(),
            enabled: true,
        });
    }

    pub fn disable_plugin(&mut self, plugin_id: &str) {
        let Some(managed) = self.plugins.get_mut(plugin_id) else {
            return;
        };
        {
            let mut guard = managed.state.write().expect("managed state poisoned");
            guard.enabled = false;
            guard.entities.clear();
        }
        self.polling.stop(plugin_id);
        self.events.emit(PluginRuntimeEvent::LayerToggled {
            plugin_id: plugin_id.into(),
            enabled: false,
        });
        self.events.emit(PluginRuntimeEvent::DataUpdated {
            plugin_id: plugin_id.into(),
            entities: vec![],
        });
    }

    /// Mirrors upstream `togglePlugin` — convenience for UI switch components
    /// in the Layers/Marketplace panels.
    pub async fn toggle_plugin(&mut self, plugin_id: &str) {
        let Some(managed) = self.plugins.get(plugin_id) else {
            return;
        };
        if managed
            .state
            .read()
            .expect("managed state poisoned")
            .enabled
        {
            self.disable_plugin(plugin_id);
        } else {
            self.enable_plugin(plugin_id).await;
        }
    }

    pub fn unregister_plugin(&mut self, plugin_id: &str) {
        self.disable_plugin(plugin_id);
        self.plugins.remove(plugin_id);
        self.registry.unregister(plugin_id);
        self.cache.invalidate(plugin_id);
        self.polling.unregister(plugin_id);
        self.events.emit(PluginRuntimeEvent::PluginUnregistered {
            plugin_id: plugin_id.into(),
        });
    }

    pub async fn fetch_for_plugin(
        &mut self,
        plugin_id: &str,
        time_range: TimeRange,
    ) -> Result<(), PluginError> {
        let Some(managed) = self.plugins.get_mut(plugin_id) else {
            return Ok(());
        };
        if !managed
            .state
            .read()
            .expect("managed state poisoned")
            .enabled
        {
            return Ok(());
        }
        managed
            .state
            .write()
            .expect("managed state poisoned")
            .time_range = time_range.clone();
        let entities = managed.plugin.lock().await.fetch(&time_range).await?;
        emit_data_update(
            &managed.state,
            &self.cache,
            &self.events,
            self.cache_max_age,
            plugin_id,
            entities,
        );
        Ok(())
    }

    pub fn get_entities(&self, plugin_id: &str) -> Vec<GeoEntity> {
        self.plugins
            .get(plugin_id)
            .map(|managed| {
                managed
                    .state
                    .read()
                    .expect("managed state poisoned")
                    .entities
                    .clone()
            })
            .unwrap_or_default()
    }

    pub fn get_all_entities(&self) -> Vec<GeoEntity> {
        self.plugins
            .values()
            .filter(|managed| {
                managed
                    .state
                    .read()
                    .expect("managed state poisoned")
                    .enabled
            })
            .flat_map(|managed| {
                managed
                    .state
                    .read()
                    .expect("managed state poisoned")
                    .entities
                    .clone()
            })
            .collect()
    }

    pub fn set_cache_max_age(&mut self, age_ms: u64) {
        self.cache_max_age = age_ms;
    }

    pub fn register_manifest(&mut self, manifest: PluginManifest) {
        self.loaded_manifests.insert(manifest.id.clone(), manifest);
    }

    pub fn get_manifest(&self, plugin_id: &str) -> Option<&PluginManifest> {
        self.loaded_manifests.get(plugin_id)
    }

    /// Mirrors upstream `getPlugin`/`getAllPlugins`/`getEnabledPlugins`
    /// accessors used by rendering components to inspect plugin state.
    pub fn get_plugin(&self, plugin_id: &str) -> Option<&ManagedPlugin> {
        self.plugins.get(plugin_id)
    }

    pub fn get_all_plugins(&self) -> Vec<&ManagedPlugin> {
        self.plugins.values().collect()
    }

    pub fn get_enabled_plugins(&self) -> Vec<&ManagedPlugin> {
        self.plugins
            .values()
            .filter(|managed| {
                managed
                    .state
                    .read()
                    .expect("managed state poisoned")
                    .enabled
            })
            .collect()
    }

    /// Mirrors upstream `updateTimeRange`: applies a new time range to every
    /// enabled plugin and fetches — individual failures settle without
    /// aborting the rest (upstream `Promise.allSettled` semantics).
    pub async fn update_time_range(&mut self, time_range: TimeRange) {
        let ids: Vec<String> = self
            .plugins
            .iter()
            .filter(|(_, managed)| {
                managed
                    .state
                    .read()
                    .expect("managed state poisoned")
                    .enabled
            })
            .map(|(plugin_id, _)| plugin_id.clone())
            .collect();
        for plugin_id in ids {
            let _ = self.fetch_for_plugin(&plugin_id, time_range.clone()).await;
        }
    }

    /// Mirrors upstream `loadFromManifest` for declarative manifests:
    /// validates the manifest, instantiates a `DeclarativePlugin`, records the
    /// manifest, and registers it. Manifests carrying an `entry` URL cannot be
    /// instantiated natively — upstream resolves them via dynamic `import()`
    /// in the browser (`loadBundlePlugin`).
    pub async fn load_from_manifest(
        &mut self,
        manifest: PluginManifest,
    ) -> Result<(), PluginError> {
        manifest
            .validate()
            .map_err(|err| PluginError::InvalidManifest(err.to_string()))?;
        if let Some(entry) = manifest.entry.as_deref().filter(|entry| !entry.is_empty()) {
            return Err(PluginError::InvalidManifest(format!(
                "bundle entry `{entry}` requires a JS module loader; only declarative manifests can be instantiated natively"
            )));
        }
        self.register_manifest(manifest.clone());
        self.register_plugin(Box::new(wwv_plugin_sdk::DeclarativePlugin::new(manifest)))
            .await
    }

    pub async fn destroy(&mut self) {
        self.polling.stop_all();
        for managed in self.plugins.values_mut() {
            managed.plugin.lock().await.destroy();
        }
        self.plugins.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wwv_plugin_sdk::{CesiumEntityOptions, LayerConfig};

    struct TestPlugin;

    #[async_trait::async_trait]
    impl WorldPlugin for TestPlugin {
        fn id(&self) -> &str {
            "test"
        }
        fn name(&self) -> &str {
            "Test"
        }
        fn description(&self) -> &str {
            ""
        }
        fn category(&self) -> &str {
            "custom"
        }
        fn version(&self) -> &str {
            "1"
        }
        async fn fetch(&self, _range: &TimeRange) -> Result<Vec<GeoEntity>, PluginError> {
            Ok(vec![GeoEntity::new("e", "test", 1.0, 2.0, Utc::now())])
        }
        fn get_polling_interval(&self) -> u64 {
            0
        }
        fn get_layer_config(&self) -> LayerConfig {
            LayerConfig {
                color: "#fff".into(),
                icon_url: None,
                cluster_enabled: true,
                cluster_distance: 40,
                min_zoom_level: None,
                max_entities: None,
                disable_default_rendering: None,
            }
        }
        fn render_entity(&self, entity: &GeoEntity) -> CesiumEntityOptions {
            CesiumEntityOptions {
                entity_type: "point".into(),
                color: None,
                size: None,
                icon_url: None,
                rotation: None,
                outline_color: None,
                outline_width: None,
                label_text: entity.label.clone(),
                label_font: None,
                distance_display_condition: None,
                disable_depth_test_distance: None,
                icon_color: None,
                icon_scale: None,
                depth_bias: None,
                model_url: None,
                model_scale: None,
                model_min_pixel_size: None,
                model_heading_offset: None,
                trail_options: None,
                disable_manual_horizon_culling: None,
                disable_clustering: None,
            }
        }
    }

    #[test]
    fn cache_expires_entries() {
        let cache = CacheLayer::default();
        cache.set("x", vec![], 0);
        std::thread::sleep(std::time::Duration::from_millis(2));
        assert!(cache.get("x").is_none());
    }

    #[tokio::test]
    async fn manager_enables_fetches_and_disables_plugin() {
        let mut manager = PluginManager::default();
        manager.register_plugin(Box::new(TestPlugin)).await.unwrap();
        manager.enable_plugin("test").await;
        manager
            .fetch_for_plugin(
                "test",
                TimeRange {
                    start: Utc::now(),
                    end: Utc::now(),
                },
            )
            .await
            .unwrap();
        assert_eq!(manager.get_entities("test").len(), 1);
        manager.disable_plugin("test");
        assert!(manager.get_entities("test").is_empty());
    }

    fn declarative_manifest() -> PluginManifest {
        serde_json::from_value(serde_json::json!({
            "id": "decl-test",
            "name": "Declarative Test",
            "version": "1.0.0",
            "type": "data-layer",
            "format": "declarative",
            "trust": "built-in",
            "capabilities": ["data:own"],
            "category": "custom",
            "dataSource": {
                "url": "https://api.example.com/data",
                "method": "GET",
                "pollInterval": 60000,
                "format": "geojson"
            },
            "fieldMapping": {
                "id": "id",
                "latitude": "lat",
                "longitude": "lon",
                "label": "title"
            }
        }))
        .expect("manifest json")
    }

    // Mirrors upstream PluginManager.getPlugin/getAllPlugins/getEnabledPlugins:
    // enabled filtering drives the global rendering loop's layer set.
    #[tokio::test]
    async fn manager_plugin_accessors_reflect_enabled_state() {
        let mut manager = PluginManager::default();
        manager.register_plugin(Box::new(TestPlugin)).await.unwrap();
        assert!(manager.get_plugin("test").is_some());
        assert!(manager.get_plugin("missing").is_none());
        assert_eq!(manager.get_all_plugins().len(), 1);
        assert!(manager.get_enabled_plugins().is_empty());
        manager.enable_plugin("test").await;
        assert_eq!(manager.get_enabled_plugins().len(), 1);
    }

    // Mirrors upstream updateTimeRange: refetches every enabled plugin under
    // the new range and skips disabled ones.
    #[tokio::test]
    async fn update_time_range_fetches_enabled_plugins() {
        let mut manager = PluginManager::default();
        manager.register_plugin(Box::new(TestPlugin)).await.unwrap();
        manager
            .update_time_range(TimeRange {
                start: Utc::now(),
                end: Utc::now(),
            })
            .await;
        assert!(manager.get_entities("test").is_empty());
        manager.enable_plugin("test").await;
        manager
            .update_time_range(TimeRange {
                start: Utc::now(),
                end: Utc::now(),
            })
            .await;
        assert_eq!(manager.get_entities("test").len(), 1);
        assert_eq!(manager.get_all_entities().len(), 1);
    }

    // Mirrors upstream loadFromManifest: validates, instantiates a declarative
    // plugin, records the manifest, and registers it. Bundle manifests (with
    // `entry`) are rejected natively — upstream resolves them via dynamic
    // `import()` in the browser.
    #[tokio::test]
    async fn load_from_manifest_registers_declarative_plugin() {
        let mut manager = PluginManager::default();
        manager
            .load_from_manifest(declarative_manifest())
            .await
            .expect("load");
        assert!(manager.get_plugin("decl-test").is_some());
        assert!(manager.get_manifest("decl-test").is_some());
    }

    // Mirrors upstream PluginRegistry.getAll/getByCategory: full listing and
    // categorical grouping for the layer dashboard.
    #[tokio::test]
    async fn registry_lists_all_and_filters_by_category() {
        let registry = PluginRegistry::default();
        assert!(registry.register(Arc::new(Mutex::new(Box::new(TestPlugin)))));
        assert_eq!(registry.get_all().len(), 1);
        assert_eq!(registry.get_by_category("custom").await.len(), 1);
        assert!(registry.get_by_category("aviation").await.is_empty());
    }

    #[tokio::test]
    async fn load_from_manifest_rejects_bundle_entry() {
        let mut manifest = declarative_manifest();
        manifest.entry = Some("https://cdn.jsdelivr.net/npm/x/index.js".into());
        let mut manager = PluginManager::default();
        let err = manager
            .load_from_manifest(manifest)
            .await
            .expect_err("bundle entry must be rejected natively");
        assert!(err.to_string().contains("JS module loader"));
        assert!(manager.get_plugin("decl-test").is_none());
    }

    // Mirrors upstream registerPlugin: emits pluginRegistered with the
    // plugin's default polling interval; a same-id re-register is a no-op.
    #[tokio::test]
    async fn register_emits_registered_and_ignores_duplicates() {
        let mut manager = PluginManager::default();
        let mut events = manager.events.subscribe();
        manager.register_plugin(Box::new(TestPlugin)).await.unwrap();
        let mut saw_registered = false;
        while let Ok(event) = events.try_recv() {
            if let PluginRuntimeEvent::PluginRegistered {
                plugin_id,
                default_interval,
            } = event
            {
                assert_eq!(plugin_id, "test");
                assert_eq!(default_interval, 0);
                saw_registered = true;
            }
        }
        assert!(saw_registered);
        manager.register_plugin(Box::new(TestPlugin)).await.unwrap();
        assert_eq!(manager.get_all_plugins().len(), 1);
    }

    // Mirrors upstream enablePlugin: a warm cache emits dataUpdated before
    // polling kicks off.
    #[tokio::test]
    async fn enable_emits_cached_entities_before_polling() {
        let mut manager = PluginManager::default();
        manager.register_plugin(Box::new(TestPlugin)).await.unwrap();
        manager.cache.set(
            "test",
            vec![GeoEntity::new("e", "test", 1.0, 2.0, Utc::now())],
            60_000,
        );
        let mut events = manager.events.subscribe();
        manager.enable_plugin("test").await;
        let mut saw_cached_update = false;
        while let Ok(event) = events.try_recv() {
            if let PluginRuntimeEvent::DataUpdated {
                plugin_id,
                entities,
            } = event
            {
                assert_eq!(plugin_id, "test");
                assert_eq!(entities.len(), 1);
                saw_cached_update = true;
            }
        }
        assert!(saw_cached_update);
    }

    // Mirrors upstream togglePlugin: flips enabled across successive calls.
    #[tokio::test]
    async fn toggle_plugin_flips_enabled_state() {
        let mut manager = PluginManager::default();
        manager.register_plugin(Box::new(TestPlugin)).await.unwrap();
        assert!(
            !manager
                .get_plugin("test")
                .unwrap()
                .state
                .read()
                .unwrap()
                .enabled
        );
        manager.toggle_plugin("test").await;
        assert!(
            manager
                .get_plugin("test")
                .unwrap()
                .state
                .read()
                .unwrap()
                .enabled
        );
        manager.toggle_plugin("test").await;
        assert!(
            !manager
                .get_plugin("test")
                .unwrap()
                .state
                .read()
                .unwrap()
                .enabled
        );
    }

    // Mirrors upstream destroy: calls plugin.destroy on each plugin and
    // clears the managed set.
    #[tokio::test]
    async fn destroy_calls_plugin_destroy_and_clears() {
        static DESTROYED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
        struct DestroyPlugin;
        #[async_trait::async_trait]
        impl WorldPlugin for DestroyPlugin {
            fn id(&self) -> &str {
                "destroy-me"
            }
            fn name(&self) -> &str {
                "D"
            }
            fn description(&self) -> &str {
                ""
            }
            fn category(&self) -> &str {
                "custom"
            }
            fn version(&self) -> &str {
                "1"
            }
            async fn fetch(&self, _range: &TimeRange) -> Result<Vec<GeoEntity>, PluginError> {
                Ok(vec![])
            }
            fn get_polling_interval(&self) -> u64 {
                0
            }
            fn get_layer_config(&self) -> LayerConfig {
                LayerConfig {
                    color: "#fff".into(),
                    icon_url: None,
                    cluster_enabled: true,
                    cluster_distance: 40,
                    min_zoom_level: None,
                    max_entities: None,
                    disable_default_rendering: None,
                }
            }
            fn render_entity(&self, entity: &GeoEntity) -> CesiumEntityOptions {
                TestPlugin.render_entity(entity)
            }
            fn destroy(&mut self) {
                DESTROYED.store(true, std::sync::atomic::Ordering::SeqCst);
            }
        }

        DESTROYED.store(false, std::sync::atomic::Ordering::SeqCst);
        let mut manager = PluginManager::default();
        manager
            .register_plugin(Box::new(DestroyPlugin))
            .await
            .unwrap();
        manager.destroy().await;
        assert!(DESTROYED.load(std::sync::atomic::Ordering::SeqCst));
        assert!(manager.get_all_plugins().is_empty());
    }

    // Mirrors upstream "data flow contract": a plugin's onDataUpdate writes
    // through to the managed state, the cache, and the dataUpdated event.
    #[tokio::test]
    async fn on_data_update_writes_through_to_cache_and_events() {
        let mut manager = PluginManager::default();
        manager.register_plugin(Box::new(TestPlugin)).await.unwrap();
        let mut events = manager.events.subscribe();
        let entities = vec![GeoEntity::new("e", "test", 1.0, 2.0, Utc::now())];
        (manager.get_plugin("test").unwrap().context.on_data_update)(entities);
        assert_eq!(manager.get_entities("test").len(), 1);
        assert_eq!(manager.cache.get("test").map(|v| v.len()), Some(1));
        let mut saw_update = false;
        while let Ok(event) = events.try_recv() {
            if let PluginRuntimeEvent::DataUpdated {
                plugin_id,
                entities,
            } = event
            {
                assert_eq!(plugin_id, "test");
                assert_eq!(entities.len(), 1);
                saw_update = true;
            }
        }
        assert!(saw_update);
    }

    // Mirrors upstream resolveEngineUrl's env chain: WWV_DATA_ENGINE_URL
    // outranks NEXT_PUBLIC_WWV_PLUGIN_DATA_ENGINE_URL, ws(s) schemes map to
    // http(s), /stream suffixes strip, and the local port falls back to 5000.
    #[test]
    fn plugin_engine_url_resolves_env_chain() {
        let saved: Vec<(&str, Option<String>)> = [
            "WWV_DATA_ENGINE_URL",
            "NEXT_PUBLIC_WWV_PLUGIN_DATA_ENGINE_URL",
            "NEXT_PUBLIC_WWV_LOCAL_ENGINE_PORT",
        ]
        .iter()
        .map(|key| (*key, std::env::var(key).ok()))
        .collect();
        for (key, _) in &saved {
            std::env::remove_var(key);
        }
        assert_eq!(plugin_engine_url(), "http://localhost:5000");
        std::env::set_var("NEXT_PUBLIC_WWV_LOCAL_ENGINE_PORT", "7000");
        assert_eq!(plugin_engine_url(), "http://localhost:7000");
        std::env::set_var(
            "NEXT_PUBLIC_WWV_PLUGIN_DATA_ENGINE_URL",
            "wss://engine.example/stream",
        );
        assert_eq!(plugin_engine_url(), "https://engine.example");
        std::env::set_var("WWV_DATA_ENGINE_URL", "http://127.0.0.1:9000/");
        assert_eq!(plugin_engine_url(), "http://127.0.0.1:9000");
        for (key, value) in saved {
            match value {
                Some(value) => std::env::set_var(key, value),
                None => std::env::remove_var(key),
            }
        }
    }
}
