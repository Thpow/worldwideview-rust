//! Rust/WASM browser application for WorldWideView.
//!
//! Cesium itself remains a vendored JavaScript engine, but application state,
//! stream handling, entity reconciliation, layer UI, and rendering decisions
//! live in Rust. JavaScript is limited to a narrow Cesium bridge.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;
use wwv_core::filters::{apply_filters, FilterDefinition, FilterDefinitionType, FilterValue};
use wwv_core::{GeoEntity, RenderingConfig};
use wwv_plugin_geojson::{
    features_to_entities, normalize_to_geojson, ImportedLayer, NormalizeResult,
};

pub mod alerts;
pub mod budget;
pub mod globe_command;
pub mod globe_snapshot;
pub mod playback;
pub mod state;
pub mod timeline_sync;
pub mod ws_protocol;
use budget::{apply_entity_budget, resolve_layer_budget};
use state::AppStore;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = WwvCesiumBridge, js_name = initGlobe)]
    fn init_globe();
    #[wasm_bindgen(js_namespace = WwvCesiumBridge, js_name = syncEntities)]
    fn sync_entities(rows: JsValue);
    #[wasm_bindgen(js_namespace = WwvCesiumBridge, js_name = upsertEntity)]
    fn upsert_entity(entity: JsValue);
    #[wasm_bindgen(js_namespace = WwvCesiumBridge, js_name = removeEntity)]
    fn remove_entity(key: &str);
    #[wasm_bindgen(js_namespace = WwvCesiumBridge, js_name = clearEntities)]
    fn clear_entities();
    #[wasm_bindgen(js_namespace = WwvCesiumBridge, js_name = setHighlight)]
    fn set_highlight(selected: &str, hovered: &str);
    #[wasm_bindgen(js_namespace = WwvCesiumBridge, js_name = renderSelectionTrail)]
    fn render_selection_trail(entity: JsValue, behavior: JsValue, key: &str);
    #[wasm_bindgen(js_namespace = WwvCesiumBridge, js_name = cameraGoTo)]
    fn camera_go_to(lat: f64, lon: f64, alt: f64, distance: f64, max_pitch: f64, heading: f64);
    #[wasm_bindgen(js_namespace = WwvCesiumBridge, js_name = cameraFaceTowards)]
    fn camera_face_towards(lat: f64, lon: f64, alt: f64);
    #[wasm_bindgen(js_namespace = WwvCesiumBridge, js_name = setCameraLock)]
    fn set_camera_lock(key: &str);
    #[wasm_bindgen(js_namespace = WwvCesiumBridge, js_name = flyToBbox)]
    fn fly_to_bbox(west: f64, south: f64, east: f64, north: f64);
    #[wasm_bindgen(js_namespace = WwvCesiumBridge, js_name = flyTo)]
    fn fly_to(lat: f64, lng: f64, alt: f64, heading: f64, pitch: f64, duration: f64);
    #[wasm_bindgen(js_namespace = WwvCesiumBridge, js_name = applyMapConfig)]
    fn apply_map_config_js(config: JsValue);
    #[wasm_bindgen(js_namespace = WwvCesiumBridge, js_name = setBordersEnabled)]
    fn set_borders_enabled(enabled: bool);
    #[wasm_bindgen(js_namespace = WwvPluginRuntime, js_name = invokePluginTool)]
    fn invoke_plugin_tool(plugin_id: &str, raw_tool_name: &str, args: JsValue) -> js_sys::Promise;
    #[wasm_bindgen(js_namespace = WwvPluginRuntime, js_name = loadPlugin)]
    fn load_plugin(manifest: JsValue) -> js_sys::Promise;
    #[wasm_bindgen(js_namespace = WwvPluginRuntime, js_name = unregisterPlugin)]
    fn unregister_plugin(plugin_id: &str);
    #[wasm_bindgen(js_namespace = WwvPluginRuntime, js_name = fetchPlugin)]
    fn fetch_plugin(plugin_id: &str, time_range: JsValue) -> js_sys::Promise;
    #[wasm_bindgen(js_namespace = WwvPluginRuntime, js_name = setPluginTimeRange)]
    fn set_plugin_time_range(plugin_id: &str, time_range: JsValue);
    #[wasm_bindgen(js_namespace = WwvPluginRuntime, js_name = renderEntity)]
    fn render_plugin_entity(plugin_id: &str, entity: JsValue) -> JsValue;
    #[wasm_bindgen(js_namespace = WwvPluginRuntime, js_name = getFilterDefinitions)]
    fn plugin_filter_definitions(plugin_id: &str) -> JsValue;
    #[wasm_bindgen(js_namespace = ["window", "WwvPluginRuntime"], js_name = getAlertDefinitions)]
    fn plugin_alert_definitions(plugin_id: &str) -> JsValue;
    #[wasm_bindgen(js_namespace = WwvPluginRuntime, js_name = getSelectionBehavior)]
    fn plugin_selection_behavior(plugin_id: &str, entity: JsValue) -> JsValue;
    #[wasm_bindgen(js_namespace = WwvPluginRuntime, js_name = getPluginInfo)]
    fn plugin_info(plugin_id: &str) -> JsValue;
    #[wasm_bindgen(js_namespace = WwvPluginRuntime, js_name = getLayerConfig)]
    fn plugin_layer_config(plugin_id: &str) -> JsValue;
    #[wasm_bindgen(js_namespace = WwvPluginRuntime, js_name = getLegend)]
    fn plugin_legend(plugin_id: &str) -> JsValue;
    #[wasm_bindgen(js_namespace = WwvPluginRuntime, js_name = hasPluginComponent)]
    fn has_plugin_component(plugin_id: &str, kind: &str) -> bool;
    #[wasm_bindgen(js_namespace = WwvPluginRuntime, js_name = requiresConfiguration)]
    fn plugin_requires_configuration(plugin_id: &str, settings: &str) -> bool;
    #[wasm_bindgen(js_namespace = WwvPluginRuntime, js_name = renderPluginComponent)]
    fn render_plugin_component(
        plugin_id: &str,
        kind: &str,
        container: JsValue,
        props: &str,
    ) -> js_sys::Promise;
    #[wasm_bindgen(js_namespace = WwvPluginRuntime, js_name = unmountPluginComponent)]
    fn unmount_plugin_component(container: JsValue);
    #[wasm_bindgen(js_namespace = WwvPluginCache, js_name = set)]
    fn cache_plugin_set(plugin_id: &str, entities: JsValue, ttl_ms: f64);
    #[wasm_bindgen(js_namespace = WwvPluginCache, js_name = get)]
    fn cache_plugin_get(plugin_id: &str) -> js_sys::Promise;
    #[wasm_bindgen(js_namespace = WwvPluginCache, js_name = invalidate)]
    fn cache_plugin_invalidate(plugin_id: &str);
    #[wasm_bindgen(js_namespace = WwvPluginStreamClient, js_name = subscribe)]
    fn subscribe_plugin_stream(plugin_id: &str, url: &str);
    #[wasm_bindgen(js_namespace = WwvPluginStreamClient, js_name = unsubscribe)]
    fn unsubscribe_plugin_stream(plugin_id: &str, url: &str);
    #[wasm_bindgen(js_namespace = WwvFormatBridge, js_name = timeString)]
    fn format_time_string(ms: f64) -> String;
    #[wasm_bindgen(js_namespace = WwvFormatBridge, js_name = dateTimeString)]
    fn format_date_time_string(ms: f64) -> String;
    #[wasm_bindgen(js_namespace = WwvLucideBridge, js_name = resolveIcon)]
    fn resolve_lucide_icon(icon: &str, size: u32, color: &str) -> String;
    #[wasm_bindgen(js_namespace = WwvHostStoreBridge, js_name = sync)]
    fn sync_host_store_bridge();
    #[wasm_bindgen(js_namespace = console)]
    fn warn(value: &str);
}

#[derive(Debug, Clone, Deserialize)]
struct ManifestSummary {
    id: String,
    name: String,
    #[serde(default)]
    trust: Option<String>,
    #[serde(default)]
    description: Option<String>,
    #[serde(default)]
    icon: Option<String>,
    #[serde(default)]
    entry: Option<String>,
    #[serde(default)]
    category: Option<String>,
    #[serde(default)]
    rendering: Option<RenderingConfig>,
    #[serde(rename = "mcpTools", default)]
    mcp_tools: Vec<Value>,
    #[serde(rename = "mcpCapabilities", default)]
    mcp_capabilities: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct AlertFieldDefinition {
    key: String,
    label: String,
    #[serde(rename = "type")]
    field_type: String,
    #[serde(default)]
    operators: Option<Vec<String>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SearchResultItem {
    id: String,
    label: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    sub_label: Option<String>,
    score: i32,
    lat: f64,
    lon: f64,
    #[serde(rename = "type")]
    result_type: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    plugin_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    entity: Option<GeoEntity>,
}

#[derive(Debug, Clone)]
struct SearchSectionState {
    title: String,
    results: Vec<SearchResultItem>,
    max_score: i32,
}

#[derive(Debug, Clone, Default)]
struct AlertFormState {
    open: bool,
    plugin_id: String,
    field_key: String,
    op: String,
    value_input: String,
    name: String,
    saving: bool,
    error: Option<String>,
}

#[derive(Debug, Clone, Default)]
struct DynamicPluginMeta {
    polling_interval_ms: u32,
    stream_url: Option<String>,
    api_base_path: Option<String>,
    availability_enabled: bool,
    subscribed_stream_url: Option<String>,
    disable_default_rendering: bool,
}

#[derive(Default)]
struct FrontendState {
    store: AppStore,
    layer_names: BTreeMap<String, String>,
    layer_renderings: BTreeMap<String, RenderingConfig>,
    filter_definitions: BTreeMap<String, Vec<FilterDefinition>>,
    catalog_manifests: BTreeMap<String, ManifestSummary>,
    inactive_source_ids: std::collections::BTreeSet<String>,
    dynamic_plugins: BTreeMap<String, DynamicPluginMeta>,
    local_engine_plugins: Option<std::collections::BTreeSet<String>>,
    local_engine_manifest_fetched: bool,
    local_engine_last_failure_ms: f64,
    poll_generations: BTreeMap<String, u64>,
    alert_rules: Vec<Value>,
    alert_definitions: BTreeMap<String, Vec<AlertFieldDefinition>>,
    alert_rules_loading: bool,
    alert_rules_error: Option<String>,
    alert_unread_count: u32,
    alert_panel_open: bool,
    alert_form: AlertFormState,
    alert_ui_revision: u64,
    alert_last_fired: BTreeMap<String, i64>,
    alert_toasts: Vec<Value>,
    last_playback_fetch_ms: i64,
    playback_smoothed_ms: f64,
    timeline_tick_last_perf_ms: Option<f64>,
    timeline_availability: BTreeMap<String, Vec<(f64, f64)>>,
    filter_collapsed: BTreeMap<String, bool>,
    search_query: String,
    search_open: bool,
    search_selected_index: usize,
    search_sections: Vec<SearchSectionState>,
    search_history: Vec<SearchResultItem>,
    search_generation: u64,
    camera_stats_collapsed: bool,
    boot_started: bool,
    imported_layers: Vec<ImportedLayer>,
    geojson_preview: Option<NormalizeResult>,
    geojson_error: Option<String>,
    geojson_method: String,
    layer_search_query: String,
    source_catalog_search_query: String,
    source_catalog_results: Vec<ManifestSummary>,
    source_catalog_results_loaded: bool,
    source_catalog_request_generation: u64,
    marketplace_plugins: Vec<Value>,
    pending_unverified_plugins: Vec<Value>,
    unverified_selected: BTreeSet<String>,
    initial_disabled_builtin_ids: Option<BTreeSet<String>>,
    unverified_dialog_loading: bool,
    plugin_updates: BTreeMap<String, String>,
    checking_plugin_updates: bool,
    updating_plugin: Option<String>,
    plugin_needs_reload: bool,
    reload_toast_dismissed: bool,
    active_config_tab: String,
    feedback_open: bool,
    feedback_screenshots: Vec<String>,
    feedback_submitting: bool,
    service_key_status: BTreeMap<String, String>,
    service_key_errors: BTreeMap<String, String>,
    service_key_generation: BTreeMap<String, u64>,
    personal_api_keys: Vec<Value>,
    personal_api_keys_loading: bool,
    personal_api_key_error: String,
    personal_api_key_token: Option<String>,
    personal_api_key_copied: bool,
    personal_key_revoke_confirm: Option<String>,
    service_key_needs_reload: bool,
    floating_drag: Option<(String, bool, f64, f64)>,
    floating_stream_playing: BTreeSet<String>,
    mounted_bottom_panel: Option<String>,
    session_user_role: Option<String>,
}

impl FrontendState {
    fn key(entity: &GeoEntity) -> String {
        format!("{}/{}", entity.plugin_id, entity.id)
    }

    fn apply_budget_to_layer(&mut self, layer_id: &str) {
        let Some(entities) = self.store.entities_by_plugin.get(layer_id).cloned() else {
            return;
        };
        let budget = resolve_layer_budget(
            layer_id,
            &self.store.data_config.plugin_settings,
            engine_config_u32(
                "defaultEntityBudget",
                budget::DEFAULT_LAYER_ENTITY_BUDGET as u32,
            ) as usize,
        );
        let result = apply_entity_budget(entities, budget);
        self.store
            .entities_by_plugin
            .insert(layer_id.to_owned(), result.kept.clone());
        self.store.init_layer(layer_id, true);
        self.store.set_entity_count(layer_id, result.total_count);
        if let Some(layer) = self.store.layers.get_mut(layer_id) {
            layer.budget_cap = Some(result.budget_cap);
            layer.rendered_count = Some(result.kept.len());
            layer.budget_exceeded = Some(result.budget_exceeded);
        }
    }

    fn replace_all(&mut self, entities: Vec<GeoEntity>) {
        self.store.entities_by_plugin.clear();
        for entity in entities {
            self.store
                .entities_by_plugin
                .entry(entity.plugin_id.clone())
                .or_default()
                .push(entity);
        }
        let layer_ids = self
            .store
            .entities_by_plugin
            .keys()
            .cloned()
            .collect::<Vec<_>>();
        for layer_id in layer_ids {
            self.apply_budget_to_layer(&layer_id);
        }
    }

    fn evaluate_alert_matches(&mut self, plugin_id: &str, entities: &[GeoEntity]) {
        if entities.is_empty() || self.alert_rules.is_empty() {
            return;
        }
        let rules = self
            .alert_rules
            .iter()
            .filter(|rule| {
                rule.get("enabled")
                    .and_then(Value::as_bool)
                    .unwrap_or(false)
                    && rule.get("pluginId").and_then(Value::as_str) == Some(plugin_id)
            })
            .cloned()
            .collect::<Vec<_>>();
        if rules.is_empty() {
            return;
        }
        let now = js_sys::Date::now() as i64;
        for entity in entities {
            for rule in &rules {
                if !alerts::evaluate_rule(rule, entity) {
                    continue;
                }
                let Some(rule_id) = rule.get("id").and_then(Value::as_str) else {
                    continue;
                };
                let key = format!("{rule_id}:{}", entity.id);
                if self
                    .alert_last_fired
                    .get(&key)
                    .is_some_and(|last| now - *last < 60_000)
                {
                    continue;
                }
                self.alert_last_fired.insert(key, now);
                let mut summary = format!(
                    "{} matched {} entity {}",
                    rule.get("name").and_then(Value::as_str).unwrap_or("Alert"),
                    plugin_id,
                    entity.id
                );
                let toast_id = uuid::Uuid::new_v4().to_string();
                self.alert_unread_count += 1;
                self.alert_toasts.push(serde_json::json!({
                    "id": toast_id,
                    "ruleName": rule.get("name").and_then(Value::as_str).unwrap_or("Alert"),
                    "entityLabel": entity.label.clone().unwrap_or_else(|| entity.id.clone()),
                    "pluginId": plugin_id,
                }));
                schedule_alert_toast_dismissal(toast_id);
                let body = serde_json::json!({
                    "ruleId": rule_id,
                    "pluginId": plugin_id,
                    "entityId": entity.id,
                    "summary": summary,
                });
                spawn_local(async move {
                    let _ = post_json("/api/alerts/events", body).await;
                });
            }
        }
        if self.alert_last_fired.len() > 500 {
            let cutoff = now - 60_000;
            self.alert_last_fired.retain(|_, fired| *fired >= cutoff);
        }
    }

    fn replace_layer(&mut self, layer_id: &str, entities: Vec<GeoEntity>) {
        self.evaluate_alert_matches(layer_id, &entities);
        if self.dynamic_plugins.contains_key(layer_id) && self.store.data_config.cache_enabled {
            let entities_js = entities
                .serialize(&serde_wasm_bindgen::Serializer::json_compatible())
                .unwrap_or(JsValue::NULL);
            cache_plugin_set(
                layer_id,
                entities_js,
                self.store.data_config.cache_max_age as f64,
            );
        }
        self.store
            .entities_by_plugin
            .insert(layer_id.to_owned(), entities);
        self.apply_budget_to_layer(layer_id);
    }

    fn upsert(&mut self, entity: GeoEntity) {
        let plugin_id = entity.plugin_id.clone();
        self.evaluate_alert_matches(&plugin_id, std::slice::from_ref(&entity));
        let entities = self
            .store
            .entities_by_plugin
            .entry(plugin_id.clone())
            .or_default();
        if let Some(existing) = entities
            .iter_mut()
            .find(|existing| existing.id == entity.id)
        {
            *existing = entity;
        } else {
            entities.push(entity);
        }
        self.apply_budget_to_layer(&plugin_id);
    }

    fn remove(&mut self, layer_id: &str, entity_id: &str) {
        if let Some(entities) = self.store.entities_by_plugin.get_mut(layer_id) {
            entities.retain(|entity| entity.id != entity_id);
        }
        self.apply_budget_to_layer(layer_id);
    }

    fn layer_counts(&self) -> BTreeMap<String, usize> {
        self.store
            .entities_by_plugin
            .iter()
            .map(|(plugin_id, entities)| (plugin_id.clone(), entities.len()))
            .collect()
    }

    fn entity_count(&self) -> usize {
        self.store.entities_by_plugin.values().map(Vec::len).sum()
    }

    fn entities(&self) -> Vec<GeoEntity> {
        self.store
            .entities_by_plugin
            .iter()
            .filter(|(plugin_id, _)| {
                self.store
                    .layers
                    .get(*plugin_id)
                    .is_some_and(|layer| layer.enabled)
                    && !self
                        .dynamic_plugins
                        .get(plugin_id.as_str())
                        .is_some_and(|meta| meta.disable_default_rendering)
            })
            .flat_map(|(plugin_id, entities)| {
                let active_filters = self.store.filters.get(plugin_id.as_str());
                let definitions = self.filter_definitions.get(plugin_id.as_str());
                if let (Some(definitions), Some(active_filters)) = (definitions, active_filters) {
                    apply_filters(entities, definitions, active_filters)
                } else {
                    entities.clone()
                }
            })
            .collect()
    }
}

thread_local! {
    static MARKETPLACE_SYNC_IN_FLIGHT: RefCell<bool> = const { RefCell::new(false) };
    static MARKETPLACE_LAST_SYNC_MS: Cell<f64> = const { Cell::new(0.0) };
    static APP_STATE: RefCell<Option<Rc<RefCell<FrontendState>>>> = const { RefCell::new(None) };
    static STREAM_RECONNECT_ATTEMPTS: RefCell<u32> = const { RefCell::new(0) };
    static STREAM_RECONNECT_TIMER: Cell<i32> = const { Cell::new(0) };
    static STREAM_STABLE_TIMER: Cell<i32> = const { Cell::new(0) };
    static STREAM_PAGE_FROZEN: Cell<bool> = const { Cell::new(false) };
    static MAIN_STREAM_SOCKET: RefCell<Option<web_sys::WebSocket>> = const { RefCell::new(None) };
    static COMMAND_EVENT_SOURCE: RefCell<Option<web_sys::EventSource>> = const { RefCell::new(None) };
    static GLOBE_SESSION_ID: RefCell<Option<String>> = const { RefCell::new(None) };
    static STATE_SYNC_TIMER: Cell<i32> = const { Cell::new(0) };
    static ALERT_RENDERED_REVISION: RefCell<u64> = const { RefCell::new(u64::MAX) };
}

fn document() -> web_sys::Document {
    web_sys::window()
        .expect("window")
        .document()
        .expect("document")
}

fn set_text(id: &str, text: &str) {
    if let Some(element) = document().get_element_by_id(id) {
        element.set_text_content(Some(text));
    }
}

fn set_connection(online: bool) {
    if let Some(dot) = document().get_element_by_id("connectionDot") {
        let _ = dot.set_attribute("class", if online { "dot online" } else { "dot offline" });
    }
    set_text(
        "connectionText",
        if online { "live" } else { "reconnecting" },
    );
}

fn js_to_json(value: JsValue) -> Option<Value> {
    serde_wasm_bindgen::from_value::<Value>(value).ok()
}

fn entity_to_js(entity: &GeoEntity) -> JsValue {
    serde_json::to_value(entity)
        .unwrap_or(Value::Null)
        .serialize(&serde_wasm_bindgen::Serializer::json_compatible())
        .unwrap_or(JsValue::NULL)
}

fn fallback_render_options(entity: &GeoEntity, rendering: Option<&RenderingConfig>) -> Value {
    let color = rendering
        .and_then(|config| config.color.clone())
        .unwrap_or_else(|| "#3b82f6".into());
    let entity_type = rendering
        .map(|config| config.entity_type.as_str())
        .unwrap_or("point");
    let entity_type = match entity_type {
        "billboard" => "billboard",
        "model" => "model",
        _ => "point",
    };
    let size = if rendering.and_then(|config| config.max_entities).is_some() {
        Value::Null
    } else {
        Value::from(6)
    };
    serde_json::json!({
        "type": entity_type,
        "color": color,
        "size": size,
        "iconUrl": rendering.and_then(|config| config.icon.clone()),
        "iconColor": rendering.and_then(|config| config.icon_color.clone()),
        "iconScale": rendering.and_then(|config| config.icon_scale),
        "modelUrl": rendering.and_then(|config| config.model_url.clone()),
        "labelText": entity.label,
        "clusterEnabled": rendering.map(|config| config.cluster_enabled).unwrap_or(true),
    })
}

fn render_options(entity: &GeoEntity, state: &FrontendState) -> Value {
    let mut options = if state.dynamic_plugins.contains_key(&entity.plugin_id) {
        let rendered = render_plugin_entity(&entity.plugin_id, entity_to_js(entity));
        if !rendered.is_null() && !rendered.is_undefined() {
            js_to_json(rendered)
                .filter(|value| value.is_object())
                .unwrap_or_else(|| {
                    fallback_render_options(entity, state.layer_renderings.get(&entity.plugin_id))
                })
        } else {
            fallback_render_options(entity, state.layer_renderings.get(&entity.plugin_id))
        }
    } else {
        fallback_render_options(entity, state.layer_renderings.get(&entity.plugin_id))
    };
    if let Some(settings) = state
        .store
        .data_config
        .plugin_settings
        .get(&entity.plugin_id)
    {
        let original_color = options
            .get("color")
            .and_then(Value::as_str)
            .map(str::to_owned);
        let override_color = original_color.as_deref().and_then(|color| {
            settings
                .get("colorOverrides")
                .and_then(Value::as_object)
                .and_then(|overrides| overrides.get(color))
                .and_then(Value::as_str)
        });
        let custom_layer_color = settings
            .get("customLayerColor")
            .and_then(Value::as_str)
            .filter(|value| !value.is_empty());
        if let Some(color) = override_color.or(custom_layer_color) {
            options["color"] = Value::String(color.to_owned());
        }
    }
    options
}

fn render_entities(state: &FrontendState) {
    let mut entities = state.entities();
    entities.sort_by(|a, b| FrontendState::key(a).cmp(&FrontendState::key(b)));
    let rows = entities
        .into_iter()
        .map(|entity| {
            serde_json::json!({
                "key": FrontendState::key(&entity),
                "entity": entity.clone(),
                "render": render_options(&entity, state),
            })
        })
        .collect::<Vec<_>>();
    let value = Value::Array(rows)
        .serialize(&serde_wasm_bindgen::Serializer::json_compatible())
        .unwrap_or(JsValue::NULL);
    sync_entities(value);
}

fn timeline_input(id: &str) -> Option<web_sys::HtmlInputElement> {
    document()
        .get_element_by_id(id)?
        .dyn_into::<web_sys::HtmlInputElement>()
        .ok()
}

fn parse_time_window(value: &str) -> Option<state::TimeWindow> {
    match value {
        "1h" => Some(state::TimeWindow::OneHour),
        "6h" => Some(state::TimeWindow::SixHours),
        "24h" => Some(state::TimeWindow::TwentyFourHours),
        "48h" => Some(state::TimeWindow::FortyEightHours),
        "7d" => Some(state::TimeWindow::SevenDays),
        _ => None,
    }
}

fn time_window_value(window: state::TimeWindow) -> &'static str {
    match window {
        state::TimeWindow::OneHour => "1h",
        state::TimeWindow::SixHours => "6h",
        state::TimeWindow::TwentyFourHours => "24h",
        state::TimeWindow::FortyEightHours => "48h",
        state::TimeWindow::SevenDays => "7d",
    }
}

fn runtime_edition() -> String {
    js_sys::Reflect::get(&js_sys::global(), &JsValue::from_str("WWV_EDITION"))
        .ok()
        .and_then(|value| value.as_string())
        .unwrap_or_else(|| "local".into())
}

fn is_demo_admin_role(role: Option<&str>) -> bool {
    matches!(role, Some("demo-admin") | Some("admin"))
}

fn render_timeline(state: &FrontendState) {
    let playback = state.store.is_playback_mode;
    let history_enabled =
        runtime_edition() != "demo" || is_demo_admin_role(state.session_user_role.as_deref());
    if let Some(label) = document().get_element_by_id("playbackModeLabel") {
        if history_enabled {
            let _ = label.remove_attribute("hidden");
        } else {
            let _ = label.set_attribute("hidden", "");
        }
    }
    if let Some(note) = document().get_element_by_id("timelineHistoryUnavailable") {
        if history_enabled {
            let _ = note.set_attribute("hidden", "");
        } else {
            let _ = note.remove_attribute("hidden");
        }
    }
    if let Some(input) = timeline_input("playbackMode") {
        input.set_checked(playback);
    }
    if let Some(select) = document()
        .get_element_by_id("timelineWindow")
        .and_then(|element| element.dyn_into::<web_sys::HtmlSelectElement>().ok())
    {
        let value = match state.store.time_window {
            state::TimeWindow::OneHour => "1h",
            state::TimeWindow::SixHours => "6h",
            state::TimeWindow::TwentyFourHours => "24h",
            state::TimeWindow::FortyEightHours => "48h",
            state::TimeWindow::SevenDays => "7d",
        };
        select.set_value(value);
    }
    render_header_controls(state);
    if let Ok(buttons) = document().query_selector_all("[data-time-window]") {
        let current = match state.store.time_window {
            state::TimeWindow::OneHour => "1h",
            state::TimeWindow::SixHours => "6h",
            state::TimeWindow::TwentyFourHours => "24h",
            state::TimeWindow::FortyEightHours => "48h",
            state::TimeWindow::SevenDays => "7d",
        };
        for index in 0..buttons.length() {
            if let Some(button) = buttons
                .item(index)
                .and_then(|node| node.dyn_into::<web_sys::Element>().ok())
            {
                button
                    .class_list()
                    .toggle_with_force(
                        "active",
                        button.get_attribute("data-time-window").as_deref() == Some(current),
                    )
                    .ok();
            }
        }
    }
    if let Some(button) = document().get_element_by_id("timelinePlay") {
        let controls_enabled = playback && history_enabled;
        let _ = button.set_attribute("disabled", if controls_enabled { "" } else { "disabled" });
        if controls_enabled {
            let _ = button.remove_attribute("disabled");
        }
        button.set_text_content(Some(if state.store.is_playing { "⏸" } else { "▶" }));
    }
    if let Some(select) = document()
        .get_element_by_id("timelineSpeed")
        .and_then(|element| element.dyn_into::<web_sys::HtmlSelectElement>().ok())
    {
        select.set_disabled(!history_enabled);
    }
    if let Some(track) = timeline_input("timelineTrack") {
        track.set_disabled(!playback || !history_enabled);
        let total = state.store.time_range.end.timestamp_millis()
            - state.store.time_range.start.timestamp_millis();
        let current = state.store.current_time.timestamp_millis()
            - state.store.time_range.start.timestamp_millis();
        let progress = if total > 0 {
            (current as f64 / total as f64).clamp(0.0, 1.0)
        } else {
            1.0
        };
        if document()
            .active_element()
            .is_none_or(|active| active.id() != "timelineTrack")
        {
            track.set_value(&progress.to_string());
        }
    }
    if let Some(track) = document().get_element_by_id("timelineHighlightTrack") {
        track.set_inner_html("");
        if playback
            && state
                .store
                .data_config
                .experimental_features
                .show_timeline_highlight
        {
            let start_ms = state.store.time_range.start.timestamp_millis() as f64;
            let total_ms = (state.store.time_range.end.timestamp_millis()
                - state.store.time_range.start.timestamp_millis())
                as f64;
            if total_ms > 0.0 {
                for ranges in state.timeline_availability.values() {
                    for (start, end) in ranges {
                        let left =
                            (((start - start_ms).max(0.0)) / total_ms * 100.0).clamp(0.0, 100.0);
                        let width = (((end - start_ms).min(total_ms)
                            - (start - start_ms).max(0.0))
                            / total_ms
                            * 100.0)
                            .max(0.0);
                        if width <= 0.0 {
                            continue;
                        }
                        if let Ok(segment) = document().create_element("div") {
                            segment.set_class_name("timeline__highlight-segment");
                            let _ = segment.set_attribute(
                                "style",
                                &format!("left:{left:.3}%;width:{width:.3}%"),
                            );
                            let _ = track.append_child(&segment);
                        }
                    }
                }
            }
        }
    }
    set_text(
        "timelineStart",
        &format_time_string(state.store.time_range.start.timestamp_millis() as f64),
    );
    set_text(
        "timelineCurrent",
        &format_date_time_string(state.store.current_time.timestamp_millis() as f64),
    );
    set_text(
        "timelineEnd",
        &format_time_string(state.store.time_range.end.timestamp_millis() as f64),
    );
}

fn fetch_timeline_availability(state: Rc<RefCell<FrontendState>>, plugin_id: String) {
    let api_base_path = {
        let borrowed = state.borrow();
        let meta = borrowed.dynamic_plugins.get(&plugin_id);
        if !meta.is_some_and(|meta| meta.availability_enabled) {
            return;
        }
        meta.and_then(|meta| meta.api_base_path.clone())
    };
    let Some(api_base_path) = api_base_path.filter(|value| !value.is_empty()) else {
        return;
    };
    spawn_local(async move {
        let url = format!("{}/availability", api_base_path.trim_end_matches('/'));
        if let Ok(value) = fetch_json(&url).await {
            let ranges = value
                .get("availability")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default()
                .into_iter()
                .filter_map(|range| {
                    Some((range.get("start")?.as_f64()?, range.get("end")?.as_f64()?))
                })
                .collect::<Vec<_>>();
            state
                .borrow_mut()
                .timeline_availability
                .insert(plugin_id, ranges);
            render_timeline(&state.borrow());
        }
    });
}

fn clear_timeline_availability(state: &Rc<RefCell<FrontendState>>, plugin_id: &str) {
    state.borrow_mut().timeline_availability.remove(plugin_id);
}

fn refresh_enabled_dynamic_plugins(state: &Rc<RefCell<FrontendState>>) {
    let ids = {
        let borrowed = state.borrow();
        borrowed
            .dynamic_plugins
            .keys()
            .filter(|id| {
                borrowed
                    .store
                    .layers
                    .get(*id)
                    .is_some_and(|layer| layer.enabled)
            })
            .cloned()
            .collect::<Vec<_>>()
    };
    for id in ids {
        trigger_dynamic_plugin_fetch(state.clone(), id);
    }
}

fn schedule_timeline_tick(state: Rc<RefCell<FrontendState>>) {
    let tick_state = state.clone();
    let closure = Closure::<dyn FnMut()>::once(move || {
        {
            let mut borrowed = tick_state.borrow_mut();
            let now_perf = web_sys::window()
                .and_then(|window| window.performance())
                .map(|performance| performance.now())
                .unwrap_or_else(js_sys::Date::now);
            let delta_perf = borrowed
                .timeline_tick_last_perf_ms
                .map(|previous| now_perf - previous)
                .unwrap_or(100.0);
            borrowed.timeline_tick_last_perf_ms = Some(now_perf);
            if borrowed.store.is_playback_mode {
                let store_ms = borrowed.store.current_time.timestamp_millis() as f64;
                if (borrowed.playback_smoothed_ms - store_ms).abs() > 100.0 {
                    borrowed.playback_smoothed_ms = store_ms;
                } else if borrowed.store.is_playing {
                    borrowed.playback_smoothed_ms += delta_perf * borrowed.store.playback_speed;
                    let end_ms = borrowed.store.time_range.end.timestamp_millis() as f64;
                    if borrowed.playback_smoothed_ms >= end_ms {
                        borrowed.playback_smoothed_ms = end_ms;
                        borrowed.store.is_playing = false;
                    }
                }
                let millis = borrowed.playback_smoothed_ms.round() as i64;
                borrowed.store.current_time = chrono::DateTime::from_timestamp_millis(millis)
                    .unwrap_or(borrowed.store.current_time);
                borrowed.store.playback_time = millis;
            } else {
                borrowed.store.current_time = chrono::Utc::now();
                borrowed.store.playback_time = borrowed.store.current_time.timestamp_millis();
                borrowed.playback_smoothed_ms = borrowed.store.playback_time as f64;
            }
        }
        let should_refresh = {
            let mut borrowed = tick_state.borrow_mut();
            let current_ms = borrowed.store.current_time.timestamp_millis();
            if borrowed.store.is_playback_mode
                && timeline_sync::should_refresh_for_time_change(
                    borrowed.last_playback_fetch_ms,
                    current_ms,
                )
            {
                borrowed.last_playback_fetch_ms = current_ms;
                true
            } else {
                false
            }
        };
        if should_refresh {
            refresh_enabled_dynamic_plugins(&tick_state);
        }
        render_timeline(&tick_state.borrow());
        schedule_debounced_globe_state_sync(&tick_state);
        schedule_timeline_tick(tick_state.clone());
    });
    let _ = web_sys::window()
        .expect("window")
        .set_timeout_with_callback_and_timeout_and_arguments_0(
            closure.as_ref().unchecked_ref(),
            100,
        );
    closure.forget();
}

fn render_header_controls(state: &FrontendState) {
    set_text(
        "timeWindowLabel",
        time_window_value(state.store.time_window),
    );
    if let Ok(buttons) = document().query_selector_all("[data-header-time-window]") {
        for index in 0..buttons.length() {
            if let Some(button) = buttons
                .item(index)
                .and_then(|node| node.dyn_into::<web_sys::Element>().ok())
            {
                let active = button.get_attribute("data-header-time-window").as_deref()
                    == Some(time_window_value(state.store.time_window));
                let _ = button.class_list().toggle_with_force("active", active);
            }
        }
    }
    let theme = state.store.theme;
    let icon = match theme {
        state::Theme::Dark | state::Theme::Black => "Moon",
        state::Theme::Light => "Sun",
        state::Theme::Legacy => "Monitor",
        state::Theme::Tactical => "Crosshair",
    };
    if let Some(target) = document().get_element_by_id("themeButtonIcon") {
        target.set_inner_html(&resolve_lucide_icon(icon, 14, ""));
    }
    if let Ok(buttons) = document().query_selector_all("[data-theme-choice]") {
        for index in 0..buttons.length() {
            if let Some(button) = buttons
                .item(index)
                .and_then(|node| node.dyn_into::<web_sys::Element>().ok())
            {
                let active =
                    button.get_attribute("data-theme-choice").as_deref() == Some(theme.as_str());
                let _ = button.class_list().toggle_with_force("active", active);
            }
        }
    }
}

fn apply_theme(state: &Rc<RefCell<FrontendState>>, theme: state::Theme) {
    state.borrow_mut().store.set_theme(theme);
    if let Some(storage) =
        web_sys::window().and_then(|window| window.local_storage().ok().flatten())
    {
        let _ = storage.set_item("wwv-theme", theme.as_str());
    }
    if let Some(root) = document().document_element() {
        let _ = root.set_attribute("data-theme", theme.as_str());
    }
    render_header_controls(&state.borrow());
}

fn wire_region_presets() {
    const REGIONS: [(&str, f64, f64, f64, f64); 8] = [
        ("global", 20.0, 0.0, 20_000_000.0, -85.0),
        ("americas", 15.0, -80.0, 12_000_000.0, -80.0),
        ("europe", 50.0, 15.0, 6_000_000.0, -75.0),
        ("mena", 28.0, 42.0, 6_000_000.0, -75.0),
        ("asiaPacific", 30.0, 105.0, 10_000_000.0, -80.0),
        ("africa", 2.0, 22.0, 8_000_000.0, -80.0),
        ("oceania", -25.0, 140.0, 7_000_000.0, -75.0),
        ("arctic", 80.0, 0.0, 6_000_000.0, -85.0),
    ];
    if let Ok(buttons) = document().query_selector_all("[data-region-preset]") {
        for index in 0..buttons.length() {
            let Some(button) = buttons
                .item(index)
                .and_then(|node| node.dyn_into::<web_sys::HtmlElement>().ok())
            else {
                continue;
            };
            let Some(id) = button.get_attribute("data-region-preset") else {
                continue;
            };
            let Some((_, lat, lon, alt, pitch)) = REGIONS.iter().find(|(region, ..)| *region == id)
            else {
                continue;
            };
            let (lat, lon, alt, pitch) = (*lat, *lon, *alt, *pitch);
            let onclick = Closure::<dyn FnMut()>::new(move || {
                fly_to(lat, lon, alt, 0.0, pitch, 3.0);
            });
            button.set_onclick(Some(onclick.as_ref().unchecked_ref()));
            onclick.forget();
        }
    }
}

fn wire_horizontal_wheel_scroll(selector: &str) {
    let Ok(elements) = document().query_selector_all(selector) else {
        return;
    };
    for index in 0..elements.length() {
        let Some(element) = elements
            .item(index)
            .and_then(|node| node.dyn_into::<web_sys::HtmlElement>().ok())
        else {
            continue;
        };
        let onwheel =
            Closure::<dyn FnMut(web_sys::WheelEvent)>::new(move |event: web_sys::WheelEvent| {
                if event.delta_y() == 0.0 {
                    return;
                }
                event.prevent_default();
                let Some(target) = event
                    .current_target()
                    .and_then(|target| target.dyn_into::<web_sys::HtmlElement>().ok())
                else {
                    return;
                };
                target.set_scroll_left(target.scroll_left() + event.delta_y() as i32);
            });
        element.set_onwheel(Some(onwheel.as_ref().unchecked_ref()));
        onwheel.forget();
    }
}

fn wire_mobile_hud(state: &Rc<RefCell<FrontendState>>) {
    if let Ok(buttons) = document().query_selector_all("[data-time-window]") {
        for index in 0..buttons.length() {
            let Some(button) = buttons
                .item(index)
                .and_then(|node| node.dyn_into::<web_sys::HtmlElement>().ok())
            else {
                continue;
            };
            let click_state = state.clone();
            let click_button = button.clone();
            let onclick = Closure::<dyn FnMut()>::new(move || {
                let window = click_button
                    .get_attribute("data-time-window")
                    .and_then(|value| match value.as_str() {
                        "1h" => Some(state::TimeWindow::OneHour),
                        "6h" => Some(state::TimeWindow::SixHours),
                        "24h" => Some(state::TimeWindow::TwentyFourHours),
                        "48h" => Some(state::TimeWindow::FortyEightHours),
                        "7d" => Some(state::TimeWindow::SevenDays),
                        _ => None,
                    });
                let Some(window) = window else { return };
                click_state.borrow_mut().store.set_time_window(window);
                render_timeline(&click_state.borrow());
                refresh_enabled_dynamic_plugins(&click_state);
            });
            button.set_onclick(Some(onclick.as_ref().unchecked_ref()));
            onclick.forget();
        }
    }
}

fn wire_theme(state: &Rc<RefCell<FrontendState>>) {
    if let Some(button) = document()
        .get_element_by_id("themeButton")
        .and_then(|element| element.dyn_into::<web_sys::HtmlElement>().ok())
    {
        let onclick = Closure::<dyn FnMut()>::new(move || {
            if let Some(dropdown) = document().get_element_by_id("themeDropdown") {
                let hidden = dropdown.class_name().contains("hidden");
                let _ = dropdown.class_list().toggle_with_force("hidden", !hidden);
            }
        });
        button.set_onclick(Some(onclick.as_ref().unchecked_ref()));
        onclick.forget();
    }
    if let Ok(buttons) = document().query_selector_all("[data-theme-choice]") {
        for index in 0..buttons.length() {
            let Some(button) = buttons
                .item(index)
                .and_then(|node| node.dyn_into::<web_sys::HtmlElement>().ok())
            else {
                continue;
            };
            let click_state = state.clone();
            let click_button = button.clone();
            let onclick = Closure::<dyn FnMut()>::new(move || {
                if let Some(theme) = click_button
                    .get_attribute("data-theme-choice")
                    .and_then(|value| state::Theme::parse(&value))
                {
                    apply_theme(&click_state, theme);
                }
                if let Some(dropdown) = document().get_element_by_id("themeDropdown") {
                    let _ = dropdown.class_list().add_1("hidden");
                }
            });
            button.set_onclick(Some(onclick.as_ref().unchecked_ref()));
            onclick.forget();
        }
    }
}

fn change_bottom_panel(state: &Rc<RefCell<FrontendState>>, next: Option<String>) {
    let closing = {
        let mut borrowed = state.borrow_mut();
        let previous = borrowed.store.active_bottom_panel.clone();
        if let Some(panel) = &next {
            borrowed.mounted_bottom_panel = Some(panel.clone());
        } else if borrowed.mounted_bottom_panel.is_none() {
            borrowed.mounted_bottom_panel = previous.clone();
        }
        borrowed.store.set_active_bottom_panel(next);
        previous
    };
    render_bottom_panel(&state.borrow());
    if let Some(panel) = closing {
        if state.borrow().store.active_bottom_panel.is_some() {
            return;
        }
        let timer_state = state.clone();
        schedule_timeout(400, move || {
            let should_clear = {
                let borrowed = timer_state.borrow();
                borrowed.store.active_bottom_panel.is_none()
                    && borrowed.mounted_bottom_panel.as_deref() == Some(panel.as_str())
            };
            if should_clear {
                timer_state.borrow_mut().mounted_bottom_panel = None;
                render_bottom_panel(&timer_state.borrow());
            }
        });
    }
}

fn render_bottom_panel(state: &FrontendState) {
    let active = state.store.active_bottom_panel.as_deref();
    let mounted = state.mounted_bottom_panel.as_deref().or(active);
    let dockable_plugins = state
        .dynamic_plugins
        .keys()
        .filter(|plugin_id| {
            state
                .store
                .layers
                .get(*plugin_id)
                .is_some_and(|layer| layer.enabled)
                && has_plugin_component(plugin_id, "bottomPanel")
        })
        .cloned()
        .collect::<Vec<_>>();
    if let Some(dock) = document().get_element_by_id("bottomPanelDock") {
        if let Some(nodes) = dock.query_selector_all("[data-bottom-panel-plugin]").ok() {
            for index in 0..nodes.length() {
                if let Some(node) = nodes.item(index) {
                    if let Some(parent) = node.parent_node() {
                        let _ = parent.remove_child(&node);
                    }
                }
            }
        }
        for plugin_id in &dockable_plugins {
            if let Ok(button) = document().create_element("button") {
                button.set_class_name(if active == Some(plugin_id.as_str()) {
                    "dock-btn dock-btn--plugin active"
                } else {
                    "dock-btn dock-btn--plugin"
                });
                let _ = button.set_attribute("data-bottom-panel-plugin", plugin_id);
                let name = state
                    .layer_names
                    .get(plugin_id)
                    .map(String::as_str)
                    .unwrap_or(plugin_id);
                let _ = button.set_attribute("title", name);
                button.set_inner_html(r#"<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="3" width="18" height="18" rx="2" ry="2"></rect><path d="M3 9h18"></path></svg>"#);
                if let Ok(label) = document().create_element("span") {
                    label.set_class_name("dock-btn-label");
                    label.set_text_content(Some(name));
                    let _ = button.append_child(&label);
                }
                let _ = dock.append_child(&button);
            }
        }
    }
    if let Some(timeline) = document().get_element_by_id("timelinePanel") {
        timeline
            .class_list()
            .toggle_with_force("hidden", mounted.is_some() && mounted != Some("timeline"))
            .ok();
    }
    if let Some(host) = document().get_element_by_id("pluginBottomPanelHost") {
        let plugin_mounted = mounted.filter(|panel| {
            *panel != "timeline"
                && state.dynamic_plugins.contains_key(*panel)
                && has_plugin_component(panel, "bottomPanel")
        });
        host.class_list()
            .toggle_with_force("hidden", plugin_mounted.is_none())
            .ok();
        if let Some(plugin_id) = plugin_mounted {
            let enabled = active == Some(plugin_id)
                && state
                    .store
                    .layers
                    .get(plugin_id)
                    .is_some_and(|layer| layer.enabled);
            let enabled_text = enabled.to_string();
            let needs_render = host.get_attribute("data-active-plugin").as_deref()
                != Some(plugin_id)
                || host.get_attribute("data-enabled").as_deref() != Some(enabled_text.as_str());
            if needs_render {
                let _ = host.set_attribute("data-active-plugin", plugin_id);
                let _ = host.set_attribute("data-enabled", &enabled_text);
                host.set_inner_html("");
                if let Ok(host_element) = host.clone().dyn_into::<web_sys::HtmlElement>() {
                    let props = json!({
                        "pluginId": plugin_id,
                        "enabled": enabled,
                    })
                    .to_string();
                    let promise = render_plugin_component(
                        plugin_id,
                        "bottomPanel",
                        host_element.into(),
                        &props,
                    );
                    spawn_local(async move {
                        let _ = wasm_bindgen_futures::JsFuture::from(promise).await;
                    });
                }
            }
        } else {
            let _ = host.remove_attribute("data-active-plugin");
            unmount_plugin_component(host.clone().into());
            host.set_inner_html("");
        }
    }
    if let Some(dock) = document().get_element_by_id("bottomPanelDock") {
        dock.class_list()
            .toggle_with_force("floating-pills", active.is_none())
            .ok();
    }
    if let Some(button) = document().get_element_by_id("timelineDockButton") {
        button
            .class_list()
            .toggle_with_force("active", active == Some("timeline"))
            .ok();
    }
    if let Some(panel) = document()
        .get_element_by_id("bottomPanel")
        .and_then(|element| element.dyn_into::<web_sys::HtmlElement>().ok())
    {
        panel
            .class_list()
            .toggle_with_force("open", active.is_some())
            .ok();
        panel
            .class_list()
            .toggle_with_force("closed", active.is_none())
            .ok();
        panel
            .style()
            .set_property(
                "height",
                &if active.is_some() {
                    format!("{}px", state.store.bottom_panel_height)
                } else {
                    "0px".into()
                },
            )
            .ok();
    }
    if let Some(root) = document()
        .document_element()
        .and_then(|element| element.dyn_into::<web_sys::HtmlElement>().ok())
    {
        let panel_bottom_offset = 16.0;
        let value = if active.is_some() && state.store.bottom_panel_height <= 400 {
            panel_bottom_offset + 16.0 + f64::from(state.store.bottom_panel_height)
        } else {
            panel_bottom_offset
        };
        root.style()
            .set_property("--sidebar-bottom", &format!("{value}px"))
            .ok();
    }
}

fn wire_bottom_panel(state: &Rc<RefCell<FrontendState>>) {
    if let Some(button) = document()
        .get_element_by_id("timelineDockButton")
        .and_then(|element| element.dyn_into::<web_sys::HtmlElement>().ok())
    {
        let click_state = state.clone();
        let onclick = Closure::<dyn FnMut()>::new(move || {
            let mut borrowed = click_state.borrow_mut();
            let next = if borrowed.store.active_bottom_panel.as_deref() == Some("timeline") {
                None
            } else {
                Some("timeline".to_owned())
            };
            drop(borrowed);
            change_bottom_panel(&click_state, next);
        });
        button.set_onclick(Some(onclick.as_ref().unchecked_ref()));
        onclick.forget();
    }
    if let Some(dock) = document()
        .get_element_by_id("bottomPanelDock")
        .and_then(|element| element.dyn_into::<web_sys::HtmlElement>().ok())
    {
        let click_state = state.clone();
        let onclick =
            Closure::<dyn FnMut(web_sys::MouseEvent)>::new(move |event: web_sys::MouseEvent| {
                let Some(target) = event.target() else { return };
                let Ok(element) = target.dyn_into::<web_sys::Element>() else {
                    return;
                };
                let Ok(Some(button)) = element.closest("[data-bottom-panel-plugin]") else {
                    return;
                };
                let Some(plugin_id) = button.get_attribute("data-bottom-panel-plugin") else {
                    return;
                };
                let mut borrowed = click_state.borrow_mut();
                let next =
                    if borrowed.store.active_bottom_panel.as_deref() == Some(plugin_id.as_str()) {
                        None
                    } else {
                        Some(plugin_id)
                    };
                drop(borrowed);
                change_bottom_panel(&click_state, next);
            });
        dock.set_onclick(Some(onclick.as_ref().unchecked_ref()));
        onclick.forget();
    }
    if let Some(button) = document()
        .get_element_by_id("bottomPanelClose")
        .and_then(|element| element.dyn_into::<web_sys::HtmlElement>().ok())
    {
        let click_state = state.clone();
        let onclick = Closure::<dyn FnMut()>::new(move || {
            change_bottom_panel(&click_state, None);
        });
        button.set_onclick(Some(onclick.as_ref().unchecked_ref()));
        onclick.forget();
    }
    if let Some(handle) = document()
        .get_element_by_id("bottomPanelResizeHandle")
        .and_then(|element| element.dyn_into::<web_sys::HtmlElement>().ok())
    {
        let dragging = Rc::new(Cell::new(false));
        let down_dragging = dragging.clone();
        let down_handle = handle.clone();
        let ondown = Closure::<dyn FnMut(web_sys::PointerEvent)>::new(
            move |event: web_sys::PointerEvent| {
                event.prevent_default();
                down_handle.set_pointer_capture(event.pointer_id()).ok();
                down_dragging.set(true);
                if let Some(body) = document().body() {
                    body.class_list().add_1("is-dragging-bottom-panel").ok();
                }
            },
        );
        handle.set_onpointerdown(Some(ondown.as_ref().unchecked_ref()));
        ondown.forget();

        let move_state = state.clone();
        let move_dragging = dragging.clone();
        let onmove = Closure::<dyn FnMut(web_sys::PointerEvent)>::new(
            move |event: web_sys::PointerEvent| {
                if !move_dragging.get() {
                    return;
                }
                let Some(window) = web_sys::window() else {
                    return;
                };
                let Some(inner_height) = window
                    .inner_height()
                    .ok()
                    .and_then(|height| height.as_f64())
                else {
                    return;
                };
                let new_height = inner_height - f64::from(event.client_y());
                let clamped = new_height.clamp(120.0, inner_height - 100.0).round() as u32;
                move_state
                    .borrow_mut()
                    .store
                    .set_bottom_panel_height(clamped);
                render_bottom_panel(&move_state.borrow());
            },
        );
        handle.set_onpointermove(Some(onmove.as_ref().unchecked_ref()));
        onmove.forget();

        let up_handle = handle.clone();
        let up_dragging = dragging.clone();
        let end_drag = Closure::<dyn FnMut(web_sys::PointerEvent)>::new(
            move |event: web_sys::PointerEvent| {
                up_handle.release_pointer_capture(event.pointer_id()).ok();
                up_dragging.set(false);
                if let Some(body) = document().body() {
                    body.class_list().remove_1("is-dragging-bottom-panel").ok();
                }
            },
        );
        handle.set_onpointerup(Some(end_drag.as_ref().unchecked_ref()));
        handle.set_onpointercancel(Some(end_drag.as_ref().unchecked_ref()));
        end_drag.forget();
    }
    render_bottom_panel(&state.borrow());
}

fn wire_timeline(state: &Rc<RefCell<FrontendState>>) {
    if let Some(input) = timeline_input("playbackMode") {
        let control_state = state.clone();
        let onchange = Closure::<dyn FnMut()>::new(move || {
            let checked = timeline_input("playbackMode").is_some_and(|input| input.checked());
            let mut borrowed = control_state.borrow_mut();
            borrowed.store.is_playback_mode = checked;
            if !checked {
                borrowed.store.is_playing = false;
                borrowed.store.current_time = chrono::Utc::now();
            }
            drop(borrowed);
            if checked {
                let ids = {
                    let borrowed = control_state.borrow();
                    borrowed
                        .dynamic_plugins
                        .keys()
                        .filter(|id| {
                            borrowed
                                .store
                                .layers
                                .get(*id)
                                .is_some_and(|layer| layer.enabled)
                        })
                        .cloned()
                        .collect::<Vec<_>>()
                };
                for id in ids {
                    fetch_timeline_availability(control_state.clone(), id);
                }
            } else {
                control_state.borrow_mut().timeline_availability.clear();
            }
            render_timeline(&control_state.borrow());
        });
        input.set_onchange(Some(onchange.as_ref().unchecked_ref()));
        onchange.forget();
    }
    if let Some(button) = document().get_element_by_id("timelinePlay") {
        let control_state = state.clone();
        let onclick = Closure::<dyn FnMut()>::new(move || {
            let mut borrowed = control_state.borrow_mut();
            if borrowed.store.is_playback_mode {
                borrowed.store.is_playing = !borrowed.store.is_playing;
            }
            drop(borrowed);
            render_timeline(&control_state.borrow());
        });
        if let Some(element) = button.dyn_ref::<web_sys::HtmlElement>() {
            element.set_onclick(Some(onclick.as_ref().unchecked_ref()));
        }
        onclick.forget();
    }
    if let Some(select) = document()
        .get_element_by_id("timelineWindow")
        .and_then(|element| element.dyn_into::<web_sys::HtmlSelectElement>().ok())
    {
        let control_state = state.clone();
        let onchange = Closure::<dyn FnMut()>::new(move || {
            let window = document()
                .get_element_by_id("timelineWindow")
                .and_then(|element| element.dyn_into::<web_sys::HtmlSelectElement>().ok())
                .map(|select| select.value())
                .and_then(|value| match value.as_str() {
                    "1h" => Some(state::TimeWindow::OneHour),
                    "6h" => Some(state::TimeWindow::SixHours),
                    "24h" => Some(state::TimeWindow::TwentyFourHours),
                    "48h" => Some(state::TimeWindow::FortyEightHours),
                    "7d" => Some(state::TimeWindow::SevenDays),
                    _ => None,
                });
            let Some(window) = window else { return };
            control_state.borrow_mut().store.set_time_window(window);
            render_timeline(&control_state.borrow());
            refresh_enabled_dynamic_plugins(&control_state);
        });
        select.set_onchange(Some(onchange.as_ref().unchecked_ref()));
        onchange.forget();
    }
    if let Some(select) = document()
        .get_element_by_id("timelineSpeed")
        .and_then(|element| element.dyn_into::<web_sys::HtmlSelectElement>().ok())
    {
        let control_state = state.clone();
        let onchange = Closure::<dyn FnMut()>::new(move || {
            let speed = document()
                .get_element_by_id("timelineSpeed")
                .and_then(|element| element.dyn_into::<web_sys::HtmlSelectElement>().ok())
                .and_then(|select| select.value().parse::<f64>().ok())
                .unwrap_or(1.0);
            control_state.borrow_mut().store.playback_speed = speed;
        });
        select.set_onchange(Some(onchange.as_ref().unchecked_ref()));
        onchange.forget();
    }
    if let Some(track) = timeline_input("timelineTrack") {
        let control_state = state.clone();
        let oninput = Closure::<dyn FnMut()>::new(move || {
            let fraction = timeline_input("timelineTrack")
                .and_then(|track| track.value().parse::<f64>().ok())
                .unwrap_or(1.0);
            let mut borrowed = control_state.borrow_mut();
            let start = borrowed.store.time_range.start.timestamp_millis();
            let end = borrowed.store.time_range.end.timestamp_millis();
            let millis = start + ((end - start) as f64 * fraction).round() as i64;
            if let Some(time) = chrono::DateTime::from_timestamp_millis(millis) {
                borrowed.store.current_time = time;
                borrowed.store.playback_time = millis;
            }
            drop(borrowed);
            render_timeline(&control_state.borrow());
        });
        track.set_oninput(Some(oninput.as_ref().unchecked_ref()));
        oninput.forget();
    }
}

fn wire_header_time_window(state: &Rc<RefCell<FrontendState>>) {
    if let Some(button) = document()
        .get_element_by_id("timeWindowButton")
        .and_then(|element| element.dyn_into::<web_sys::HtmlElement>().ok())
    {
        let onclick = Closure::<dyn FnMut()>::new(move || {
            if let Some(dropdown) = document().get_element_by_id("timeWindowDropdown") {
                let hidden = dropdown.class_name().contains("hidden");
                let _ = dropdown.class_list().toggle_with_force("hidden", !hidden);
            }
        });
        button.set_onclick(Some(onclick.as_ref().unchecked_ref()));
        onclick.forget();
    }
    if let Ok(buttons) = document().query_selector_all("[data-header-time-window]") {
        for index in 0..buttons.length() {
            let Some(button) = buttons
                .item(index)
                .and_then(|node| node.dyn_into::<web_sys::HtmlElement>().ok())
            else {
                continue;
            };
            let click_state = state.clone();
            let click_button = button.clone();
            let onclick = Closure::<dyn FnMut()>::new(move || {
                if let Some(window) = click_button
                    .get_attribute("data-header-time-window")
                    .and_then(|value| parse_time_window(&value))
                {
                    click_state.borrow_mut().store.set_time_window(window);
                    render_timeline(&click_state.borrow());
                    refresh_enabled_dynamic_plugins(&click_state);
                }
                if let Some(dropdown) = document().get_element_by_id("timeWindowDropdown") {
                    let _ = dropdown.class_list().add_1("hidden");
                }
            });
            button.set_onclick(Some(onclick.as_ref().unchecked_ref()));
            onclick.forget();
        }
    }
}

fn search_score(query: &str, text: Option<&str>) -> i32 {
    let Some(text) = text.filter(|text| !text.is_empty()) else {
        return 0;
    };
    let lower = text.to_lowercase();
    let query = query.to_lowercase();
    if lower == query {
        100
    } else if lower.starts_with(&query) {
        50
    } else if lower.contains(&query) {
        10
    } else {
        0
    }
}

fn search_entity_sections(state: &FrontendState, query: &str) -> Vec<SearchSectionState> {
    let mut sections = Vec::new();
    for (plugin_id, entities) in &state.store.entities_by_plugin {
        if !state
            .store
            .layers
            .get(plugin_id)
            .is_some_and(|layer| layer.enabled)
        {
            continue;
        }
        let mut results = Vec::new();
        for entity in entities {
            let mut max_score = search_score(query, entity.label.as_deref().or(Some(&entity.id)));
            for value in entity.properties.values() {
                if let Some(text) = value.as_str() {
                    max_score = max_score.max(search_score(query, Some(text)));
                } else if let Some(number) = value.as_f64() {
                    max_score = max_score.max(search_score(query, Some(&number.to_string())));
                }
            }
            if max_score <= 0 {
                continue;
            }
            let mut sub_label = entity
                .properties
                .get("description")
                .and_then(Value::as_str)
                .or_else(|| entity.properties.get("summary").and_then(Value::as_str))
                .map(str::to_owned);
            if let Some(text) = sub_label.clone() {
                let lower = text.to_lowercase();
                let q = query.to_lowercase();
                if let Some(index) = lower.find(&q).filter(|_| !query.trim().is_empty()) {
                    let start = index.saturating_sub(30);
                    let end = (index + query.len() + 30).min(text.len());
                    let mut snippet = text.get(start..end).unwrap_or(&text).to_owned();
                    if start > 0 {
                        snippet = format!("...{snippet}");
                    }
                    if end < text.len() {
                        snippet.push_str("...");
                    }
                    sub_label = Some(snippet);
                } else if text.len() > 60 {
                    // char-boundary-safe truncation: decoded summaries carry
                    // multi-byte UTF-8, and slicing at a fixed byte panics.
                    let truncated: String = text.chars().take(60).collect();
                    sub_label = Some(format!("{truncated}..."));
                }
            }
            results.push(SearchResultItem {
                id: entity.id.clone(),
                label: entity.label.clone().unwrap_or_else(|| entity.id.clone()),
                sub_label,
                score: max_score,
                lat: entity.latitude,
                lon: entity.longitude,
                result_type: "entity".into(),
                plugin_id: Some(plugin_id.clone()),
                entity: Some(entity.clone()),
            });
        }
        if !results.is_empty() {
            results.sort_by_key(|result| -result.score);
            let max_score = results[0].score;
            results.truncate(5);
            sections.push(SearchSectionState {
                title: state
                    .layer_names
                    .get(plugin_id)
                    .cloned()
                    .unwrap_or_else(|| plugin_id.clone()),
                results,
                max_score,
            });
        }
    }
    sections
}

fn categorize_place(types: &[String]) -> &'static str {
    for kind in types {
        if matches!(
            kind.as_str(),
            "street_address"
                | "route"
                | "intersection"
                | "premise"
                | "subpremise"
                | "street_number"
        ) {
            return "address";
        }
        if matches!(
            kind.as_str(),
            "point_of_interest"
                | "natural_feature"
                | "park"
                | "tourist_attraction"
                | "museum"
                | "stadium"
                | "amusement_park"
                | "zoo"
                | "aquarium"
        ) {
            return "landmark";
        }
        if matches!(
            kind.as_str(),
            "establishment"
                | "school"
                | "university"
                | "hospital"
                | "church"
                | "airport"
                | "train_station"
                | "transit_station"
                | "shopping_mall"
                | "store"
                | "restaurant"
                | "lodging"
                | "library"
                | "bank"
                | "local_government_office"
                | "embassy"
        ) {
            return "establishment";
        }
    }
    for kind in types {
        if matches!(
            kind.as_str(),
            "locality"
                | "sublocality"
                | "administrative_area_level_1"
                | "administrative_area_level_2"
                | "country"
                | "postal_code"
                | "geocode"
                | "political"
        ) {
            return "region";
        }
    }
    "address"
}

fn haversine_meters(a_lat: f64, a_lon: f64, b_lat: f64, b_lon: f64) -> f64 {
    let radius = 6_371_000.0_f64;
    let d_lat = (b_lat - a_lat).to_radians();
    let d_lon = (b_lon - a_lon).to_radians();
    let h = (d_lat / 2.0).sin().powi(2)
        + a_lat.to_radians().cos() * b_lat.to_radians().cos() * (d_lon / 2.0).sin().powi(2);
    2.0 * radius * h.sqrt().asin()
}

fn zoom_for_types(types: &[String], viewport: Option<&Value>) -> (f64, f64) {
    if let Some(viewport) = viewport {
        let ne_lat = viewport.pointer("/northeast/lat").and_then(Value::as_f64);
        let ne_lng = viewport.pointer("/northeast/lng").and_then(Value::as_f64);
        let sw_lat = viewport.pointer("/southwest/lat").and_then(Value::as_f64);
        let sw_lng = viewport.pointer("/southwest/lng").and_then(Value::as_f64);
        if let (Some(ne_lat), Some(ne_lng), Some(sw_lat), Some(sw_lng)) =
            (ne_lat, ne_lng, sw_lat, sw_lng)
        {
            let distance = (haversine_meters(sw_lat, sw_lng, ne_lat, ne_lng) * 1.8).max(500.0);
            let pitch = match categorize_place(types) {
                "address" => -40.0,
                "establishment" | "landmark" => -45.0,
                _ => -70.0,
            };
            return (distance, pitch);
        }
    }
    if types.is_empty() {
        return (5_000_000.0, -70.0);
    }
    if types.iter().any(|kind| kind == "locality") {
        return (50_000.0, -50.0);
    }
    match categorize_place(types) {
        "address" => (1_000.0, -40.0),
        "establishment" | "landmark" => (5_000.0, -45.0),
        _ => (5_000_000.0, -70.0),
    }
}

fn highlighted_html(text: &str, query: &str) -> String {
    let query = query.trim();
    if query.is_empty() {
        return escape_html(text);
    }
    let lower = text.to_lowercase();
    let q = query.to_lowercase();
    let mut output = String::new();
    let mut cursor = 0;
    while let Some(relative) = lower[cursor..].find(&q) {
        let start = cursor + relative;
        let end = start + query.len();
        output.push_str(&escape_html(&text[cursor..start]));
        output.push_str("<strong>");
        output.push_str(&escape_html(&text[start..end]));
        output.push_str("</strong>");
        cursor = end;
    }
    output.push_str(&escape_html(&text[cursor..]));
    output
}

fn flat_search_results(sections: &[SearchSectionState]) -> Vec<SearchResultItem> {
    sections
        .iter()
        .flat_map(|section| section.results.iter().cloned())
        .collect()
}

fn display_search_sections(state: &FrontendState) -> Vec<SearchSectionState> {
    let query = state.search_query.trim().to_lowercase();
    if query.is_empty() {
        if state.search_history.is_empty() {
            return vec![];
        }
        return vec![SearchSectionState {
            title: "Recent".into(),
            results: state.search_history.clone(),
            max_score: 0,
        }];
    }
    let matching = state
        .search_history
        .iter()
        .filter(|result| {
            result.label.to_lowercase().contains(&query)
                || result
                    .sub_label
                    .as_deref()
                    .is_some_and(|sub| sub.to_lowercase().contains(&query))
        })
        .cloned()
        .collect::<Vec<_>>();
    let mut sections = state.search_sections.clone();
    if !matching.is_empty() {
        sections.insert(
            0,
            SearchSectionState {
                title: "Recent".into(),
                results: matching,
                max_score: 99,
            },
        );
    }
    sections
}

fn render_search(state: &FrontendState) {
    let Some(dropdown) = document().get_element_by_id("searchDropdown") else {
        return;
    };
    if let Some(input) = document()
        .get_element_by_id("searchInput")
        .and_then(|element| element.dyn_into::<web_sys::HtmlInputElement>().ok())
    {
        if input.value() != state.search_query {
            input.set_value(&state.search_query);
        }
    }
    let sections = display_search_sections(state);
    if !state.search_open {
        let _ = dropdown.class_list().add_1("hidden");
        return;
    }
    let _ = dropdown.class_list().remove_1("hidden");
    if sections.is_empty() {
        dropdown.set_inner_html(if state.search_query.trim().is_empty() {
            ""
        } else {
            r#"<div class="search-empty">No results found.</div>"#
        });
        return;
    }
    let flat = flat_search_results(&sections);
    let mut html = String::new();
    let mut flat_index = 0;
    for section in sections {
        html.push_str(&format!(
            r#"<div class="search-section-title">{}</div>"#,
            escape_html(&section.title)
        ));
        for result in section.results {
            let selected = flat
                .get(state.search_selected_index)
                .is_some_and(|selected| selected.id == result.id);
            html.push_str(&format!(
                r#"<button type="button" class="search-result" data-search-index="{}" data-selected="{}"><span>{}</span>"#,
                flat_index,
                selected,
                highlighted_html(&result.label, &state.search_query)
            ));
            if let Some(sub_label) = &result.sub_label {
                html.push_str(&format!(
                    "<small>{}</small>",
                    highlighted_html(sub_label, &state.search_query)
                ));
            }
            html.push_str("</button>");
            flat_index += 1;
        }
    }
    dropdown.set_inner_html(&html);
    if let Ok(Some(selected)) = dropdown.query_selector(r#"[data-selected='true']"#) {
        let options = web_sys::ScrollIntoViewOptions::new();
        options.set_block(web_sys::ScrollLogicalPosition::Nearest);
        selected.scroll_into_view_with_scroll_into_view_options(&options);
    }
}

fn persist_search_history(history: &[SearchResultItem]) {
    if let Some(storage) =
        web_sys::window().and_then(|window| window.local_storage().ok().flatten())
    {
        if let Ok(json) = serde_json::to_string(history) {
            let _ = storage.set_item("wwv_search_history", &json);
        }
    }
}

fn read_search_history() -> Vec<SearchResultItem> {
    web_sys::window()
        .and_then(|window| window.local_storage().ok().flatten())
        .and_then(|storage| storage.get_item("wwv_search_history").ok().flatten())
        .and_then(|json| serde_json::from_str(&json).ok())
        .unwrap_or_default()
}

fn select_search_result(state: Rc<RefCell<FrontendState>>, result: SearchResultItem) {
    {
        let mut borrowed = state.borrow_mut();
        borrowed
            .search_history
            .retain(|existing| existing.id != result.id);
        borrowed.search_history.insert(0, result.clone());
        borrowed.search_history.truncate(10);
        persist_search_history(&borrowed.search_history);
        borrowed.search_open = false;
        borrowed.search_query.clear();
        borrowed.search_sections.clear();
        borrowed.search_selected_index = 0;
        render_search(&borrowed);
    }
    if result.result_type == "entity" {
        let alt = result
            .entity
            .as_ref()
            .and_then(|entity| entity.altitude)
            .unwrap_or(0.0);
        camera_go_to(result.lat, result.lon, alt, f64::NAN, f64::NAN, f64::NAN);
        if let Some(entity) = &result.entity {
            select_entity(FrontendState::key(entity));
        }
    } else {
        select_entity(String::new());
        spawn_local(async move {
            if let Ok(details) = fetch_json(&format!(
                "/api/places/details?place_id={}",
                js_sys::encode_uri_component(&result.id)
            ))
            .await
            {
                let Some(lat) = details.get("lat").and_then(Value::as_f64) else {
                    return;
                };
                let Some(lon) = details.get("lon").and_then(Value::as_f64) else {
                    return;
                };
                if lat == 0.0 || lon == 0.0 {
                    return;
                }
                let types = details
                    .get("types")
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default()
                    .iter()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect::<Vec<_>>();
                let (distance, pitch) = zoom_for_types(&types, details.get("viewport"));
                camera_go_to(lat, lon, 0.0, distance, pitch, 0.0);
            }
        });
    }
}

async fn perform_search(state: Rc<RefCell<FrontendState>>, query: String, generation: u64) {
    let mut sections = {
        let borrowed = state.borrow();
        search_entity_sections(&borrowed, &query)
    };
    if let Ok(value) = fetch_json(&format!(
        "/api/places/search?input={}",
        js_sys::encode_uri_component(&query)
    ))
    .await
    {
        let predictions = value
            .get("predictions")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let mut results = Vec::new();
        for (index, prediction) in predictions.iter().enumerate() {
            let types = prediction
                .get("types")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default()
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect::<Vec<_>>();
            let category = categorize_place(&types);
            let main_text = prediction
                .get("mainText")
                .and_then(Value::as_str)
                .unwrap_or_else(|| {
                    prediction
                        .get("description")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                });
            results.push(SearchResultItem {
                id: prediction
                    .get("placeId")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_owned(),
                label: main_text.to_owned(),
                sub_label: prediction
                    .get("secondaryText")
                    .and_then(Value::as_str)
                    .filter(|text| !text.is_empty())
                    .map(str::to_owned),
                score: 100 - index as i32,
                lat: 0.0,
                lon: 0.0,
                result_type: if category == "region" {
                    "country"
                } else {
                    "place"
                }
                .into(),
                plugin_id: None,
                entity: None,
            });
        }
        results.retain(|result| !result.id.is_empty());
        if !results.is_empty() {
            let max_score = results[0].score;
            results.truncate(5);
            sections.push(SearchSectionState {
                title: "Places".into(),
                results,
                max_score,
            });
        }
    }
    sections.sort_by_key(|section| -section.max_score);
    let mut borrowed = state.borrow_mut();
    if borrowed.search_generation == generation {
        borrowed.search_sections = sections;
        borrowed.search_selected_index = 0;
        render_search(&borrowed);
    }
}

fn schedule_search(state: Rc<RefCell<FrontendState>>, query: String) {
    let generation = {
        let mut borrowed = state.borrow_mut();
        borrowed.search_generation = borrowed.search_generation.saturating_add(1);
        borrowed.search_generation
    };
    if query.trim().is_empty() {
        state.borrow_mut().search_sections.clear();
        render_search(&state.borrow());
        return;
    }
    let closure_state = state.clone();
    let closure = Closure::<dyn FnMut()>::once(move || {
        spawn_local(perform_search(closure_state, query, generation));
    });
    let _ = web_sys::window()
        .expect("window")
        .set_timeout_with_callback_and_timeout_and_arguments_0(
            closure.as_ref().unchecked_ref(),
            300,
        );
    closure.forget();
}

fn wire_search(state: &Rc<RefCell<FrontendState>>) {
    if let Some(input) = document()
        .get_element_by_id("searchInput")
        .and_then(|element| element.dyn_into::<web_sys::HtmlInputElement>().ok())
    {
        let input_state = state.clone();
        let oninput = Closure::<dyn FnMut()>::new(move || {
            let value = document()
                .get_element_by_id("searchInput")
                .and_then(|element| element.dyn_into::<web_sys::HtmlInputElement>().ok())
                .map(|input| input.value())
                .unwrap_or_default();
            {
                let mut borrowed = input_state.borrow_mut();
                borrowed.search_query = value.clone();
                borrowed.search_open = true;
                borrowed.search_selected_index = 0;
            }
            render_search(&input_state.borrow());
            schedule_search(input_state.clone(), value);
        });
        input.set_oninput(Some(oninput.as_ref().unchecked_ref()));
        oninput.forget();
        let focus_state = state.clone();
        let onfocus = Closure::<dyn FnMut()>::new(move || {
            focus_state.borrow_mut().search_open = true;
            render_search(&focus_state.borrow());
        });
        input.set_onfocus(Some(onfocus.as_ref().unchecked_ref()));
        onfocus.forget();
        let key_state = state.clone();
        let onkeydown = Closure::<dyn FnMut(web_sys::KeyboardEvent)>::new(
            move |event: web_sys::KeyboardEvent| {
                let key = event.key();
                let sections = display_search_sections(&key_state.borrow());
                let flat = flat_search_results(&sections);
                if (key == "ArrowDown" || key == "ArrowUp")
                    && !key_state.borrow().search_open
                    && key_state.borrow().search_query.trim().is_empty()
                {
                    event.prevent_default();
                    key_state.borrow_mut().search_open = true;
                    render_search(&key_state.borrow());
                    return;
                }
                if !key_state.borrow().search_open || flat.is_empty() {
                    return;
                }
                if key == "ArrowDown" {
                    event.prevent_default();
                    let mut borrowed = key_state.borrow_mut();
                    borrowed.search_selected_index =
                        (borrowed.search_selected_index + 1) % flat.len();
                    render_search(&borrowed);
                } else if key == "ArrowUp" {
                    event.prevent_default();
                    let mut borrowed = key_state.borrow_mut();
                    borrowed.search_selected_index =
                        (borrowed.search_selected_index + flat.len() - 1) % flat.len();
                    render_search(&borrowed);
                } else if key == "Enter" {
                    event.prevent_default();
                    let index = key_state.borrow().search_selected_index;
                    if let Some(result) = flat.get(index).cloned() {
                        select_search_result(key_state.clone(), result);
                    }
                } else if key == "Escape" {
                    key_state.borrow_mut().search_open = false;
                    render_search(&key_state.borrow());
                }
            },
        );
        input.set_onkeydown(Some(onkeydown.as_ref().unchecked_ref()));
        onkeydown.forget();
    }
    if let Some(dropdown) = document().get_element_by_id("searchDropdown") {
        let click_state = state.clone();
        let onclick =
            Closure::<dyn FnMut(web_sys::MouseEvent)>::new(move |event: web_sys::MouseEvent| {
                let Some(target) = event
                    .target()
                    .and_then(|target| target.dyn_into::<web_sys::Element>().ok())
                else {
                    return;
                };
                let Ok(Some(button)) = target.closest("[data-search-index]") else {
                    return;
                };
                let Some(index) = button
                    .get_attribute("data-search-index")
                    .and_then(|value| value.parse::<usize>().ok())
                else {
                    return;
                };
                let sections = display_search_sections(&click_state.borrow());
                let flat = flat_search_results(&sections);
                if let Some(result) = flat.get(index).cloned() {
                    select_search_result(click_state.clone(), result);
                }
            });
        let _ =
            dropdown.add_event_listener_with_callback("click", onclick.as_ref().unchecked_ref());
        onclick.forget();
        let hover_state = state.clone();
        let onmouseover =
            Closure::<dyn FnMut(web_sys::MouseEvent)>::new(move |event: web_sys::MouseEvent| {
                let Some(target) = event
                    .target()
                    .and_then(|target| target.dyn_into::<web_sys::Element>().ok())
                else {
                    return;
                };
                let Ok(Some(button)) = target.closest("[data-search-index]") else {
                    return;
                };
                let Some(index) = button
                    .get_attribute("data-search-index")
                    .and_then(|value| value.parse::<usize>().ok())
                else {
                    return;
                };
                let mut borrowed = hover_state.borrow_mut();
                if borrowed.search_selected_index != index {
                    borrowed.search_selected_index = index;
                    render_search(&borrowed);
                }
            });
        let _ = dropdown
            .add_event_listener_with_callback("mouseover", onmouseover.as_ref().unchecked_ref());
        onmouseover.forget();
    }
    let outside_state = state.clone();
    let outside =
        Closure::<dyn FnMut(web_sys::MouseEvent)>::new(move |event: web_sys::MouseEvent| {
            let inside = event
                .target()
                .and_then(|target| target.dyn_into::<web_sys::Element>().ok())
                .and_then(|target| target.closest(".search-bar").ok().flatten())
                .is_some();
            if !inside {
                outside_state.borrow_mut().search_open = false;
                render_search(&outside_state.borrow());
            }
        });
    let _ =
        document().add_event_listener_with_callback("mousedown", outside.as_ref().unchecked_ref());
    outside.forget();
}

fn render_camera_stats(state: &FrontendState) {
    let Some(panel) = document().get_element_by_id("cameraStats") else {
        return;
    };
    let _ = panel
        .class_list()
        .toggle_with_force("camera-stats--collapsed", state.camera_stats_collapsed);
    if let Some(mobile) = document().get_element_by_id("mobileCameraStats") {
        let _ = mobile.class_list().toggle_with_force(
            "mobile-camera-stats--collapsed",
            state.camera_stats_collapsed,
        );
    }
    let values = [
        (
            "cameraLat",
            format!(
                "{:.precision$}",
                state.store.camera_lat,
                precision = if is_mobile_viewport() { 4 } else { 6 }
            ),
        ),
        (
            "cameraLon",
            format!(
                "{:.precision$}",
                state.store.camera_lon,
                precision = if is_mobile_viewport() { 4 } else { 6 }
            ),
        ),
        (
            "cameraAlt",
            if state.store.camera_alt > 10_000.0 {
                if is_mobile_viewport() {
                    format!("{:.1}km", state.store.camera_alt / 1000.0)
                } else {
                    format!("{:.2} km", state.store.camera_alt / 1000.0)
                }
            } else {
                format!("{:.0} m", state.store.camera_alt)
            },
        ),
        (
            "cameraHeading",
            format!("{:.1}°", state.store.camera_heading),
        ),
        ("cameraPitch", format!("{:.1}°", state.store.camera_pitch)),
        ("cameraRoll", format!("{:.1}°", state.store.camera_roll)),
        ("cameraFps", format!("{:.0}", state.store.fps)),
    ];
    for (id, value) in values {
        if let Some(element) = document().get_element_by_id(id) {
            element.set_text_content(Some(&value));
        }
    }
    let mobile_values = [
        ("mobileCameraLat", format!("{:.4}", state.store.camera_lat)),
        ("mobileCameraLon", format!("{:.4}", state.store.camera_lon)),
        (
            "mobileCameraAlt",
            if state.store.camera_alt > 10_000.0 {
                format!("{:.1}km", state.store.camera_alt / 1000.0)
            } else {
                format!("{:.0}m", state.store.camera_alt)
            },
        ),
        (
            "mobileCameraHeading",
            format!("{:.1}°", state.store.camera_heading),
        ),
        ("mobileCameraFps", format!("{:.0}", state.store.fps)),
    ];
    for (id, value) in mobile_values {
        if let Some(element) = document().get_element_by_id(id) {
            element.set_text_content(Some(&value));
        }
    }
}

fn wire_camera_stats(state: &Rc<RefCell<FrontendState>>) {
    for panel_id in ["cameraStats", "mobileCameraStats"] {
        if let Some(panel) = document().get_element_by_id(panel_id) {
            let click_state = state.clone();
            let onclick = Closure::<dyn FnMut()>::new(move || {
                let mut borrowed = click_state.borrow_mut();
                borrowed.camera_stats_collapsed = !borrowed.camera_stats_collapsed;
                render_camera_stats(&borrowed);
            });
            if let Some(element) = panel.dyn_ref::<web_sys::HtmlElement>() {
                element.set_onclick(Some(onclick.as_ref().unchecked_ref()));
            }
            onclick.forget();
        }
    }
}

fn schedule_timeout<F>(milliseconds: i32, callback: F)
where
    F: FnMut() + 'static,
{
    let closure = Closure::<dyn FnMut()>::once(callback);
    let _ = web_sys::window()
        .expect("window")
        .set_timeout_with_callback_and_timeout_and_arguments_0(
            closure.as_ref().unchecked_ref(),
            milliseconds,
        );
    closure.forget();
}

fn add_body_class(class_name: &str) {
    if let Some(body) = document().body() {
        let _ = body.class_list().add_1(class_name);
    }
}

#[wasm_bindgen(js_name = globeReady)]
pub fn globe_ready() {
    APP_STATE.with(|slot| {
        let Some(state) = slot.borrow().as_ref().cloned() else {
            return;
        };
        if state.borrow().boot_started {
            return;
        }
        state.borrow_mut().boot_started = true;
        render_globe_plugin_components(&state.borrow());
    });
    fly_to(20.0, 0.0, 20_000_000.0, 0.0, -85.0, 3.0);
    schedule_timeout(500, || {
        if let Some(overlay) = document().get_element_by_id("bootOverlay") {
            let _ = overlay.class_list().add_1("boot-overlay--hidden");
        }
    });
    schedule_timeout(1_200, || add_body_class("boot-header"));
    schedule_timeout(1_800, || add_body_class("boot-sidebar"));
    schedule_timeout(2_400, || add_body_class("boot-timeline"));
    schedule_timeout(2_700, || add_body_class("boot-controls"));
}

fn render_error_toast(state: &FrontendState) {
    if let Some(toast) = document().get_element_by_id("errorToast") {
        if let Some(message) = &state.store.error_toast_message {
            let _ = toast.class_list().remove_1("hidden");
            if let Some(text) = document().get_element_by_id("errorToastMessage") {
                text.set_text_content(Some(message));
            }
        } else {
            let _ = toast.class_list().add_1("hidden");
        }
    }
}

fn show_error_toast(state: &Rc<RefCell<FrontendState>>, message: String) {
    state.borrow_mut().store.error_toast_message = Some(message.clone());
    render_error_toast(&state.borrow());
    let timeout_state = state.clone();
    schedule_timeout(6_000, move || {
        let mut borrowed = timeout_state.borrow_mut();
        if borrowed.store.error_toast_message.as_ref() == Some(&message) {
            borrowed.store.error_toast_message = None;
            render_error_toast(&borrowed);
        }
    });
}

fn plugin_icon_html(icon: &str, size: u32) -> String {
    if icon.starts_with('/') {
        return format!(
            r#"<img src="{}" alt="" width="{size}" height="{size}" />"#,
            escape_html(icon)
        );
    }
    if !icon.is_empty() && icon.chars().any(|ch| !ch.is_ascii()) {
        return escape_html(icon);
    }
    resolve_lucide_icon(icon, size, "")
}

fn escape_html(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn default_alert_operators(field_type: &str) -> &'static [&'static str] {
    match field_type {
        "number" => &["gt", "lt", "gte", "lte", "eq", "neq", "exists"],
        "boolean" => &["eq", "neq", "exists"],
        _ => &["eq", "neq", "contains", "exists"],
    }
}

fn alert_operators(definition: &AlertFieldDefinition) -> Vec<String> {
    definition.operators.clone().unwrap_or_else(|| {
        default_alert_operators(&definition.field_type)
            .iter()
            .map(|value| (*value).to_owned())
            .collect()
    })
}

fn alert_operator_label(op: &str) -> &'static str {
    match op {
        "gt" => "greater than",
        "lt" => "less than",
        "gte" => "greater than or equal to",
        "lte" => "less than or equal to",
        "eq" => "equals",
        "neq" => "does not equal",
        "contains" => "contains",
        "exists" => "exists",
        _ => "unknown",
    }
}

fn format_alert_value(value: Option<&Value>) -> String {
    match value {
        Some(Value::String(value)) => format!("\"{value}\""),
        Some(Value::Bool(value)) => value.to_string(),
        Some(Value::Number(value)) => value.to_string(),
        _ => String::new(),
    }
}

fn format_alert_condition(
    condition: Option<&Value>,
    definitions: &[AlertFieldDefinition],
) -> String {
    let Some(condition) = condition else {
        return "Invalid condition".into();
    };
    let field = condition.get("field").and_then(Value::as_str).unwrap_or("");
    let op = condition.get("op").and_then(Value::as_str).unwrap_or("");
    if field.is_empty() || op.is_empty() {
        return "Invalid condition".into();
    }
    let label = definitions
        .iter()
        .find(|definition| definition.key == field)
        .map(|definition| definition.label.as_str())
        .unwrap_or(field);
    if op == "exists" {
        format!("{} {}", label, alert_operator_label(op))
    } else {
        format!(
            "{} {} {}",
            label,
            alert_operator_label(op),
            format_alert_value(condition.get("value"))
        )
    }
}

fn initialize_alert_form(state: &mut FrontendState) {
    let Some((plugin_id, definitions)) = state
        .alert_definitions
        .iter()
        .find(|(_, definitions)| !definitions.is_empty())
    else {
        state.alert_form = AlertFormState {
            open: true,
            error: Some("No plugins with alert definitions are installed.".into()),
            ..AlertFormState::default()
        };
        return;
    };
    let definition = &definitions[0];
    let op = alert_operators(definition)
        .first()
        .cloned()
        .unwrap_or_else(|| "eq".into());
    let value_input = match definition.field_type.as_str() {
        "number" => "0",
        "boolean" => "true",
        _ => "",
    }
    .to_owned();
    let existing_name = state.alert_form.name.clone();
    state.alert_form = AlertFormState {
        open: true,
        plugin_id: plugin_id.clone(),
        field_key: definition.key.clone(),
        op,
        value_input,
        name: existing_name,
        saving: false,
        error: None,
    };
}

fn selected_alert_definition<'a>(state: &'a FrontendState) -> Option<&'a AlertFieldDefinition> {
    state
        .alert_definitions
        .get(&state.alert_form.plugin_id)?
        .iter()
        .find(|definition| definition.key == state.alert_form.field_key)
}

fn render_alerts_panel(state: &FrontendState) {
    let should_render = ALERT_RENDERED_REVISION.with(|slot| {
        if *slot.borrow() == state.alert_ui_revision {
            false
        } else {
            *slot.borrow_mut() = state.alert_ui_revision;
            true
        }
    });
    if !should_render {
        return;
    }
    if let Some(badge) = document().get_element_by_id("alertBadge") {
        if state.alert_unread_count == 0 {
            let _ = badge.class_list().add_1("hidden");
        } else {
            let _ = badge.class_list().remove_1("hidden");
            badge.set_text_content(Some(&if state.alert_unread_count > 9 {
                "9+".into()
            } else {
                state.alert_unread_count.to_string()
            }));
        }
    }
    let Some(body) = document().get_element_by_id("alertsPanelBody") else {
        return;
    };
    let mut html = String::new();
    if state.alert_rules_loading && state.alert_rules.is_empty() {
        html.push_str(r#"<p class="alert-loading">Loading rules...</p>"#);
    }
    if let Some(error) = &state.alert_rules_error {
        html.push_str(&format!(
            r#"<p class="alert-error">{}</p>"#,
            escape_html(error)
        ));
    }
    if state.alert_rules.is_empty() && !state.alert_rules_loading {
        html.push_str(r#"<div class="alert-empty"><p>No alert rules yet.</p><p>Create a rule to get notified when live plugin data matches a condition.</p></div>"#);
    }
    if !state.alert_rules.is_empty() {
        html.push_str(r#"<ul class="alert-list">"#);
        for rule in &state.alert_rules {
            let id = rule.get("id").and_then(Value::as_str).unwrap_or("");
            let plugin_id = rule.get("pluginId").and_then(Value::as_str).unwrap_or("");
            let name = rule.get("name").and_then(Value::as_str).unwrap_or("Alert");
            let enabled = rule
                .get("enabled")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            let empty = Vec::new();
            let definitions = state.alert_definitions.get(plugin_id).unwrap_or(&empty);
            let condition = format_alert_condition(rule.get("condition"), definitions);
            html.push_str(&format!(
                r#"<li class="alert-rule"><div class="alert-rule__top"><span class="alert-rule__name">{}</span><button type="button" role="switch" aria-checked="{enabled}" class="alert-switch{}" data-alert-action="toggle" data-rule-id="{}" aria-label="{} rule {}"></button></div><div class="alert-rule__meta">{}</div><div class="alert-rule__condition">{}</div><button type="button" class="alert-delete" data-alert-action="delete" data-rule-id="{}" aria-label="Delete rule {}">Delete</button></li>"#,
                escape_html(name),
                if enabled { " on" } else { "" },
                escape_html(id),
                if enabled { "Disable" } else { "Enable" },
                escape_html(name),
                escape_html(plugin_id),
                escape_html(&condition),
                escape_html(id),
                escape_html(name)
            ));
        }
        html.push_str("</ul>");
    }
    if state.alert_form.open {
        if state.alert_definitions.is_empty() {
            html.push_str(r#"<div class="alert-form"><p class="alert-empty">No plugins with alert definitions are installed.</p><button type="button" class="alert-cancel" data-alert-action="cancel">Cancel</button></div>"#);
        } else {
            let form = &state.alert_form;
            html.push_str(r#"<div class="alert-form" data-testid="alert-rule-form">"#);
            html.push_str(r#"<label>Plugin<select data-alert-field="plugin">"#);
            for (plugin_id, _) in &state.alert_definitions {
                let name = state
                    .layer_names
                    .get(plugin_id)
                    .map(String::as_str)
                    .unwrap_or(plugin_id);
                html.push_str(&format!(
                    r#"<option value="{}"{}>{}</option>"#,
                    escape_html(plugin_id),
                    if plugin_id == &form.plugin_id {
                        " selected"
                    } else {
                        ""
                    },
                    escape_html(name)
                ));
            }
            html.push_str("</select></label>");
            let empty_defs = Vec::new();
            let definitions = state
                .alert_definitions
                .get(&form.plugin_id)
                .unwrap_or(&empty_defs);
            html.push_str(r#"<label>Field<select data-alert-field="field">"#);
            for definition in definitions {
                html.push_str(&format!(
                    r#"<option value="{}"{}>{}</option>"#,
                    escape_html(&definition.key),
                    if definition.key == form.field_key {
                        " selected"
                    } else {
                        ""
                    },
                    escape_html(&definition.label)
                ));
            }
            html.push_str("</select></label>");
            if let Some(definition) = selected_alert_definition(state) {
                html.push_str(r#"<label>Operator<select data-alert-field="op">"#);
                for op in alert_operators(definition) {
                    html.push_str(&format!(
                        r#"<option value="{}"{}>{}</option>"#,
                        escape_html(&op),
                        if op == form.op { " selected" } else { "" },
                        alert_operator_label(&op)
                    ));
                }
                html.push_str("</select></label>");
                if form.op != "exists" {
                    let input_type = if definition.field_type == "number" {
                        "number"
                    } else {
                        "text"
                    };
                    if definition.field_type == "boolean" {
                        html.push_str(&format!(
                            r#"<label>Value<select data-alert-field="value"><option value="true"{}>true</option><option value="false"{}>false</option></select></label>"#,
                            if form.value_input != "false" { " selected" } else { "" },
                            if form.value_input == "false" { " selected" } else { "" }
                        ));
                    } else {
                        html.push_str(&format!(
                            r#"<label>Value<input type="{input_type}" value="{}" data-alert-field="value" /></label>"#,
                            escape_html(&form.value_input)
                        ));
                    }
                }
            }
            html.push_str(&format!(
                r#"<label>Rule name<input type="text" value="{}" data-alert-field="name" placeholder="Name this alert" /></label>"#,
                escape_html(&form.name)
            ));
            if let Some(error) = &form.error {
                html.push_str(&format!(
                    r#"<p class="alert-error">{}</p>"#,
                    escape_html(error)
                ));
            }
            html.push_str(&format!(
                r#"<div class="alert-form__actions"><button type="button" class="alert-create" data-alert-action="create"{}>{}</button><button type="button" class="alert-cancel" data-alert-action="cancel">Cancel</button></div></div>"#,
                if form.saving { " disabled" } else { "" },
                if form.saving { "Saving..." } else { "Create Rule" }
            ));
        }
    } else {
        html.push_str(r#"<button type="button" class="alert-create" data-alert-action="new">New Rule</button>"#);
    }
    body.set_inner_html(&html);
}

fn render_filter_panel(state: &FrontendState) {
    let Some(panel) = document().get_element_by_id("filterPanel") else {
        return;
    };
    let enabled = state
        .dynamic_plugins
        .keys()
        .filter(|id| {
            state
                .store
                .layers
                .get(*id)
                .is_some_and(|layer| layer.enabled)
                && state
                    .filter_definitions
                    .get(*id)
                    .is_some_and(|definitions| !definitions.is_empty())
        })
        .cloned()
        .collect::<Vec<_>>();
    if enabled.is_empty() {
        panel.set_inner_html(r#"<p class="filter-empty">Enable a layer to see its filters.</p>"#);
        return;
    }
    let mut html = String::new();
    for plugin_id in enabled {
        let Some(definitions) = state.filter_definitions.get(&plugin_id) else {
            continue;
        };
        let active = state.store.filters.get(&plugin_id);
        let active_count = active.map(BTreeMap::len).unwrap_or(0);
        let collapsed = state
            .filter_collapsed
            .get(&plugin_id)
            .copied()
            .unwrap_or(false);
        let plugin_name = state
            .layer_names
            .get(&plugin_id)
            .map(String::as_str)
            .unwrap_or(&plugin_id);
        html.push_str(&format!(
            r#"<section class="filter-section" data-plugin-id="{}"><button type="button" class="filter-section__header" data-filter-action="collapse" data-plugin="{}"><span class="filter-section__icon">{}</span><span class="filter-section__name">{}</span>"#,
            escape_html(&plugin_id),
            escape_html(&plugin_id),
            plugin_icon_html(
                state
                    .catalog_manifests
                    .get(&plugin_id)
                    .and_then(|manifest| manifest.icon.as_deref())
                    .unwrap_or(""),
                14
            ),
            escape_html(plugin_name)
        ));
        if active_count > 0 {
            html.push_str(&format!(
                r#"<span class="filter-badge">{active_count}</span>"#
            ));
        }
        html.push_str(&format!(
            r#"<span class="filter-section__chevron {}">▸</span></button>"#,
            if collapsed {
                ""
            } else {
                "filter-section__chevron--open"
            }
        ));
        if !collapsed {
            html.push_str(r#"<div class="filter-section__body">"#);
            for definition in definitions {
                let value = active.and_then(|filters| filters.get(&definition.id));
                let label = escape_html(&definition.label);
                let plugin = escape_html(&plugin_id);
                let filter = escape_html(&definition.id);
                match definition.filter_type {
                    FilterDefinitionType::Text => {
                        let current = match value {
                            Some(FilterValue::Text { value }) => value.as_str(),
                            _ => "",
                        };
                        html.push_str(&format!(
                            r#"<div class="filter-control"><label class="filter-control__label">{label}</label><input class="filter-control__input" type="text" placeholder="Search {}..." value="{}" data-filter-action="text" data-plugin="{plugin}" data-filter="{filter}" /></div>"#,
                            escape_html(&definition.label.to_lowercase()),
                            escape_html(current)
                        ));
                    }
                    FilterDefinitionType::Select => {
                        let selected = match value {
                            Some(FilterValue::Select { values }) => values.clone(),
                            _ => Vec::new(),
                        };
                        html.push_str(&format!(
                            r#"<div class="filter-control"><label class="filter-control__label">{label}</label><div class="filter-chips">"#
                        ));
                        for option in definition.options.clone().unwrap_or_default() {
                            let class = if selected.contains(&option.value) {
                                "filter-chip filter-chip--active"
                            } else {
                                "filter-chip"
                            };
                            html.push_str(&format!(
                                r#"<button type="button" class="{class}" data-filter-action="select" data-plugin="{plugin}" data-filter="{filter}" data-value="{}">{}</button>"#,
                                escape_html(&option.value),
                                escape_html(&option.label)
                            ));
                        }
                        html.push_str("</div></div>");
                    }
                    FilterDefinitionType::Range => {
                        if let Some(range) = &definition.range {
                            let (min_val, max_val) = match value {
                                Some(FilterValue::Range { min, max }) => (*min, *max),
                                _ => (range.min, range.max),
                            };
                            let span = range.max - range.min;
                            let left = if span != 0.0 {
                                ((min_val - range.min) / span * 100.0).clamp(0.0, 100.0)
                            } else {
                                0.0
                            };
                            let right = if span != 0.0 {
                                (100.0 - ((max_val - range.min) / span * 100.0)).clamp(0.0, 100.0)
                            } else {
                                0.0
                            };
                            html.push_str(&format!(
                                r#"<div class="filter-control"><label class="filter-control__label">{label}: {min_val} – {max_val}</label><div class="filter-range"><div class="filter-range__track-bg"></div><div class="filter-range__track-highlight" style="left:{left}%;right:{right}%"></div><input type="range" class="filter-range__slider filter-range__slider--min" min="{}" max="{}" step="{}" value="{min_val}" data-filter-action="range-min" data-plugin="{plugin}" data-filter="{filter}" /><input type="range" class="filter-range__slider filter-range__slider--max" min="{}" max="{}" step="{}" value="{max_val}" data-filter-action="range-max" data-plugin="{plugin}" data-filter="{filter}" /></div></div>"#,
                                range.min, range.max, range.step, range.min, range.max, range.step
                            ));
                        }
                    }
                    FilterDefinitionType::Boolean => {
                        let (text, class) = match value {
                            Some(FilterValue::Boolean { value: true }) => {
                                ("Yes", "filter-toggle filter-toggle--on")
                            }
                            Some(FilterValue::Boolean { value: false }) => {
                                ("No", "filter-toggle filter-toggle--off")
                            }
                            _ => ("All", "filter-toggle"),
                        };
                        html.push_str(&format!(
                            r#"<div class="filter-control filter-control--row"><label class="filter-control__label">{label}</label><button type="button" class="{class}" data-filter-action="boolean" data-plugin="{plugin}" data-filter="{filter}">{text}</button></div>"#
                        ));
                    }
                    FilterDefinitionType::Unknown => {}
                }
            }
            if active_count > 0 {
                html.push_str(&format!(
                    r#"<button type="button" class="filter-clear-btn" data-filter-action="clear" data-plugin="{}">Clear Filters</button>"#,
                    escape_html(&plugin_id)
                ));
            }
            html.push_str("</div>");
        }
        html.push_str("</section>");
    }
    panel.set_inner_html(&html);
}

fn is_mobile_viewport() -> bool {
    web_sys::window()
        .and_then(|window| window.inner_width().ok())
        .and_then(|width| width.as_f64())
        .is_some_and(|width| width < 768.0)
}

fn render_panel_toggles(state: &FrontendState) {
    let mobile = is_mobile_viewport();
    let left_open = if mobile {
        state.store.open_mobile_panel == Some(state::MobilePanel::Left)
    } else {
        state.store.left_sidebar_open
    };
    let right_open = if mobile {
        state.store.open_mobile_panel == Some(state::MobilePanel::Right)
    } else {
        state.store.config_panel_open
    };
    if let Some(panel) = document().query_selector("aside.panel").ok().flatten() {
        panel
            .class_list()
            .toggle_with_force("sidebar-closed", !left_open)
            .ok();
    }
    if let Some(panel) = document().get_element_by_id("configPanel") {
        panel
            .class_list()
            .toggle_with_force("sidebar-closed", !right_open)
            .ok();
    }
    for (id, open, closed_text, open_text) in [
        ("leftPanelToggle", left_open, "›", "‹"),
        ("rightPanelToggle", right_open, "‹", "›"),
    ] {
        if let Some(button) = document().get_element_by_id(id) {
            if id == "rightPanelToggle" {
                if let Some(icon) = document().get_element_by_id("rightPanelToggleIcon") {
                    icon.set_text_content(Some(if open { open_text } else { closed_text }));
                }
            } else {
                button.set_text_content(Some(if open { open_text } else { closed_text }));
            }
            button
                .class_list()
                .toggle_with_force("panel-toggle-btn--open", open)
                .ok();
        }
    }
    if let Some(badge) = document().get_element_by_id("rightFilterBadge") {
        let filter_count = state
            .store
            .filters
            .values()
            .map(BTreeMap::len)
            .sum::<usize>();
        badge.set_text_content(Some(&filter_count.to_string()));
        badge
            .class_list()
            .toggle_with_force("hidden", filter_count == 0 || right_open)
            .ok();
    }
    if let Some(button) = document().get_element_by_id("rightPanelToggle") {
        button
            .class_list()
            .toggle_with_force(
                "panel-toggle-btn--glow",
                mobile && state.store.mobile_right_panel_glow && !right_open,
            )
            .ok();
    }
}

fn wire_floating_stream_refresh() {
    let Some(window) = web_sys::window() else {
        return;
    };
    let mut refresh_tick = 0u32;
    let refresh = Closure::<dyn FnMut()>::new(move || {
        refresh_tick += 1;
        if let Ok(images) = document().query_selector_all("[data-image-stream]") {
            for index in 0..images.length() {
                if let Some(image) = images
                    .item(index)
                    .and_then(|node| node.dyn_into::<web_sys::HtmlImageElement>().ok())
                {
                    let src = image.src();
                    let base = src.split("&_t=").next().unwrap_or(&src);
                    image.set_src(&format!("{base}&_t={refresh_tick}"));
                }
            }
        }
    });
    let _ = window.set_interval_with_callback_and_timeout_and_arguments_0(
        refresh.as_ref().unchecked_ref(),
        10_000,
    );
    refresh.forget();
}

fn wire_panel_toggles(state: &Rc<RefCell<FrontendState>>) {
    for (id, left) in [("leftPanelToggle", true), ("rightPanelToggle", false)] {
        if let Some(button) = document()
            .get_element_by_id(id)
            .and_then(|element| element.dyn_into::<web_sys::HtmlElement>().ok())
        {
            let click_state = state.clone();
            let onclick = Closure::<dyn FnMut()>::new(move || {
                let mobile = is_mobile_viewport();
                let mut borrowed = click_state.borrow_mut();
                if mobile {
                    borrowed.store.set_open_mobile_panel(Some(if left {
                        state::MobilePanel::Left
                    } else {
                        state::MobilePanel::Right
                    }));
                } else if left {
                    borrowed.store.toggle_left_sidebar();
                } else {
                    borrowed.store.toggle_config_panel();
                }
                render_ui(&borrowed);
            });
            button.set_onclick(Some(onclick.as_ref().unchecked_ref()));
            onclick.forget();
        }
    }
    if let Some(window) = web_sys::window() {
        let resize_state = state.clone();
        let onresize = Closure::<dyn FnMut()>::new(move || {
            render_panel_toggles(&resize_state.borrow());
        });
        window.set_onresize(Some(onresize.as_ref().unchecked_ref()));
        onresize.forget();
    }
    render_panel_toggles(&state.borrow());
}

fn render_reload_toast(state: &FrontendState) {
    if let Some(toast) = document().get_element_by_id("reloadToast") {
        toast
            .class_list()
            .toggle_with_force(
                "hidden",
                !state.plugin_needs_reload || state.reload_toast_dismissed,
            )
            .ok();
    }
}

fn wire_reload_toast(state: &Rc<RefCell<FrontendState>>) {
    if let Some(button) = document()
        .get_element_by_id("reloadToastReload")
        .and_then(|element| element.dyn_into::<web_sys::HtmlElement>().ok())
    {
        let onclick = Closure::<dyn FnMut()>::new(move || {
            if let Some(window) = web_sys::window() {
                window.location().reload().ok();
            }
        });
        button.set_onclick(Some(onclick.as_ref().unchecked_ref()));
        onclick.forget();
    }
    if let Some(button) = document()
        .get_element_by_id("reloadToastDismiss")
        .and_then(|element| element.dyn_into::<web_sys::HtmlElement>().ok())
    {
        let click_state = state.clone();
        let onclick = Closure::<dyn FnMut()>::new(move || {
            click_state.borrow_mut().reload_toast_dismissed = true;
            render_reload_toast(&click_state.borrow());
        });
        button.set_onclick(Some(onclick.as_ref().unchecked_ref()));
        onclick.forget();
    }
}

fn render_unverified_dialog(state: &FrontendState) {
    let Some(overlay) = document().get_element_by_id("unverifiedPluginOverlay") else {
        return;
    };
    overlay
        .class_list()
        .toggle_with_force("hidden", state.pending_unverified_plugins.is_empty())
        .ok();
    let count = state.pending_unverified_plugins.len();
    set_text(
        "unverifiedSubtitle",
        &format!(
            "{count} plugin{} not verified by WorldWideView. Select which to install.",
            if count == 1 { "" } else { "s" }
        ),
    );
    if let Some(list) = document().get_element_by_id("unverifiedPluginList") {
        let html = state
            .pending_unverified_plugins
            .iter()
            .filter_map(|manifest| {
                let id = manifest.get("id").and_then(Value::as_str)?;
                let name = manifest
                    .get("name")
                    .and_then(Value::as_str)
                    .unwrap_or(id);
                let checked = if state.unverified_selected.contains(id) {
                    " checked"
                } else {
                    ""
                };
                Some(format!(
                    r#"<li class="unverified-item" data-unverified-id="{}"><input type="checkbox" class="unverified-checkbox"{} /><span>{}</span></li>"#,
                    escape_html(id),
                    checked,
                    escape_html(name)
                ))
            })
            .collect::<String>();
        list.set_inner_html(&html);
    }
    if let Some(button) = document()
        .get_element_by_id("unverifiedApprove")
        .and_then(|element| element.dyn_into::<web_sys::HtmlElement>().ok())
    {
        let selected = state.unverified_selected.len();
        button.set_text_content(Some(&if state.unverified_dialog_loading {
            "Installing…".to_owned()
        } else {
            format!("Install Selected ({selected})")
        }));
        if state.unverified_dialog_loading || selected == 0 {
            button.set_attribute("disabled", "").ok();
        } else {
            button.remove_attribute("disabled").ok();
        }
    }
}

fn wire_unverified_dialog(state: &Rc<RefCell<FrontendState>>) {
    let Some(overlay) = document()
        .get_element_by_id("unverifiedPluginOverlay")
        .and_then(|element| element.dyn_into::<web_sys::HtmlElement>().ok())
    else {
        return;
    };
    let click_state = state.clone();
    let onclick =
        Closure::<dyn FnMut(web_sys::MouseEvent)>::new(move |event: web_sys::MouseEvent| {
            let Some(target) = event
                .target()
                .and_then(|target| target.dyn_into::<web_sys::Element>().ok())
            else {
                return;
            };
            if target
                .closest("#unverifiedDenyAll")
                .ok()
                .flatten()
                .is_some()
            {
                let pending = click_state.borrow().pending_unverified_plugins.clone();
                for manifest in &pending {
                    if let Some(id) = manifest.get("id").and_then(Value::as_str) {
                        deny_unverified_plugin(id);
                    }
                }
                {
                    let mut borrowed = click_state.borrow_mut();
                    borrowed.pending_unverified_plugins.clear();
                    borrowed.unverified_selected.clear();
                    borrowed.unverified_dialog_loading = false;
                }
                render_unverified_dialog(&click_state.borrow());
                return;
            }
            if target
                .closest("#unverifiedApprove")
                .ok()
                .flatten()
                .is_some()
            {
                let (approved_ids, pending) = {
                    let borrowed = click_state.borrow();
                    (
                        borrowed.unverified_selected.clone(),
                        borrowed.pending_unverified_plugins.clone(),
                    )
                };
                if approved_ids.is_empty() {
                    return;
                }
                for manifest in &pending {
                    if let Some(id) = manifest.get("id").and_then(Value::as_str) {
                        if approved_ids.contains(id) {
                            approve_unverified_plugin(id);
                        }
                    }
                }
                click_state.borrow_mut().unverified_dialog_loading = true;
                render_unverified_dialog(&click_state.borrow());
                {
                    let mut borrowed = click_state.borrow_mut();
                    borrowed.pending_unverified_plugins.clear();
                    borrowed.unverified_selected.clear();
                    borrowed.unverified_dialog_loading = false;
                }
                render_unverified_dialog(&click_state.borrow());
                let next_state = click_state.clone();
                spawn_local(async move { sync_marketplace_plugins(next_state).await });
                return;
            }
            let Ok(Some(item)) = target.closest("[data-unverified-id]") else {
                return;
            };
            let Some(plugin_id) = item.get_attribute("data-unverified-id") else {
                return;
            };
            let mut borrowed = click_state.borrow_mut();
            if borrowed.unverified_selected.contains(&plugin_id) {
                borrowed.unverified_selected.remove(&plugin_id);
            } else {
                borrowed.unverified_selected.insert(plugin_id);
            }
            drop(borrowed);
            render_unverified_dialog(&click_state.borrow());
        });
    overlay.set_onclick(Some(onclick.as_ref().unchecked_ref()));
    onclick.forget();
    render_unverified_dialog(&state.borrow());
}

fn render_globe_plugin_components(state: &FrontendState) {
    if !state.boot_started {
        return;
    }
    let Some(host) = document().get_element_by_id("pluginGlobeHost") else {
        return;
    };
    let mut expected = BTreeSet::new();
    for plugin_id in state.dynamic_plugins.keys() {
        if !has_plugin_component(plugin_id, "globe") {
            continue;
        }
        expected.insert(plugin_id.clone());
        let selector = format!(r#"[data-globe-plugin-host='{plugin_id}']"#);
        let element = host.query_selector(&selector).ok().flatten().or_else(|| {
            let element = document().create_element("div").ok()?;
            element
                .set_attribute("class", "plugin-globe-component-host")
                .ok()?;
            element
                .set_attribute("data-globe-plugin-host", plugin_id)
                .ok()?;
            host.append_child(&element).ok()?;
            Some(element)
        });
        let Some(element) = element else { continue };
        let enabled = state
            .store
            .layers
            .get(plugin_id)
            .is_some_and(|layer| layer.enabled);
        let enabled_text = enabled.to_string();
        if element.get_attribute("data-enabled").as_deref() == Some(enabled_text.as_str()) {
            continue;
        }
        element.set_attribute("data-enabled", &enabled_text).ok();
        let props = json!({"pluginId":plugin_id,"enabled":enabled}).to_string();
        let promise = render_plugin_component(plugin_id, "globe", element.into(), &props);
        spawn_local(async move {
            let _ = wasm_bindgen_futures::JsFuture::from(promise).await;
        });
    }
    for element in selector_elements("[data-globe-plugin-host]") {
        let Some(plugin_id) = element.get_attribute("data-globe-plugin-host") else {
            continue;
        };
        if !expected.contains(&plugin_id) {
            unmount_plugin_component(element.clone().into());
            element.remove();
        }
    }
}

fn render_ui(state: &FrontendState) {
    set_text("entityCount", &state.entity_count().to_string());
    render_favorites(state);
    render_geojson_import(state);
    render_plugin_management(state);
    render_data_config(state);
    render_hover_card(state);
    render_floating_streams(state);
    render_panel_toggles(state);
    render_bottom_panel(state);
    render_globe_plugin_components(state);
    render_reload_toast(state);
    if let Some(stack) = document().get_element_by_id("alertToastStack") {
        stack.set_inner_html("");
        for toast in &state.alert_toasts {
            let Ok(card) = document().create_element("div") else {
                continue;
            };
            card.set_class_name("alert-toast");
            let title = toast
                .get("ruleName")
                .and_then(Value::as_str)
                .unwrap_or("Alert");
            let entity = toast
                .get("entityLabel")
                .and_then(Value::as_str)
                .unwrap_or("entity");
            let plugin = toast
                .get("pluginId")
                .and_then(Value::as_str)
                .unwrap_or("plugin");
            card.set_attribute("role", "status").ok();
            card.set_inner_html(&format!(
                r#"<div class="alert-toast__icon" aria-hidden="true">◉</div><div class="alert-toast__body"><div class="alert-toast__title">{}</div><div class="alert-toast__detail">{} · {}</div></div>"#,
                escape_html(title),
                escape_html(entity),
                escape_html(plugin)
            ));
            if let Ok(button) = document().create_element("button") {
                button.set_class_name("alert-toast__dismiss");
                button.set_attribute("type", "button").ok();
                button.set_attribute("aria-label", "Dismiss alert").ok();
                button.set_text_content(Some("×"));
                if let Some(toast_id) = toast.get("id").and_then(Value::as_str).map(str::to_owned) {
                    let onclick = Closure::<dyn FnMut()>::new(move || {
                        APP_STATE.with(|slot| {
                            if let Some(state) = slot.borrow().as_ref().cloned() {
                                state.borrow_mut().alert_toasts.retain(|item| {
                                    item.get("id").and_then(Value::as_str) != Some(&toast_id)
                                });
                                sync(&state);
                            }
                        });
                    });
                    if let Ok(button) = button.dyn_into::<web_sys::HtmlElement>() {
                        button.set_onclick(Some(onclick.as_ref().unchecked_ref()));
                        let _ = card.append_child(&button);
                    }
                    onclick.forget();
                }
            }
            let _ = stack.append_child(&card);
        }
    }
    let Some(list) = document().get_element_by_id("layerList") else {
        return;
    };
    list.set_inner_html("");
    let counts = state.layer_counts();
    let mut ids = state.layer_names.keys().cloned().collect::<Vec<_>>();
    for id in counts.keys() {
        if !ids.contains(id) {
            ids.push(id.clone())
        }
    }
    ids.sort_by(|left, right| {
        let category_of = |id: &String| {
            state
                .catalog_manifests
                .get(id)
                .and_then(|manifest| manifest.category.clone())
                .unwrap_or_else(|| "custom".into())
        };
        let name_of = |id: &String| {
            state
                .catalog_manifests
                .get(id)
                .map(|manifest| manifest.name.clone())
                .or_else(|| state.layer_names.get(id).cloned())
                .unwrap_or_else(|| id.clone())
        };
        category_of(left)
            .cmp(&category_of(right))
            .then_with(|| name_of(left).cmp(&name_of(right)))
    });
    let query = state.layer_search_query.trim().to_lowercase();
    let mut current_category: Option<String> = None;
    for id in ids {
        let manifest = state.catalog_manifests.get(&id);
        if !query.is_empty() {
            let name = manifest
                .map(|manifest| manifest.name.as_str())
                .or_else(|| state.layer_names.get(&id).map(String::as_str))
                .unwrap_or(&id);
            if !name.to_lowercase().contains(&query) && !id.to_lowercase().contains(&query) {
                continue;
            }
        }
        let layer = state.store.layers.get(&id);
        let enabled = layer.is_some_and(|layer| layer.enabled);
        let loading = layer.is_some_and(|layer| layer.loading);
        let count = layer.map(|layer| layer.entity_count).unwrap_or(0);
        let name = manifest
            .map(|manifest| manifest.name.as_str())
            .or_else(|| state.layer_names.get(&id).map(String::as_str))
            .unwrap_or(&id);
        let description = manifest
            .and_then(|manifest| manifest.description.as_deref())
            .unwrap_or("");
        let icon = manifest
            .and_then(|manifest| manifest.icon.as_deref())
            .unwrap_or("");
        let icon_html = plugin_icon_html(icon, 18);
        let entry = manifest
            .and_then(|manifest| manifest.entry.as_deref())
            .unwrap_or("");
        let trust_html = if entry.starts_with("/plugins-local/")
            || entry.starts_with("http://localhost")
            || entry.starts_with("http://127.0.0.1")
        {
            format!(
                r#"<span class="layer-item__local-icon" aria-label="Local plugin" data-tooltip="Local plugin: {}" title="Local plugin">🔧</span>"#,
                escape_html(name)
            )
        } else if manifest.and_then(|manifest| manifest.trust.as_deref()) == Some("unverified") {
            r#"<span class="layer-item__unverified-icon" aria-label="Unverified plugin" data-tooltip="Unverified plugin, use at your own risk" title="Unverified plugin, use at your own risk">⚠</span>"#.to_owned()
        } else {
            String::new()
        };
        let count_html = if enabled && !loading && count > 0 {
            format!(r#"<span class="layer-item__count">{}</span>"#, count)
        } else {
            String::new()
        };
        let freshness_html = layer
            .and_then(|layer| layer.fetched_at.as_deref())
            .filter(|_| enabled && !loading)
            .and_then(|fetched| {
                let parsed = chrono::DateTime::parse_from_rfc3339(fetched).ok()?;
                let age_ms = (chrono::Utc::now() - parsed.with_timezone(&chrono::Utc))
                    .num_milliseconds()
                    .max(0);
                let tier = if age_ms < 300_000 {
                    "fresh"
                } else if age_ms < 900_000 {
                    "aging"
                } else {
                    "stale"
                };
                Some(format!(
                    r#"<span class="layer-item__freshness layer-item__freshness--{tier}" data-tooltip="Data fetched at {} (server time)" title="Data fetched at {} (server time)">{}</span>"#,
                    parsed.to_rfc3339_opts(chrono::SecondsFormat::Millis, true),
                    parsed.to_rfc3339_opts(chrono::SecondsFormat::Millis, true),
                    parsed.format("%H:%M:%SZ")
                ))
            })
            .unwrap_or_default();
        let budget_html = if enabled
            && !loading
            && layer
                .and_then(|layer| layer.budget_exceeded)
                .unwrap_or(false)
        {
            format!(
                r#"<span class="layer-item__budget-badge" aria-label="Entity budget exceeded">rendering {} of {}</span>"#,
                layer
                    .and_then(|layer| layer.rendered_count)
                    .unwrap_or(count),
                count
            )
        } else {
            String::new()
        };
        let empty_html = if enabled && !loading && count == 0 {
            let rows = if let Some(health) = state.store.seeder_health.get(&id) {
                [
                    (
                        "Seeder has never run successfully.",
                        health.last_run.is_none(),
                    ),
                    (
                        "Seeder is stale — it has not refreshed within its expected window.",
                        health.stale,
                    ),
                    (
                        "Seeder reported an error on its last run.",
                        health.last_error.is_some(),
                    ),
                    (
                        "Seeder has accumulated repeated failures.",
                        health.failure_count > 0,
                    ),
                ]
                .iter()
                .map(|(label, suspect)| {
                    format!(
                        r#"<li class="seeder-empty-checklist__row{}"><span>{}</span>{}</li>"#,
                        if *suspect {
                            " seeder-empty-checklist__row--suspect"
                        } else {
                            ""
                        },
                        if *suspect { "✕" } else { "✓" },
                        escape_html(label)
                    )
                })
                .collect::<String>()
            } else {
                r#"<li class="seeder-empty-checklist__row"><span>?</span>No seeder health reported yet — check that the data engine is running.</li><li class="seeder-empty-checklist__row"><span>?</span>Tip: enable the Data Layers toggle and wait for the seeder to run for the first time.</li>"#.to_owned()
            };
            format!(
                r#"<details class="seeder-empty-checklist"><summary>Why is my layer empty?</summary><ul class="seeder-empty-checklist__rows">{rows}</ul></details>"#
            )
        } else {
            String::new()
        };
        let health_html = if let Some(health) = state.store.seeder_health.get(&id) {
            let (class, label, title_text) = if let Some(error) = &health.last_error {
                (
                    "seeder-health-badge seeder-health-badge--error",
                    "error",
                    format!("Seeder error: {error}"),
                )
            } else if health.stale {
                (
                    "seeder-health-badge seeder-health-badge--stale",
                    "stale",
                    "Seeder is stale (last run exceeded its expected freshness window)".into(),
                )
            } else {
                (
                    "seeder-health-badge seeder-health-badge--live",
                    "live",
                    "Seeder is live".into(),
                )
            };
            format!(
                r#"<span class="{class}" data-tooltip="{}" title="{}">{label}</span>"#,
                escape_html(&title_text),
                escape_html(&title_text)
            )
        } else {
            String::new()
        };
        let spinner = if enabled && loading {
            r#"<span class="layer-item__spinner" aria-label="Loading"></span>"#
        } else {
            ""
        };
        let toggle_class = if enabled {
            "layer-toggle layer-item__toggle layer-item__toggle--on active"
        } else {
            "layer-toggle layer-item__toggle"
        };
        let toggle_label = if enabled { "enabled" } else { "disabled" };
        let category = manifest
            .and_then(|manifest| manifest.category.as_deref())
            .unwrap_or("custom");
        let category_label = match category {
            "aviation" => "Aviation",
            "maritime" => "Maritime",
            "natural-disaster" => "Natural Disasters",
            "conflict" => "Conflict",
            "infrastructure" => "Infrastructure",
            "cyber" => "Cyber",
            "economic" => "Economic",
            "custom" => "Custom",
            other => other,
        };
        let category_header = if current_category.as_deref() == Some(category) {
            String::new()
        } else {
            current_category = Some(category.to_owned());
            format!(
                r#"<div class="layer-category-label">{}</div>"#,
                escape_html(category_label)
            )
        };
        let html = format!(
            r#"{category_header}<section class="layer layer-item{}" data-plugin-id="{}"><span class="layer-item__icon">{icon_html}</span><div class="layer-item__info"><div class="layer-item__header"><strong class="layer-item__name">{}</strong>{trust_html}</div><div class="layer-item__desc">{}</div><div class="layer-item__footer">{count_html}{freshness_html}{budget_html}{health_html}{empty_html}</div></div>{spinner}<button class="{toggle_class}" type="button">{toggle_label}</button></section>"#,
            if state.store.highlight_layer_id.as_deref() == Some(id.as_str()) {
                " layer-item--selected"
            } else {
                ""
            },
            escape_html(&id),
            escape_html(name),
            escape_html(description)
        );
        if let Ok(holder) = document().create_element("div") {
            holder.set_inner_html(&html);
            while let Some(child) = holder.first_child() {
                let _ = list.append_child(&child);
            }
        }
    }
    render_filter_panel(state);
    render_alerts_panel(state);
}

fn refresh_filtered_entities(state: &Rc<RefCell<FrontendState>>) {
    {
        let borrowed = state.borrow();
        render_entities(&borrowed);
    }
    schedule_debounced_globe_state_sync(state);
}

fn apply_filter_control(state: &Rc<RefCell<FrontendState>>, element: &web_sys::Element) {
    let Some(action) = element.get_attribute("data-filter-action") else {
        return;
    };
    let Some(plugin_id) = element.get_attribute("data-plugin") else {
        return;
    };
    let filter_id = element.get_attribute("data-filter").unwrap_or_default();
    let input_value = element
        .dyn_ref::<web_sys::HtmlInputElement>()
        .map(web_sys::HtmlInputElement::value);
    let mut full_sync = false;
    let mut apply_change = false;
    {
        let mut borrowed = state.borrow_mut();
        match action.as_str() {
            "collapse" => {
                let current = borrowed
                    .filter_collapsed
                    .get(&plugin_id)
                    .copied()
                    .unwrap_or(false);
                borrowed.filter_collapsed.insert(plugin_id, !current);
                full_sync = true;
            }
            "clear" => {
                borrowed.store.clear_filters(&plugin_id);
                full_sync = true;
                apply_change = true;
            }
            "text" => {
                if let Some(value) = input_value {
                    borrowed
                        .store
                        .set_filter(&plugin_id, &filter_id, FilterValue::Text { value });
                    apply_change = true;
                }
            }
            "select" => {
                if let Some(value) = element.get_attribute("data-value") {
                    let mut values = borrowed
                        .store
                        .filters
                        .get(&plugin_id)
                        .and_then(|filters| filters.get(&filter_id))
                        .and_then(|filter| match filter {
                            FilterValue::Select { values } => Some(values.clone()),
                            _ => None,
                        })
                        .unwrap_or_default();
                    if let Some(index) = values.iter().position(|item| item == &value) {
                        values.remove(index);
                    } else {
                        values.push(value);
                    }
                    borrowed.store.set_filter(
                        &plugin_id,
                        &filter_id,
                        FilterValue::Select { values },
                    );
                    full_sync = true;
                    apply_change = true;
                }
            }
            "range-min" | "range-max" => {
                if let Some(raw) = input_value.and_then(|value| value.parse::<f64>().ok()) {
                    let Some(definition) =
                        borrowed
                            .filter_definitions
                            .get(&plugin_id)
                            .and_then(|definitions| {
                                definitions
                                    .iter()
                                    .find(|definition| definition.id == filter_id)
                            })
                    else {
                        return;
                    };
                    let Some(range) = &definition.range else {
                        return;
                    };
                    let (mut min, mut max) = borrowed
                        .store
                        .filters
                        .get(&plugin_id)
                        .and_then(|filters| filters.get(&filter_id))
                        .and_then(|filter| match filter {
                            FilterValue::Range { min, max } => Some((*min, *max)),
                            _ => None,
                        })
                        .unwrap_or((range.min, range.max));
                    if action == "range-min" {
                        min = raw.min(max);
                    } else {
                        max = raw.max(min);
                    }
                    borrowed.store.set_filter(
                        &plugin_id,
                        &filter_id,
                        FilterValue::Range { min, max },
                    );
                    apply_change = true;
                }
            }
            "boolean" => {
                let next = match borrowed
                    .store
                    .filters
                    .get(&plugin_id)
                    .and_then(|filters| filters.get(&filter_id))
                {
                    Some(FilterValue::Boolean { value: true }) => false,
                    _ => true,
                };
                borrowed.store.set_filter(
                    &plugin_id,
                    &filter_id,
                    FilterValue::Boolean { value: next },
                );
                full_sync = true;
                apply_change = true;
            }
            _ => {}
        }
    }
    if apply_change {
        if full_sync {
            sync(state);
        } else {
            refresh_filtered_entities(state);
        }
    } else if full_sync {
        render_filter_panel(&state.borrow());
    }
}

fn set_alert_form_defaults(state: &mut FrontendState, plugin_changed: bool, field_changed: bool) {
    let plugin_id = state.alert_form.plugin_id.clone();
    let Some(definitions) = state.alert_definitions.get(&plugin_id) else {
        return;
    };
    if plugin_changed {
        if let Some(first) = definitions.first() {
            state.alert_form.field_key = first.key.clone();
        }
    }
    let field_key = state.alert_form.field_key.clone();
    let Some(definition) = definitions
        .iter()
        .find(|definition| definition.key == field_key)
        .or_else(|| definitions.first())
    else {
        return;
    };
    if field_changed || plugin_changed {
        state.alert_form.field_key = definition.key.clone();
        state.alert_form.op = alert_operators(definition)
            .first()
            .cloned()
            .unwrap_or_else(|| "eq".into());
        state.alert_form.value_input = match definition.field_type.as_str() {
            "number" => "0".into(),
            "boolean" => "true".into(),
            _ => String::new(),
        };
    }
}

fn submit_alert_form(state: Rc<RefCell<FrontendState>>) {
    let payload = {
        let borrowed = state.borrow();
        let form = &borrowed.alert_form;
        let Some(definition) = selected_alert_definition(&borrowed).cloned() else {
            return;
        };
        if form.name.trim().is_empty() {
            drop(borrowed);
            let mut borrowed = state.borrow_mut();
            borrowed.alert_form.error = Some("Give the rule a name.".into());
            borrowed.alert_ui_revision += 1;
            render_alerts_panel(&borrowed);
            return;
        }
        if !alert_operators(&definition).contains(&form.op) {
            drop(borrowed);
            let mut borrowed = state.borrow_mut();
            borrowed.alert_form.error =
                Some("The chosen operator is not valid for this field type.".into());
            borrowed.alert_ui_revision += 1;
            render_alerts_panel(&borrowed);
            return;
        }
        let mut condition = serde_json::json!({"field":form.field_key,"op":form.op});
        if form.op != "exists" {
            let parsed = match definition.field_type.as_str() {
                "number" => match form.value_input.trim().parse::<f64>() {
                    Ok(number) if form.value_input.trim() != "" => Value::from(number),
                    _ => {
                        drop(borrowed);
                        let mut borrowed = state.borrow_mut();
                        borrowed.alert_form.error = Some("Enter a valid number.".into());
                        borrowed.alert_ui_revision += 1;
                        render_alerts_panel(&borrowed);
                        return;
                    }
                },
                "boolean" => Value::from(form.value_input == "true"),
                _ => Value::from(form.value_input.clone()),
            };
            condition["value"] = parsed;
        }
        serde_json::json!({
            "pluginId": form.plugin_id,
            "name": form.name.trim(),
            "condition": condition,
        })
    };
    {
        let mut borrowed = state.borrow_mut();
        borrowed.alert_form.saving = true;
        borrowed.alert_form.error = None;
        borrowed.alert_ui_revision += 1;
        render_alerts_panel(&borrowed);
    }
    spawn_local(async move {
        match post_json("/api/alerts", payload).await {
            Ok(_) => {
                {
                    let mut borrowed = state.borrow_mut();
                    borrowed.alert_form = AlertFormState::default();
                    borrowed.alert_ui_revision += 1;
                }
                refresh_alert_rules(state.clone()).await;
            }
            Err(error) => {
                let mut borrowed = state.borrow_mut();
                borrowed.alert_form.saving = false;
                borrowed.alert_form.error = Some(error);
                borrowed.alert_ui_revision += 1;
                render_alerts_panel(&borrowed);
            }
        }
    });
}

fn apply_alert_action(state: &Rc<RefCell<FrontendState>>, element: &web_sys::Element) {
    let Some(action) = element.get_attribute("data-alert-action") else {
        return;
    };
    match action.as_str() {
        "new" => {
            let mut borrowed = state.borrow_mut();
            initialize_alert_form(&mut borrowed);
            borrowed.alert_ui_revision += 1;
            render_alerts_panel(&borrowed);
        }
        "cancel" => {
            let mut borrowed = state.borrow_mut();
            borrowed.alert_form = AlertFormState::default();
            borrowed.alert_ui_revision += 1;
            render_alerts_panel(&borrowed);
        }
        "create" => submit_alert_form(state.clone()),
        "toggle" => {
            let Some(id) = element.get_attribute("data-rule-id") else {
                return;
            };
            let Some(enabled) = state
                .borrow()
                .alert_rules
                .iter()
                .find(|rule| rule.get("id").and_then(Value::as_str) == Some(id.as_str()))
                .and_then(|rule| rule.get("enabled").and_then(Value::as_bool))
            else {
                return;
            };
            let next = !enabled;
            {
                let mut borrowed = state.borrow_mut();
                for rule in &mut borrowed.alert_rules {
                    if rule.get("id").and_then(Value::as_str) == Some(id.as_str()) {
                        rule["enabled"] = Value::from(next);
                    }
                }
                borrowed.alert_ui_revision += 1;
                render_alerts_panel(&borrowed);
            }
            let toggle_state = state.clone();
            spawn_local(async move {
                let result = patch_json(
                    &format!("/api/alerts/{id}"),
                    serde_json::json!({"enabled":next}),
                )
                .await;
                if result.is_err() {
                    refresh_alert_rules(toggle_state.clone()).await;
                }
            });
        }
        "delete" => {
            let Some(id) = element.get_attribute("data-rule-id") else {
                return;
            };
            let confirmed = web_sys::window()
                .and_then(|window| window.confirm_with_message("Delete this alert rule?").ok())
                .unwrap_or(false);
            if !confirmed {
                return;
            }
            let delete_state = state.clone();
            spawn_local(async move {
                if delete_json(&format!("/api/alerts/{id}")).await.is_ok() {
                    refresh_alert_rules(delete_state).await;
                }
            });
        }
        _ => {}
    }
}

fn apply_alert_field_input(
    state: &Rc<RefCell<FrontendState>>,
    element: &web_sys::Element,
    select_change: bool,
) {
    let Some(field) = element.get_attribute("data-alert-field") else {
        return;
    };
    let value = element
        .dyn_ref::<web_sys::HtmlInputElement>()
        .map(web_sys::HtmlInputElement::value)
        .or_else(|| {
            element
                .dyn_ref::<web_sys::HtmlSelectElement>()
                .map(web_sys::HtmlSelectElement::value)
        })
        .unwrap_or_default();
    let mut rerender = false;
    {
        let mut borrowed = state.borrow_mut();
        match field.as_str() {
            "name" => borrowed.alert_form.name = value,
            "value" => {
                borrowed.alert_form.value_input = value;
                rerender = select_change && borrowed.alert_form.op == "exists";
            }
            "op" if select_change => {
                borrowed.alert_form.op = value;
                rerender = true;
            }
            "field" if select_change => {
                borrowed.alert_form.field_key = value;
                set_alert_form_defaults(&mut borrowed, false, true);
                rerender = true;
            }
            "plugin" if select_change => {
                borrowed.alert_form.plugin_id = value;
                set_alert_form_defaults(&mut borrowed, true, true);
                rerender = true;
            }
            _ => {}
        }
        if rerender {
            borrowed.alert_ui_revision += 1;
            render_alerts_panel(&borrowed);
        }
    }
}

fn wire_alerts(state: &Rc<RefCell<FrontendState>>) {
    if let Some(button) = document().get_element_by_id("alertsButton") {
        let click_state = state.clone();
        let onclick = Closure::<dyn FnMut()>::new(move || {
            {
                let mut borrowed = click_state.borrow_mut();
                borrowed.alert_panel_open = true;
                borrowed.alert_unread_count = 0;
                borrowed.alert_ui_revision += 1;
                render_alerts_panel(&borrowed);
            }
            set_config_tab("alerts");
            let refresh_state = click_state.clone();
            spawn_local(async move { refresh_alert_rules(refresh_state).await });
        });
        if let Some(element) = button.dyn_ref::<web_sys::HtmlElement>() {
            element.set_onclick(Some(onclick.as_ref().unchecked_ref()));
        }
        onclick.forget();
    }
    if let Some(button) = document().get_element_by_id("alertsClose") {
        let click_state = state.clone();
        let onclick = Closure::<dyn FnMut()>::new(move || {
            let mut borrowed = click_state.borrow_mut();
            borrowed.alert_panel_open = false;
            borrowed.alert_ui_revision += 1;
            render_alerts_panel(&borrowed);
        });
        if let Some(element) = button.dyn_ref::<web_sys::HtmlElement>() {
            element.set_onclick(Some(onclick.as_ref().unchecked_ref()));
        }
        onclick.forget();
    }
    let Some(panel) = document().get_element_by_id("alertsPanelBody") else {
        return;
    };
    let click_state = state.clone();
    let onclick =
        Closure::<dyn FnMut(web_sys::MouseEvent)>::new(move |event: web_sys::MouseEvent| {
            let Some(target) = event.target() else {
                return;
            };
            let Ok(element) = target.dyn_into::<web_sys::Element>() else {
                return;
            };
            let Ok(Some(control)) = element.closest("[data-alert-action]") else {
                return;
            };
            apply_alert_action(&click_state, &control);
        });
    let _ = panel.add_event_listener_with_callback("click", onclick.as_ref().unchecked_ref());
    onclick.forget();

    let input_state = state.clone();
    let oninput = Closure::<dyn FnMut(web_sys::Event)>::new(move |event: web_sys::Event| {
        let Some(target) = event.target() else {
            return;
        };
        let Ok(element) = target.dyn_into::<web_sys::Element>() else {
            return;
        };
        apply_alert_field_input(&input_state, &element, false);
    });
    let _ = panel.add_event_listener_with_callback("input", oninput.as_ref().unchecked_ref());
    oninput.forget();

    let change_state = state.clone();
    let onchange = Closure::<dyn FnMut(web_sys::Event)>::new(move |event: web_sys::Event| {
        let Some(target) = event.target() else {
            return;
        };
        let Ok(element) = target.dyn_into::<web_sys::Element>() else {
            return;
        };
        apply_alert_field_input(&change_state, &element, true);
    });
    let _ = panel.add_event_listener_with_callback("change", onchange.as_ref().unchecked_ref());
    onchange.forget();
}

fn wire_filters(state: &Rc<RefCell<FrontendState>>) {
    let Some(panel) = document().get_element_by_id("filterPanel") else {
        return;
    };
    let click_state = state.clone();
    let onclick =
        Closure::<dyn FnMut(web_sys::MouseEvent)>::new(move |event: web_sys::MouseEvent| {
            let Some(target) = event.target() else {
                return;
            };
            let Ok(element) = target.dyn_into::<web_sys::Element>() else {
                return;
            };
            let Ok(Some(control)) = element.closest("[data-filter-action]") else {
                return;
            };
            apply_filter_control(&click_state, &control);
        });
    let _ = panel.add_event_listener_with_callback("click", onclick.as_ref().unchecked_ref());
    onclick.forget();

    let input_state = state.clone();
    let oninput = Closure::<dyn FnMut(web_sys::Event)>::new(move |event: web_sys::Event| {
        let Some(target) = event.target() else {
            return;
        };
        let Ok(element) = target.dyn_into::<web_sys::Element>() else {
            return;
        };
        if element.get_attribute("data-filter-action").is_some() {
            apply_filter_control(&input_state, &element);
        }
    });
    let _ = panel.add_event_listener_with_callback("input", oninput.as_ref().unchecked_ref());
    oninput.forget();
}

fn schedule_debounced_globe_state_sync(state: &Rc<RefCell<FrontendState>>) {
    let Some(session_id) = GLOBE_SESSION_ID.with(|slot| slot.borrow().clone()) else {
        return;
    };
    let window = web_sys::window().expect("window");
    let previous = STATE_SYNC_TIMER.with(|timer| timer.replace(0));
    if previous != 0 {
        window.clear_timeout_with_handle(previous);
    }
    let tick_state = state.clone();
    let closure = Closure::<dyn FnMut()>::once(move || {
        STATE_SYNC_TIMER.with(|timer| timer.set(0));
        spawn_local(async move { push_globe_state(tick_state, session_id).await });
    });
    if let Ok(timer_id) = window.set_timeout_with_callback_and_timeout_and_arguments_0(
        closure.as_ref().unchecked_ref(),
        500,
    ) {
        STATE_SYNC_TIMER.with(|timer| timer.set(timer_id));
    }
    closure.forget();
}

fn sync(state: &Rc<RefCell<FrontendState>>) {
    let borrowed = state.borrow();
    if let Some(layer) = borrowed.store.layers.get("borders") {
        set_borders_enabled(layer.enabled);
    }
    render_entities(&borrowed);
    render_ui(&borrowed);
    drop(borrowed);
    sync_host_store_bridge();
    schedule_debounced_globe_state_sync(state);
}

fn apply_user_key_headers(headers: &web_sys::Headers) {
    let Some(storage) = web_sys::window().and_then(|window| window.local_storage().ok().flatten())
    else {
        return;
    };
    for (storage_key, header_name) in [
        ("wwv_key_google_maps", "X-User-Google-Key"),
        ("wwv_key_nasa_firms", "X-User-Firms-Key"),
    ] {
        if let Some(value) = storage
            .get_item(storage_key)
            .ok()
            .flatten()
            .filter(|value| value.len() >= 20)
        {
            headers.set(header_name, &value).ok();
        }
    }
}

async fn fetch_json(url: &str) -> Result<Value, String> {
    let window = web_sys::window().ok_or("missing window")?;
    let headers = web_sys::Headers::new().map_err(|_| "headers unavailable")?;
    apply_user_key_headers(&headers);
    let init = web_sys::RequestInit::new();
    init.set_method("GET");
    init.set_headers(&headers);
    let response_value =
        wasm_bindgen_futures::JsFuture::from(window.fetch_with_str_and_init(url, &init))
            .await
            .map_err(|_| "fetch failed".to_string())?;
    let response: web_sys::Response = response_value.dyn_into().map_err(|_| "invalid response")?;
    let json_promise = response.json().map_err(|_| "json unavailable")?;
    let value = wasm_bindgen_futures::JsFuture::from(json_promise)
        .await
        .map_err(|_| "json parse failed")?;
    serde_wasm_bindgen::from_value(value).map_err(|err| err.to_string())
}

async fn post_json(url: &str, body: Value) -> Result<Value, String> {
    let headers = web_sys::Headers::new().map_err(|_| "headers unavailable")?;
    headers
        .set("Content-Type", "application/json")
        .map_err(|_| "header rejected")?;
    apply_user_key_headers(&headers);
    let init = web_sys::RequestInit::new();
    init.set_method("POST");
    init.set_headers(&headers);
    init.set_body(&JsValue::from_str(&body.to_string()));
    let window = web_sys::window().ok_or("missing window")?;
    let response_value =
        wasm_bindgen_futures::JsFuture::from(window.fetch_with_str_and_init(url, &init))
            .await
            .map_err(|_| "fetch failed".to_string())?;
    let response: web_sys::Response = response_value.dyn_into().map_err(|_| "invalid response")?;
    let json_promise = response.json().map_err(|_| "json unavailable")?;
    let value = wasm_bindgen_futures::JsFuture::from(json_promise)
        .await
        .map_err(|_| "json parse failed")?;
    let value: Value = serde_wasm_bindgen::from_value(value).map_err(|err| err.to_string())?;
    if !response.ok() {
        let message = value
            .get("message")
            .or_else(|| value.get("error"))
            .and_then(Value::as_str)
            .unwrap_or("request failed");
        return Err(message.into());
    }
    Ok(value)
}

async fn patch_json(url: &str, body: Value) -> Result<Value, String> {
    let headers = web_sys::Headers::new().map_err(|_| "headers unavailable")?;
    headers
        .set("Content-Type", "application/json")
        .map_err(|_| "header rejected")?;
    apply_user_key_headers(&headers);
    let init = web_sys::RequestInit::new();
    init.set_method("PATCH");
    init.set_headers(&headers);
    init.set_body(&JsValue::from_str(&body.to_string()));
    let response_value = wasm_bindgen_futures::JsFuture::from(
        web_sys::window()
            .ok_or("missing window")?
            .fetch_with_str_and_init(url, &init),
    )
    .await
    .map_err(|_| "fetch failed".to_string())?;
    let response: web_sys::Response = response_value.dyn_into().map_err(|_| "invalid response")?;
    let json_promise = response.json().map_err(|_| "json unavailable")?;
    let value = wasm_bindgen_futures::JsFuture::from(json_promise)
        .await
        .map_err(|_| "json parse failed")?;
    let value: Value = serde_wasm_bindgen::from_value(value).map_err(|err| err.to_string())?;
    if !response.ok() {
        return Err(value
            .get("message")
            .or_else(|| value.get("error"))
            .and_then(Value::as_str)
            .unwrap_or("request failed")
            .into());
    }
    Ok(value)
}

async fn delete_json(url: &str) -> Result<Value, String> {
    let headers = web_sys::Headers::new().map_err(|_| "headers unavailable")?;
    apply_user_key_headers(&headers);
    let init = web_sys::RequestInit::new();
    init.set_method("DELETE");
    init.set_headers(&headers);
    let response_value = wasm_bindgen_futures::JsFuture::from(
        web_sys::window()
            .ok_or("missing window")?
            .fetch_with_str_and_init(url, &init),
    )
    .await
    .map_err(|_| "fetch failed".to_string())?;
    let response: web_sys::Response = response_value.dyn_into().map_err(|_| "invalid response")?;
    let json_promise = response.json().map_err(|_| "json unavailable")?;
    let value = wasm_bindgen_futures::JsFuture::from(json_promise)
        .await
        .map_err(|_| "json parse failed")?;
    let value: Value = serde_wasm_bindgen::from_value(value).map_err(|err| err.to_string())?;
    if !response.ok() {
        return Err(value
            .get("message")
            .or_else(|| value.get("error"))
            .and_then(Value::as_str)
            .unwrap_or("request failed")
            .into());
    }
    Ok(value)
}

fn set_hidden(id: &str, hidden: bool) {
    if let Some(element) = document().get_element_by_id(id) {
        if hidden {
            let _ = element.class_list().add_1("hidden");
        } else {
            let _ = element.class_list().remove_1("hidden");
        }
    }
}

fn js_string_value(value: &Value) -> String {
    match value {
        Value::String(raw) => raw.clone(),
        Value::Bool(raw) => raw.to_string(),
        Value::Number(raw) => raw.to_string(),
        Value::Null => "null".into(),
        Value::Array(_) | Value::Object(_) => serde_json::to_string(value).unwrap_or_default(),
    }
}

fn intel_row(label: &str, value_html: &str) -> String {
    format!(
        r#"<div class="intel-prop"><span class="intel-prop__key">{}</span><span class="intel-prop__value">{}</span></div>"#,
        escape_html(label),
        value_html
    )
}

fn clean_stream_url(url: &str) -> String {
    url.trim_start_matches("video:")
        .trim_start_matches("image:")
        .trim_start_matches("url:")
        .trim()
        .to_owned()
}

fn is_hls_url(url: &str) -> bool {
    let lower = clean_stream_url(url).to_lowercase();
    lower.ends_with(".m3u8") || lower.contains(".m3u8?")
}

fn host_or_ends(host: &str, domain: &str) -> bool {
    host == domain || host.ends_with(&format!(".{domain}"))
}

fn is_known_video_platform(url: &str) -> bool {
    let cleaned = clean_stream_url(url);
    let Ok(parsed) = url::Url::parse(&cleaned) else {
        let lower = cleaned.to_lowercase();
        return lower.contains("/player/") || lower.contains(".html");
    };
    let host = parsed.host_str().unwrap_or_default().to_lowercase();
    let path_query = format!(
        "{}{}",
        parsed.path().to_lowercase(),
        parsed.query().unwrap_or_default().to_lowercase()
    );
    [
        "youtube.com",
        "youtu.be",
        "youtube-nocookie.com",
        "twitch.tv",
        "vimeo.com",
        "webcamera.pl",
        "ivideon.com",
        "rtsp.me",
        "bnu.tv",
    ]
    .iter()
    .any(|domain| host_or_ends(&host, domain))
        || host.contains("player.")
        || path_query.contains("/player/")
        || path_query.contains(".html")
}

fn youtube_embed_url(url: &str) -> String {
    let cleaned = clean_stream_url(url);
    let Ok(mut parsed) = url::Url::parse(&cleaned) else {
        return cleaned;
    };
    let host = parsed.host_str().unwrap_or_default().to_lowercase();
    let allowed = [
        "youtube.com",
        "www.youtube.com",
        "m.youtube.com",
        "youtube-nocookie.com",
        "www.youtube-nocookie.com",
        "youtu.be",
    ];
    if !allowed.contains(&host.as_str()) {
        return cleaned;
    }
    if host == "youtu.be" {
        let id = parsed.path().trim_start_matches('/');
        let mut embedded =
            url::Url::parse(&format!("https://youtube.com/embed/{id}")).unwrap_or(parsed);
        embedded
            .query_pairs_mut()
            .append_pair("autoplay", "1")
            .append_pair("enablejsapi", "1");
        return embedded.to_string();
    }
    if parsed.path() == "/watch" {
        let video_id = parsed
            .query_pairs()
            .find(|(key, _)| key == "v")
            .map(|(_, value)| value.into_owned())
            .unwrap_or_default();
        if !video_id.is_empty() {
            parsed.set_path(&format!("/embed/{video_id}"));
            parsed.set_query(None);
        }
    }
    let mut pairs = parsed.query_pairs_mut();
    pairs.append_pair("enablejsapi", "1");
    if !cleaned.contains("autoplay=") {
        pairs.append_pair("autoplay", "1");
    }
    drop(pairs);
    parsed.to_string()
}

fn major_video_platform(url: &str) -> bool {
    let Ok(parsed) = url::Url::parse(url) else {
        return false;
    };
    let host = parsed.host_str().unwrap_or_default().to_lowercase();
    [
        "youtube.com",
        "youtu.be",
        "youtube-nocookie.com",
        "twitch.tv",
        "vimeo.com",
    ]
    .iter()
    .any(|domain| host_or_ends(&host, domain))
}

fn proxied_stream_url(url: &str) -> String {
    format!(
        "/api/camera/proxy/stream?url={}",
        urlencoding::encode(&clean_stream_url(url))
    )
}

fn proxied_iframe_url(url: &str) -> String {
    format!(
        "/api/camera/proxy/iframe?url={}",
        urlencoding::encode(&clean_stream_url(url))
    )
}

fn render_floating_streams(state: &FrontendState) {
    let Some(root) = document().get_element_by_id("floatingStreamRoot") else {
        return;
    };
    let html = state.store.floating_streams.iter().map(|stream| {
        let cleaned_url = clean_stream_url(&stream.stream_url);
        let content = if stream.stream_type.as_deref() == Some("image") && !is_hls_url(&cleaned_url) {
            format!(r#"<div class="pannable-view" data-pannable="true"><div class="pannable-view__content"><img src="{}" alt="{}" draggable="false" data-image-stream="true" /></div><div class="pannable-view__zoom hidden">1.0×</div><button class="pannable-view__reset hidden" type="button" title="Reset zoom">↺</button></div>"#, escape_html(&proxied_stream_url(&cleaned_url)), escape_html(&stream.label))
        } else {
            let media = if stream.is_iframe || is_known_video_platform(&cleaned_url) {
                let embed = youtube_embed_url(&cleaned_url);
                let (src, sandbox) = if major_video_platform(&embed) {
                    (embed, "")
                } else {
                    (proxied_iframe_url(&embed), r#" sandbox="allow-scripts allow-presentation""#)
                };
                format!(r#"<iframe src="{}" title="{}"{} allow="autoplay; encrypted-media; picture-in-picture; web-share" referrerpolicy="strict-origin-when-cross-origin" allowfullscreen></iframe>"#, escape_html(&src), escape_html(&stream.label), sandbox)
            } else if is_hls_url(&cleaned_url) {
                format!(r#"<video src="{}" data-hls-src="{}" title="{}" controls autoplay muted playsinline></video>"#, escape_html(&proxied_stream_url(&cleaned_url)), escape_html(&proxied_stream_url(&cleaned_url)), escape_html(&stream.label))
            } else {
                format!(r#"<div class="pannable-view" data-pannable="true"><div class="pannable-view__content"><img src="{}" alt="{}" draggable="false" data-image-stream="true" /></div><div class="pannable-view__zoom hidden">1.0×</div><button class="pannable-view__reset hidden" type="button" title="Reset zoom">↺</button></div>"#, escape_html(&proxied_stream_url(&cleaned_url)), escape_html(&stream.label))
            };
            if !state.floating_stream_playing.contains(&stream.id) {
                format!(r#"<button class="camera-stream__preview" data-play-stream="{}" type="button" title="Play stream"><span class="camera-stream__play">▶</span></button>"#, escape_html(&stream.id))
            } else {
                format!(
                    r#"<div class="camera-stream__playing">{media}<div class="camera-stream__loading" data-loading-stream="{}"><span class="camera-stream__spinner"></span><span>Connecting</span></div><div class="camera-stream__error hidden" data-error-stream="{}"><span>⚠</span><p>Stream integration failed: The provider may have blocked embedding this video or the source is unavailable.</p><button data-stop-stream="{}" type="button">Reset Stream</button></div><div class="camera-stream__controls"><a href="{}" target="_blank" rel="noopener noreferrer" title="Open in new tab">↗</a><button data-stop-stream="{}" type="button" title="Stop Stream">■</button></div></div>"#,
                    escape_html(&stream.id), escape_html(&stream.id), escape_html(&stream.id), escape_html(&cleaned_url), escape_html(&stream.id), media=media
                )
            }
        };
        format!(
            r#"<div class="floating-window" data-stream-window="{id}" style="left:{x}px;top:{y}px;width:{w}px;height:{h}px"><div class="floating-window__header" data-stream-header="{id}"><span class="floating-window__title">{label}</span><button class="floating-window__close" data-close-stream="{id}" type="button">×</button></div><div class="floating-window__body">{content}</div><div class="floating-window__resize" data-resize-stream="{id}"></div></div>"#,
            id=escape_html(&stream.id), x=stream.position.x, y=stream.position.y, w=stream.size.width, h=stream.size.height, label=escape_html(&stream.label), content=content
        )
    }).collect::<String>();
    root.set_inner_html(&html);
}

fn open_image_stream(
    state: &Rc<RefCell<FrontendState>>,
    entity_id: String,
    label: String,
    url: String,
) {
    let stream_id = format!("image_{entity_id}_{}", label.replace(' ', "_"));
    let entity_label = state
        .borrow()
        .store
        .selected_entity
        .as_ref()
        .and_then(|entity| entity.label.clone())
        .unwrap_or_else(|| entity_id.clone());
    state
        .borrow_mut()
        .store
        .add_floating_stream(state::FloatingStream {
            id: stream_id,
            stream_url: url,
            is_iframe: false,
            label: format!("{entity_label} - {label}"),
            position: state::ScreenPosition { x: 100.0, y: 100.0 },
            size: state::StreamSize {
                width: 400.0,
                height: 260.0,
            },
            is_minimized: None,
            stream_type: Some("image".into()),
        });
    render_floating_streams(&state.borrow());
}

fn update_floating_drag(state: &Rc<RefCell<FrontendState>>, client_x: f64, client_y: f64) {
    let drag = state.borrow().floating_drag.clone();
    let Some((id, resizing, ox, oy)) = drag else {
        return;
    };
    {
        let mut borrowed = state.borrow_mut();
        if resizing {
            if let Some(stream) = borrowed
                .store
                .floating_streams
                .iter()
                .find(|stream| stream.id == id)
            {
                let width = (stream.size.width + client_x - ox).max(300.0);
                let height = (stream.size.height + client_y - oy).max(200.0);
                borrowed.store.update_floating_stream(
                    &id,
                    None,
                    Some(state::StreamSize { width, height }),
                );
                borrowed.floating_drag = Some((id.clone(), true, client_x, client_y));
            }
        } else {
            borrowed.store.update_floating_stream(
                &id,
                Some(state::ScreenPosition {
                    x: client_x - ox,
                    y: client_y - oy,
                }),
                None,
            );
        }
    }
    if let Some(window_element) = document()
        .query_selector(&format!("[data-stream-window='{id}']"))
        .ok()
        .flatten()
        .and_then(|element| element.dyn_into::<web_sys::HtmlElement>().ok())
    {
        let borrowed = state.borrow();
        if let Some(stream) = borrowed
            .store
            .floating_streams
            .iter()
            .find(|stream| stream.id == id)
        {
            window_element
                .style()
                .set_property("left", &format!("{}px", stream.position.x))
                .ok();
            window_element
                .style()
                .set_property("top", &format!("{}px", stream.position.y))
                .ok();
            window_element
                .style()
                .set_property("width", &format!("{}px", stream.size.width))
                .ok();
            window_element
                .style()
                .set_property("height", &format!("{}px", stream.size.height))
                .ok();
        }
    }
}

fn wire_floating_streams(state: &Rc<RefCell<FrontendState>>) {
    if let Some(root) = document().get_element_by_id("floatingStreamRoot") {
        let mouse_state = state.clone();
        let onmousedown =
            Closure::<dyn FnMut(web_sys::MouseEvent)>::new(move |event: web_sys::MouseEvent| {
                let Some(target) = event.target() else { return };
                let Ok(element) = target.dyn_into::<web_sys::Element>() else {
                    return;
                };
                if element
                    .closest("[data-close-stream]")
                    .ok()
                    .flatten()
                    .is_some()
                {
                    return;
                }
                if let Ok(Some(resize)) = element.closest("[data-resize-stream]") {
                    if let Some(id) = resize.get_attribute("data-resize-stream") {
                        event.prevent_default();
                        event.stop_propagation();
                        mouse_state.borrow_mut().floating_drag = Some((
                            id.clone(),
                            true,
                            event.client_x() as f64,
                            event.client_y() as f64,
                        ));
                    }
                    return;
                }
                if let Ok(Some(header)) = element.closest("[data-stream-header]") {
                    if let Some(id) = header.get_attribute("data-stream-header") {
                        event.prevent_default();
                        let position = mouse_state
                            .borrow()
                            .store
                            .floating_streams
                            .iter()
                            .find(|stream| stream.id == id)
                            .map(|stream| stream.position);
                        if let Some(position) = position {
                            mouse_state.borrow_mut().floating_drag = Some((
                                id,
                                false,
                                event.client_x() as f64 - position.x,
                                event.client_y() as f64 - position.y,
                            ));
                        }
                    }
                }
            });
        if let Some(element) = root.dyn_ref::<web_sys::HtmlElement>() {
            element.set_onmousedown(Some(onmousedown.as_ref().unchecked_ref()));
        }
        onmousedown.forget();
        let touch_state = state.clone();
        let ontouchstart =
            Closure::<dyn FnMut(web_sys::TouchEvent)>::new(move |event: web_sys::TouchEvent| {
                let Some(target) = event.target() else { return };
                let Ok(element) = target.dyn_into::<web_sys::Element>() else {
                    return;
                };
                if element
                    .closest("[data-close-stream]")
                    .ok()
                    .flatten()
                    .is_some()
                {
                    return;
                }
                let Some(touch) = event.touches().get(0) else {
                    return;
                };
                if let Ok(Some(resize)) = element.closest("[data-resize-stream]") {
                    if let Some(id) = resize.get_attribute("data-resize-stream") {
                        event.prevent_default();
                        event.stop_propagation();
                        touch_state.borrow_mut().floating_drag =
                            Some((id, true, touch.client_x() as f64, touch.client_y() as f64));
                    }
                    return;
                }
                if let Ok(Some(header)) = element.closest("[data-stream-header]") {
                    if let Some(id) = header.get_attribute("data-stream-header") {
                        event.prevent_default();
                        let position = touch_state
                            .borrow()
                            .store
                            .floating_streams
                            .iter()
                            .find(|stream| stream.id == id)
                            .map(|stream| stream.position);
                        if let Some(position) = position {
                            touch_state.borrow_mut().floating_drag = Some((
                                id,
                                false,
                                touch.client_x() as f64 - position.x,
                                touch.client_y() as f64 - position.y,
                            ));
                        }
                    }
                }
            });
        if let Some(element) = root.dyn_ref::<web_sys::HtmlElement>() {
            element.set_ontouchstart(Some(ontouchstart.as_ref().unchecked_ref()));
        }
        ontouchstart.forget();
        let click_state = state.clone();
        let onclick =
            Closure::<dyn FnMut(web_sys::MouseEvent)>::new(move |event: web_sys::MouseEvent| {
                let Some(target) = event.target() else { return };
                let Ok(element) = target.dyn_into::<web_sys::Element>() else {
                    return;
                };
                if let Ok(Some(button)) = element.closest("[data-play-stream]") {
                    if let Some(id) = button.get_attribute("data-play-stream") {
                        click_state.borrow_mut().floating_stream_playing.insert(id);
                        render_floating_streams(&click_state.borrow());
                    }
                    return;
                }
                if let Ok(Some(button)) = element.closest("[data-stop-stream]") {
                    if let Some(id) = button.get_attribute("data-stop-stream") {
                        click_state.borrow_mut().floating_stream_playing.remove(&id);
                        render_floating_streams(&click_state.borrow());
                    }
                    return;
                }
                let Ok(Some(button)) = element.closest("[data-close-stream]") else {
                    return;
                };
                let Some(id) = button.get_attribute("data-close-stream") else {
                    return;
                };
                click_state.borrow_mut().store.remove_floating_stream(&id);
                click_state.borrow_mut().floating_stream_playing.remove(&id);
                render_floating_streams(&click_state.borrow());
            });
        if let Some(element) = root.dyn_ref::<web_sys::HtmlElement>() {
            element.set_onclick(Some(onclick.as_ref().unchecked_ref()));
        }
        onclick.forget();
    }
    if let Some(window) = web_sys::window() {
        let move_state = state.clone();
        let onmousemove =
            Closure::<dyn FnMut(web_sys::MouseEvent)>::new(move |event: web_sys::MouseEvent| {
                let drag = move_state.borrow().floating_drag.clone();
                let Some((id, resizing, ox, oy)) = drag else {
                    return;
                };
                {
                    let mut borrowed = move_state.borrow_mut();
                    if resizing {
                        if let Some(stream) = borrowed
                            .store
                            .floating_streams
                            .iter()
                            .find(|stream| stream.id == id)
                        {
                            let width =
                                (stream.size.width + event.client_x() as f64 - ox).max(300.0);
                            let height =
                                (stream.size.height + event.client_y() as f64 - oy).max(200.0);
                            borrowed.store.update_floating_stream(
                                &id,
                                None,
                                Some(state::StreamSize { width, height }),
                            );
                            borrowed.floating_drag = Some((
                                id.clone(),
                                true,
                                event.client_x() as f64,
                                event.client_y() as f64,
                            ));
                        }
                    } else {
                        borrowed.store.update_floating_stream(
                            &id,
                            Some(state::ScreenPosition {
                                x: event.client_x() as f64 - ox,
                                y: event.client_y() as f64 - oy,
                            }),
                            None,
                        );
                    }
                }
                if let Some(window_element) = document()
                    .query_selector(&format!("[data-stream-window='{id}']"))
                    .ok()
                    .flatten()
                    .and_then(|element| element.dyn_into::<web_sys::HtmlElement>().ok())
                {
                    let borrowed = move_state.borrow();
                    if let Some(stream) = borrowed
                        .store
                        .floating_streams
                        .iter()
                        .find(|stream| stream.id == id)
                    {
                        window_element
                            .style()
                            .set_property("left", &format!("{}px", stream.position.x))
                            .ok();
                        window_element
                            .style()
                            .set_property("top", &format!("{}px", stream.position.y))
                            .ok();
                        window_element
                            .style()
                            .set_property("width", &format!("{}px", stream.size.width))
                            .ok();
                        window_element
                            .style()
                            .set_property("height", &format!("{}px", stream.size.height))
                            .ok();
                    }
                }
            });
        window.set_onmousemove(Some(onmousemove.as_ref().unchecked_ref()));
        onmousemove.forget();
        let up_state = state.clone();
        let onmouseup = Closure::<dyn FnMut()>::new(move || {
            up_state.borrow_mut().floating_drag = None;
        });
        window.set_onmouseup(Some(onmouseup.as_ref().unchecked_ref()));
        onmouseup.forget();
        let touch_move_state = state.clone();
        let ontouchmove =
            Closure::<dyn FnMut(web_sys::TouchEvent)>::new(move |event: web_sys::TouchEvent| {
                if touch_move_state.borrow().floating_drag.is_none() {
                    return;
                }
                event.prevent_default();
                if let Some(touch) = event.touches().get(0) {
                    update_floating_drag(
                        &touch_move_state,
                        touch.client_x() as f64,
                        touch.client_y() as f64,
                    );
                }
            });
        window.set_ontouchmove(Some(ontouchmove.as_ref().unchecked_ref()));
        ontouchmove.forget();
        let touch_up_state = state.clone();
        let ontouchend =
            Closure::<dyn FnMut()>::new(move || touch_up_state.borrow_mut().floating_drag = None);
        window.set_ontouchend(Some(ontouchend.as_ref().unchecked_ref()));
        ontouchend.forget();
    }
    if let Some(panel) = document().get_element_by_id("configPanel") {
        let click_state = state.clone();
        let onclick =
            Closure::<dyn FnMut(web_sys::MouseEvent)>::new(move |event: web_sys::MouseEvent| {
                let Some(target) = event.target() else { return };
                let Ok(element) = target.dyn_into::<web_sys::Element>() else {
                    return;
                };
                let Ok(Some(button)) = element.closest("[data-popout-image]") else {
                    return;
                };
                let Some(url) = button.get_attribute("data-popout-image") else {
                    return;
                };
                let label = button
                    .get_attribute("data-popout-label")
                    .unwrap_or_else(|| "image".into());
                let entity_id = click_state
                    .borrow()
                    .store
                    .selected_entity
                    .as_ref()
                    .map(|entity| entity.id.clone())
                    .unwrap_or_else(|| "entity".into());
                open_image_stream(&click_state, entity_id, label, url);
            });
        if let Some(element) = panel.dyn_ref::<web_sys::HtmlElement>() {
            element.set_onclick(Some(onclick.as_ref().unchecked_ref()));
        }
        onclick.forget();
    }
}

fn dynamic_property_rows(entity: &GeoEntity) -> String {
    let mut rows = String::new();
    for (key, value) in &entity.properties {
        if matches!(key.as_str(), "id" | "pluginId" | "history") || value.is_null() {
            continue;
        }
        let label = key.replace('_', " ");
        let string_value = js_string_value(value);
        if let Some(raw) = value.as_str() {
            if let Some(iso) = raw.strip_prefix("datetime:") {
                rows.push_str(&intel_row(&label, &escape_html(iso)));
                continue;
            }
            if let Some(url) = raw.strip_prefix("url:") {
                rows.push_str(&format!(
                    r#"<div class="intel-prop intel-prop--column"><span class="intel-prop__key">{}</span><div class="intel-url"><span>{}</span><a href="{}" target="_blank" rel="noopener noreferrer">Open</a></div></div>"#,
                    escape_html(&label), escape_html(url), escape_html(url)
                ));
                continue;
            }
            if let Some(image) = raw.strip_prefix("image:") {
                rows.push_str(&format!(
                    r#"<div class="intel-prop intel-prop--column"><span class="intel-prop__key">{}</span><div class="intel-image"><img src="{}" alt="{}" loading="lazy" /><button data-popout-image="{}" data-popout-label="{}" type="button">Popout</button></div></div>"#,
                    escape_html(&label), escape_html(image), escape_html(&label), escape_html(image), escape_html(&label)
                ));
                continue;
            }
            if let Some(video) = raw.strip_prefix("video:") {
                rows.push_str(&intel_row(
                    &label,
                    &format!(
                        r#"<a href="{}" target="_blank" rel="noopener noreferrer">▶ Watch</a>"#,
                        escape_html(video)
                    ),
                ));
                continue;
            }
        }
        let is_image = value.as_str().is_some_and(|raw| {
            key.to_lowercase().contains("image") && raw.to_lowercase().starts_with("http")
        });
        let is_url = !is_image
            && value
                .as_str()
                .is_some_and(|raw| raw.to_lowercase().starts_with("http"));
        if is_image {
            let image = value.as_str().unwrap_or_default();
            rows.push_str(&format!(
                r#"<div class="intel-prop intel-prop--column"><span class="intel-prop__key">{}</span><div class="intel-image"><img src="{}" alt="{}" loading="lazy" /><button data-popout-image="{}" data-popout-label="{}" type="button">Popout</button></div></div>"#,
                escape_html(&label), escape_html(image), escape_html(&label), escape_html(image), escape_html(&label)
            ));
        } else if is_url {
            let url = value.as_str().unwrap_or_default();
            rows.push_str(&format!(
                r#"<div class="intel-prop intel-prop--column"><span class="intel-prop__key">{}</span><div class="intel-url"><span>{}</span><a href="{}" target="_blank" rel="noopener noreferrer">Open</a></div></div>"#,
                escape_html(&label), escape_html(url), escape_html(url)
            ));
        } else if value.as_str().is_some_and(|raw| raw.len() > 20) || key == "summary" {
            rows.push_str(&format!(
                r#"<div class="intel-prop intel-prop--column"><span class="intel-prop__key">{}</span><div class="intel-longtext">{}</div></div>"#,
                escape_html(&label), escape_html(&string_value)
            ));
        } else {
            let display = if value.as_bool() == Some(true) {
                "Yes".into()
            } else if value.as_bool() == Some(false) {
                "No".into()
            } else {
                string_value
            };
            rows.push_str(&intel_row(&label, &escape_html(&display)));
        }
    }
    rows
}

fn render_hover_card(state: &FrontendState) {
    let Some(card) = document().get_element_by_id("entityHoverCard") else {
        return;
    };
    let (Some(entity), Some(position)) = (
        state.store.hovered_entity.as_ref(),
        state.store.hovered_screen_position.as_ref(),
    ) else {
        card.class_list().add_1("hidden").ok();
        return;
    };
    if state
        .store
        .selected_entity
        .as_ref()
        .is_some_and(|selected| selected.id == entity.id)
    {
        card.class_list().add_1("hidden").ok();
        return;
    }
    let width = 260.0;
    let height = 180.0;
    let mut x = position.x + 16.0;
    let mut y = position.y + 16.0;
    if let Some(window) = web_sys::window() {
        let vw = window
            .inner_width()
            .ok()
            .and_then(|v| v.as_f64())
            .unwrap_or(1024.0);
        let vh = window
            .inner_height()
            .ok()
            .and_then(|v| v.as_f64())
            .unwrap_or(768.0);
        if x + width > vw - 12.0 {
            x = position.x - width - 16.0;
        }
        if y + height > vh - 12.0 {
            y = position.y - height - 16.0;
        }
        x = x.max(12.0);
        y = y.max(12.0);
    }
    if let Ok(element) = card.clone().dyn_into::<web_sys::HtmlElement>() {
        element.style().set_property("left", &format!("{x}px")).ok();
        element.style().set_property("top", &format!("{y}px")).ok();
    }
    let plugin_name = state
        .layer_names
        .get(&entity.plugin_id)
        .map(String::as_str)
        .unwrap_or(&entity.plugin_id);
    let mut rows = format!(
        r#"<div class="entity-info-card__prop"><span class="entity-info-card__prop-key">Position</span><span class="entity-info-card__prop-value">{:.3}°, {:.3}°</span></div>"#,
        entity.latitude, entity.longitude
    );
    let (local_timestamp, _) = timestamp_display(entity.timestamp);
    rows.push_str(&format!(
        r#"<div class="entity-info-card__prop"><span class="entity-info-card__prop-key">Timestamp</span><span class="entity-info-card__prop-value">{}</span></div>"#,
        escape_html(&local_timestamp)
    ));
    for (label, value) in [
        (
            "Type",
            entity
                .properties
                .get("type")
                .and_then(Value::as_str)
                .map(str::to_owned),
        ),
        ("Altitude", entity.altitude.map(|v| format!("{v:.0} m"))),
        ("Speed", entity.speed.map(|v| format!("{v:.0} m/s"))),
        ("Heading", entity.heading.map(|v| format!("{v:.0}°"))),
        (
            "Casualties",
            entity.properties.get("casualties").map(|v| v.to_string()),
        ),
    ] {
        if let Some(value) = value.filter(|v| !v.is_empty() && v != "null") {
            let display = if value.len() > 30 {
                format!("{}...", &value[..30])
            } else {
                value
            };
            rows.push_str(&format!(
                r#"<div class="entity-info-card__prop"><span class="entity-info-card__prop-key">{}</span><span class="entity-info-card__prop-value">{}</span></div>"#,
                label, escape_html(&display)
            ));
        }
    }
    if entity.plugin_id == "international-sanctions" {
        if let Some(country_code) = entity
            .properties
            .get("countryCode")
            .and_then(Value::as_str)
            .filter(|value| !value.is_empty())
        {
            rows.push_str(&format!(
                r#"<div class="entity-info-card__prop"><span class="entity-info-card__prop-key">Country</span><span class="entity-info-card__prop-value">{}</span></div>"#,
                escape_html(country_code)
            ));
        }
        if let Some(level) = entity
            .properties
            .get("level")
            .and_then(Value::as_str)
            .filter(|value| !value.is_empty())
        {
            let color = match level {
                "low" => "#facc15",
                "medium" => "#f97316",
                "high" => "#ef4444",
                _ => "inherit",
            };
            rows.push_str(&format!(
                r#"<div class="entity-info-card__prop"><span class="entity-info-card__prop-key">Severity</span><span class="entity-info-card__prop-value" style="color:{}">{}</span></div>"#,
                color,
                escape_html(&level.to_uppercase())
            ));
        }
        if let Some(count) = entity.properties.get("count") {
            rows.push_str(&format!(
                r#"<div class="entity-info-card__prop"><span class="entity-info-card__prop-key">OFAC Sanctions</span><span class="entity-info-card__prop-value">{}</span></div>"#,
                escape_html(&count.to_string())
            ));
        }
    }
    if entity.plugin_id == "conflict-zones" {
        if let Some(score) = entity
            .properties
            .get("escalationScore")
            .and_then(Value::as_f64)
        {
            let label = match score as i32 {
                5 => "Critical",
                4 => "High",
                3 => "Elevated",
                2 => "Watchlist",
                _ => "",
            };
            let color = if score >= 5.0 {
                "#991b1b"
            } else if score >= 4.0 {
                "#ef4444"
            } else if score >= 3.0 {
                "#f97316"
            } else {
                "#fbbf24"
            };
            let display = if label.is_empty() {
                format!("{} / 5", score as i32)
            } else {
                format!("{label} / 5")
            };
            rows.push_str(&format!(
                r#"<div class="entity-info-card__prop"><span class="entity-info-card__prop-key">Escalation</span><span class="entity-info-card__prop-value" style="color:{}">{}</span></div>"#,
                color,
                escape_html(&display)
            ));
        }
        for (key, label) in [("status", "Status"), ("escalationTrend", "Trend")] {
            if let Some(value) = entity
                .properties
                .get(key)
                .and_then(Value::as_str)
                .filter(|value| !value.is_empty())
            {
                rows.push_str(&format!(
                    r#"<div class="entity-info-card__prop"><span class="entity-info-card__prop-key">{}</span><span class="entity-info-card__prop-value">{}</span></div>"#,
                    label,
                    escape_html(value)
                ));
            }
        }
    }
    card.set_inner_html(&format!(
        r#"<div class="entity-info-card__header"><span class="entity-info-card__icon">◆</span><div><div class="entity-info-card__title">{}</div><div class="entity-info-card__badge">{}</div></div></div><div>{}</div><div class="entity-info-card__hint">Click for details</div>"#,
        escape_html(entity.label.as_deref().unwrap_or(&entity.id)),
        escape_html(plugin_name),
        rows
    ));
    card.class_list().remove_1("hidden").ok();
}

fn render_ai_intelligence(value: &Value, execution: Option<&Value>) {
    let Some(body) = document().get_element_by_id("aiIntelBody") else {
        return;
    };
    let generated = json_string_field(value, "generatedAt").unwrap_or_else(|| "pending".into());
    let status = json_string_field(value, "status").unwrap_or_else(|| "pending".into());
    let signals = value
        .get("optionSignals")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let quotes = value
        .get("quotes")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let news_count = value
        .get("news")
        .and_then(Value::as_array)
        .map(Vec::len)
        .unwrap_or(0);
    let event_count = value
        .get("worldEvents")
        .and_then(Value::as_array)
        .map(Vec::len)
        .unwrap_or(0);
    let quote_rows = quotes
        .iter()
        .take(8)
        .map(|quote| {
            let change = quote
                .get("changePercent")
                .and_then(Value::as_f64)
                .unwrap_or(0.0);
            format!(
                r#"<div class="ai-quote ai-quote--{}"><span>{}</span><span>{:+.2}%</span></div>"#,
                if change >= 0.0 { "up" } else { "down" },
                escape_html(quote.get("symbol").and_then(Value::as_str).unwrap_or("?")),
                change
            )
        })
        .collect::<String>();
    let signal_rows = if signals.is_empty() {
        r#"<div class="ai-intel__empty">No corroborated option signals yet. The monitor is collecting market confirmation.</div>"#.to_owned()
    } else {
        signals.iter().take(6).map(|signal| {
            let direction = signal.get("direction").and_then(Value::as_str).unwrap_or("volatility");
            let confidence = signal.get("confidence").and_then(Value::as_f64).unwrap_or(0.0) * 100.0;
            let catalysts = signal.get("catalysts").and_then(Value::as_array).cloned().unwrap_or_default()
                .iter().take(2).filter_map(Value::as_str).map(escape_html).collect::<Vec<_>>().join("<br>");
            format!(
                r#"<div class="ai-signal"><div class="ai-signal__head"><span class="ai-signal__symbol">{} · {}</span><span class="ai-signal__direction ai-signal__direction--{}">{}</span><span class="ai-signal__confidence">{:.0}%</span></div><div class="ai-signal__thesis">{}</div><div class="ai-signal__market">{}</div><div class="ai-signal__catalyst">{}</div></div>"#,
                escape_html(signal.get("underlying").and_then(Value::as_str).unwrap_or("?")),
                escape_html(signal.get("strategy").and_then(Value::as_str).unwrap_or("signal")),
                escape_html(direction), escape_html(direction), confidence,
                escape_html(signal.get("thesis").and_then(Value::as_str).unwrap_or("")),
                escape_html(signal.get("marketConfirmation").and_then(Value::as_str).unwrap_or("")),
                catalysts
            )
        }).collect()
    };
    let execution_html = execution.map(|execution| {
        let config = execution.get("config").cloned().unwrap_or_else(|| json!({}));
        let exec_state = execution.get("state").cloned().unwrap_or_else(|| json!({}));
        let mode = config.get("mode").and_then(Value::as_str).unwrap_or("paper");
        let autonomy = config.get("autonomyEnabled").and_then(Value::as_bool).unwrap_or(false);
        let connection = exec_state.get("connectionStatus").and_then(Value::as_str).unwrap_or("paper");
        let account = exec_state.get("accountNumberMasked").and_then(Value::as_str).unwrap_or("not connected");
        let buying_power = exec_state.get("buyingPower").and_then(Value::as_f64).map(|value| format!("${value:.2}")).unwrap_or_else(|| "unknown".into());
        let daily = exec_state.get("dailyPremiumUsd").and_then(Value::as_f64).unwrap_or(0.0);
        let positions = exec_state.get("openPositions").and_then(Value::as_u64).unwrap_or(0);
        let error = exec_state.get("lastError").and_then(Value::as_str).unwrap_or("");
        let connect_button = if connection == "connected" {
            r#"<button id="disconnectRobinhoodBtn" class="ai-action">Disconnect Robinhood</button>"#
        } else {
            r#"<button id="connectRobinhoodBtn" class="ai-action ai-action--primary">Connect Robinhood agentic account</button>"#
        };
        let autonomy_button = if autonomy {
            r#"<button id="toggleAutonomyBtn" data-enabled="true" class="ai-action">Pause autonomy</button>"#
        } else {
            r#"<button id="toggleAutonomyBtn" data-enabled="false" class="ai-action ai-action--primary">Resume autonomy</button>"#
        };
        format!(
            r#"<div class="ai-execution"><div class="ai-intel__section-title">Autonomous execution</div><div class="ai-execution__status">{} · autonomy {} · {} positions · ${:.2} today</div><div class="ai-execution__status">Robinhood {} · {} · buying power {}</div>{}<div class="ai-execution__actions">{}{}</div>{}</div>"#,
            escape_html(mode), if autonomy { "on" } else { "paused" }, positions, daily,
            escape_html(connection), escape_html(account), escape_html(&buying_power),
            if error.is_empty() { String::new() } else { format!(r#"<div class="ai-execution__error">{}</div>"#, escape_html(error)) },
            connect_button, autonomy_button,
            r#"<div class="ai-execution__hint">Defined-risk long calls/puts only; confidence, liquidity, premium, spread, position, and daily-loss gates apply.</div>"#
        )
    }).unwrap_or_else(|| r#"<div class="ai-execution"><div class="ai-intel__section-title">Autonomous execution</div><div class="ai-execution__status">Sign in to inspect execution controls.</div></div>"#.to_owned());
    body.set_inner_html(&format!(
        r#"{}<div class="ai-intel__meta">{} · updated {} · {} news items · {} world events</div><div class="ai-intel__section-title">Market confirmation</div><div class="ai-quotes">{}</div><div class="ai-intel__section-title">Ranked option signals</div>{}"#,
        execution_html,
        escape_html(&status), escape_html(&generated), news_count, event_count, quote_rows, signal_rows
    ));
    wire_execution_controls();
}

fn wire_execution_controls() {
    if let Some(button) = document().get_element_by_id("connectRobinhoodBtn") {
        let closure = Closure::<dyn FnMut()>::once(move || {
            spawn_local(async move {
                if let Ok(value) = post_json("/api/brokers/robinhood/connect", json!({})).await {
                    if let Some(url) = value.get("authorizationUrl").and_then(Value::as_str) {
                        let _ = web_sys::window().expect("window").location().assign(url);
                    }
                }
            });
        });
        let _ = button.add_event_listener_with_callback("click", closure.as_ref().unchecked_ref());
        closure.forget();
    }
    if let Some(button) = document().get_element_by_id("disconnectRobinhoodBtn") {
        let closure = Closure::<dyn FnMut()>::once(move || {
            spawn_local(async move {
                let _ = post_json("/api/brokers/robinhood/disconnect", json!({})).await;
                refresh_ai_intelligence_panel().await;
            });
        });
        let _ = button.add_event_listener_with_callback("click", closure.as_ref().unchecked_ref());
        closure.forget();
    }
    if let Some(button) = document().get_element_by_id("toggleAutonomyBtn") {
        let enabled = button.get_attribute("data-enabled").as_deref() == Some("true");
        let closure = Closure::<dyn FnMut()>::once(move || {
            spawn_local(async move {
                let _ = post_json("/api/ai/execution/autonomy", json!({"enabled":!enabled})).await;
                refresh_ai_intelligence_panel().await;
            });
        });
        let _ = button.add_event_listener_with_callback("click", closure.as_ref().unchecked_ref());
        closure.forget();
    }
}

async fn refresh_ai_intelligence_panel() {
    match fetch_json("/api/ai/market-intelligence").await {
        Ok(value) => {
            let execution = fetch_json("/api/ai/execution/status").await.ok();
            render_ai_intelligence(&value, execution.as_ref());
        }
        Err(error) => {
            if let Some(body) = document().get_element_by_id("aiIntelBody") {
                body.set_inner_html(&format!(
                    r#"<div class="ai-intel__error">AI intelligence unavailable: {}</div>"#,
                    escape_html(&error)
                ));
            }
        }
    }
}

fn schedule_ai_intelligence_refresh() {
    let closure = Closure::<dyn FnMut()>::once(move || {
        spawn_local(async move {
            refresh_ai_intelligence_panel().await;
            schedule_ai_intelligence_refresh();
        });
    });
    let _ = web_sys::window()
        .expect("window")
        .set_timeout_with_callback_and_timeout_and_arguments_0(
            closure.as_ref().unchecked_ref(),
            60_000,
        );
    closure.forget();
}

fn set_config_tab(tab: &str) {
    for (panel_id, button_id, name) in [
        ("configIntelTab", "configTabIntel", "intel"),
        ("configFiltersTab", "configTabFilters", "filters"),
        ("configOverlayTab", "configTabOverlay", "overlay"),
        ("configAlertsTab", "configTabAlerts", "alerts"),
        ("configAiTab", "configTabAi", "ai"),
    ] {
        let active = tab == name;
        if let Some(element) = document().get_element_by_id(panel_id) {
            element
                .class_list()
                .toggle_with_force("hidden", !active)
                .ok();
        }
        if let Some(element) = document().get_element_by_id(button_id) {
            element
                .class_list()
                .toggle_with_force("panel-tab--active", active)
                .ok();
        }
    }
    APP_STATE.with(|slot| {
        if let Some(state) = slot.borrow().as_ref() {
            state.borrow_mut().active_config_tab = tab.to_owned();
        }
    });
}

fn json_string_field(value: &Value, key: &str) -> Option<String> {
    value
        .get(key)
        .and_then(Value::as_str)
        .filter(|v| !v.is_empty())
        .map(str::to_owned)
}

fn color_input_value(color: &str) -> String {
    if color.starts_with('#') {
        color.into()
    } else {
        "#3b82f6".into()
    }
}

fn update_legend_color(
    state: &Rc<RefCell<FrontendState>>,
    plugin_id: &str,
    original: Option<&str>,
    is_default: bool,
    color: Option<String>,
) {
    let mut patch = serde_json::Map::new();
    if is_default {
        patch.insert(
            "customLayerColor".into(),
            color.map(Value::String).unwrap_or(Value::Null),
        );
    } else {
        let mut overrides = state
            .borrow()
            .store
            .data_config
            .plugin_settings
            .get(plugin_id)
            .and_then(|settings| settings.get("colorOverrides"))
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_default();
        match (original, color) {
            (Some(original), Some(color)) => {
                overrides.insert(original.into(), Value::String(color));
            }
            (Some(original), None) => {
                overrides.remove(original);
            }
            _ => {}
        }
        patch.insert("colorOverrides".into(), Value::Object(overrides));
    }
    state
        .borrow_mut()
        .store
        .update_plugin_settings(plugin_id, patch);
    sync(state);
}

fn highlighted_layer_panel(state: &FrontendState, plugin_id: &str) -> String {
    let mut name = state
        .layer_names
        .get(plugin_id)
        .cloned()
        .unwrap_or_else(|| plugin_id.into());
    let mut description = state
        .catalog_manifests
        .get(plugin_id)
        .and_then(|m| m.description.clone())
        .unwrap_or_default();
    let mut icon = state
        .catalog_manifests
        .get(plugin_id)
        .and_then(|m| m.icon.clone())
        .unwrap_or_else(|| "◆".into());
    let mut default_color = state
        .layer_renderings
        .get(plugin_id)
        .and_then(|r| r.color.clone())
        .unwrap_or_else(|| "#3b82f6".into());
    let dynamic = state.dynamic_plugins.contains_key(plugin_id);
    if dynamic {
        if let Some(info) = js_to_json(plugin_info(plugin_id)) {
            name = json_string_field(&info, "name").unwrap_or(name);
            description = json_string_field(&info, "description").unwrap_or(description);
            icon = json_string_field(&info, "icon").unwrap_or(icon);
            default_color = json_string_field(&info, "color").unwrap_or(default_color);
        }
    }
    let settings = state.store.data_config.plugin_settings.get(plugin_id);
    let overrides = settings
        .and_then(|s| s.get("colorOverrides"))
        .and_then(Value::as_object);
    let custom = settings
        .and_then(|s| s.get("customLayerColor"))
        .and_then(Value::as_str)
        .filter(|v| !v.is_empty());
    let legend = if dynamic {
        js_to_json(plugin_legend(plugin_id))
            .and_then(|v| v.as_array().cloned())
            .unwrap_or_default()
    } else {
        Vec::new()
    };
    let mut rows = String::new();
    if legend.is_empty() {
        let color = custom.unwrap_or(&default_color);
        let input_color = color_input_value(color);
        let reset = if custom.is_some() {
            format!(
                r#"<button type="button" data-intel-action="legend-reset" data-plugin="{}" data-default="true" title="Reset to default">↺</button>"#,
                escape_html(plugin_id)
            )
        } else {
            String::new()
        };
        rows.push_str(&format!(r#"<div class="legend-item" data-legend-item="1"><input type="color" class="legend-item__input" data-legend-input="1" data-plugin="{}" data-default="true" value="{}" /><span class="legend-item__swatch" style="background:{}"></span><span class="legend-item__text"><span>Default Layer Color</span><small>{}</small></span>{}</div>"#, escape_html(plugin_id), escape_html(&input_color), escape_html(color), escape_html(&color.to_uppercase()), reset));
    } else {
        for item in &legend {
            let label = json_string_field(item, "label").unwrap_or_else(|| "Legend item".into());
            let color = json_string_field(item, "color").unwrap_or_else(|| default_color.clone());
            let display = overrides
                .and_then(|map| map.get(&color))
                .and_then(Value::as_str)
                .unwrap_or(&color);
            let input_color = color_input_value(display);
            let filter_id = json_string_field(item, "filterId");
            let filter_value = json_string_field(item, "filterValue");
            let mut active = true;
            if let (Some(filter_id), Some(filter_value)) = (&filter_id, &filter_value) {
                if let Some(FilterValue::Select { values }) = state
                    .store
                    .filters
                    .get(plugin_id)
                    .and_then(|filters| filters.get(filter_id))
                {
                    if !values.is_empty() {
                        active = values.iter().any(|value| value == filter_value);
                    }
                }
            }
            let filter_button = if let (Some(filter_id), Some(filter_value)) =
                (&filter_id, &filter_value)
            {
                format!(
                    r#"<button type="button" class="legend-item__filter{}" data-intel-action="legend-filter" data-plugin="{}" data-filter-id="{}" data-filter-value="{}">Filter</button>"#,
                    if active {
                        " legend-item__filter--active"
                    } else {
                        ""
                    },
                    escape_html(plugin_id),
                    escape_html(filter_id),
                    escape_html(filter_value)
                )
            } else {
                String::new()
            };
            let reset = if overrides.is_some_and(|map| map.contains_key(&color)) {
                format!(
                    r#"<button type="button" data-intel-action="legend-reset" data-plugin="{}" data-original="{}" title="Reset to default">↺</button>"#,
                    escape_html(plugin_id),
                    escape_html(&color)
                )
            } else {
                String::new()
            };
            rows.push_str(&format!(r#"<div class="legend-item{}" data-legend-item="1"><input type="color" class="legend-item__input" data-legend-input="1" data-plugin="{}" data-original="{}" value="{}" /><span class="legend-item__swatch" style="background:{}"></span><span class="legend-item__text"><span>{}</span><small>{}</small></span>{}{}</div>"#, if active { "" } else { " legend-item--inactive" }, escape_html(plugin_id), escape_html(&color), escape_html(&input_color), escape_html(display), escape_html(&label), escape_html(&display.to_uppercase()), filter_button, reset));
        }
    }
    let sidebar = if dynamic && has_plugin_component(plugin_id, "sidebar") {
        r#"<div id="pluginSidebarHost" class="legend-sidebar-host"></div>"#
    } else {
        ""
    };
    format!(
        r#"<div class="legend-panel"><div class="legend-panel__header"><span class="legend-panel__icon">{}</span><span class="legend-panel__title">{} Layer</span></div><div class="legend-panel__description">{}</div>{}<div class="legend-panel__colors"><span class="legend-panel__section">{}</span>{}</div></div>"#,
        escape_html(&icon),
        escape_html(&name),
        escape_html(&description),
        sidebar,
        if legend.len() > 1 {
            "Data Point Colors"
        } else {
            "Data Point Color"
        },
        rows
    )
}

fn timestamp_display(timestamp: chrono::DateTime<chrono::Utc>) -> (String, String) {
    let date = js_sys::Date::new(&JsValue::from_f64(timestamp.timestamp_millis() as f64));
    let options = js_sys::Object::new();
    for (key, value) in [
        ("year", "numeric"),
        ("month", "numeric"),
        ("day", "numeric"),
        ("hour", "numeric"),
        ("minute", "2-digit"),
        ("timeZoneName", "short"),
    ] {
        let _ = js_sys::Reflect::set(
            options.as_ref(),
            &JsValue::from_str(key),
            &JsValue::from_str(value),
        );
    }
    let locale = web_sys::window()
        .and_then(|window| window.navigator().language())
        .unwrap_or_else(|| "en-US".into());
    let local = date
        .to_locale_string(&locale, options.as_ref())
        .as_string()
        .unwrap_or_else(|| timestamp.to_rfc3339());
    let utc = date
        .to_utc_string()
        .as_string()
        .unwrap_or_else(|| timestamp.to_rfc3339());
    (local, utc)
}

fn unmount_intel_plugin_components() {
    for id in ["pluginDetailHost", "pluginSidebarHost"] {
        if let Some(existing) = document().get_element_by_id(id) {
            unmount_plugin_component(existing.into());
        }
    }
}

fn render_data_config(state: &FrontendState) {
    if let Some(intel) = document().get_element_by_id("configIntelContent") {
        unmount_intel_plugin_components();
        if let Some(entity) = &state.store.selected_entity {
            let plugin_name = state
                .layer_names
                .get(&entity.plugin_id)
                .map(String::as_str)
                .unwrap_or(&entity.plugin_id);
            let favorited =
                state.store.favorites.iter().any(|favorite| {
                    favorite.id == entity.id && favorite.plugin_id == entity.plugin_id
                });
            let mut property_rows = intel_row("Latitude", &format!("{:.4}°", entity.latitude));
            property_rows.push_str(&intel_row(
                "Longitude",
                &format!("{:.4}°", entity.longitude),
            ));
            if let Some(altitude) = entity.altitude {
                property_rows.push_str(&intel_row("Altitude", &format!("{altitude:.0} m")));
            }
            let (local_timestamp, utc_timestamp) = timestamp_display(entity.timestamp);
            property_rows.push_str(&format!(
                r#"<div class="intel-prop intel-prop--column"><span class="intel-prop__key">Timestamp</span><div class="intel-prop__value intel-timestamp"><span data-intel-action="timestamp" class="intel-timestamp__local" title="Click to view UTC time">{}</span><span class="intel-timestamp__utc hidden">{}</span></div></div>"#,
                escape_html(&local_timestamp),
                escape_html(&utc_timestamp),
            ));
            let mut summary = format!(
                r#"<div class="intel-panel__entity-header"><span class="intel-panel__entity-icon">◆</span><div class="intel-panel__entity-heading"><div class="intel-panel__entity-title">{}</div><div class="intel-panel__entity-subtitle">{}</div></div><button class="intel-panel__favorite{}" data-intel-action="favorite" type="button" title="{}">{}</button></div>{}{}"#,
                escape_html(entity.label.as_deref().unwrap_or("Unnamed entity")),
                escape_html(plugin_name),
                if favorited {
                    " intel-panel__favorite--active"
                } else {
                    ""
                },
                if favorited {
                    "Remove from favorites"
                } else {
                    "Add to favorites"
                },
                if favorited { "★" } else { "☆" },
                property_rows,
                if has_plugin_component(&entity.plugin_id, "detail") {
                    r#"<div id="pluginDetailHost" class="intel-panel__custom-detail"></div>"#
                        .to_owned()
                } else {
                    dynamic_property_rows(entity)
                },
            );
            let locked = state.store.locked_entity_id.as_deref() == Some(entity.id.as_str());
            summary.push_str(&format!(
                r#"<div class="intel-panel__actions"><button class="intel-panel__action-btn" data-intel-action="face" type="button" title="Face towards">◉<span>Face</span></button><button class="intel-panel__action-btn" data-intel-action="goto" type="button" title="Go to entity">⌖<span>Go To</span></button><button class="intel-panel__action-btn{}" data-intel-action="lock" type="button" title="{}">{}<span>{}</span></button></div>"#,
                if locked { " intel-panel__action-btn--active" } else { "" },
                if locked { "Unlock camera" } else { "Lock camera to entity" },
                if locked { "🔓" } else { "🔒" },
                if locked { "Unlock" } else { "Lock" },
            ));
            intel.set_inner_html(&summary);
            if has_plugin_component(&entity.plugin_id, "detail") {
                if let Some(host) = document().get_element_by_id("pluginDetailHost") {
                    let props = json!({"entity":entity}).to_string();
                    let promise =
                        render_plugin_component(&entity.plugin_id, "detail", host.into(), &props);
                    spawn_local(async move {
                        let _ = wasm_bindgen_futures::JsFuture::from(promise).await;
                    });
                }
            }
        } else if let Some(plugin_id) = state.store.highlight_layer_id.as_ref() {
            intel.set_inner_html(&highlighted_layer_panel(state, plugin_id));
            if state.dynamic_plugins.contains_key(plugin_id)
                && has_plugin_component(plugin_id, "sidebar")
            {
                if let Some(host) = document().get_element_by_id("pluginSidebarHost") {
                    let props = json!({"pluginId":plugin_id}).to_string();
                    let promise =
                        render_plugin_component(plugin_id, "sidebar", host.into(), &props);
                    spawn_local(async move {
                        let _ = wasm_bindgen_futures::JsFuture::from(promise).await;
                    });
                }
            }
        } else {
            intel.set_inner_html(r#"<div class="config-empty">Select an entity on the globe to view intelligence details.</div>"#);
        }
    }
    let config = &state.store.data_config;
    if let Some(input) = document()
        .get_element_by_id("cacheEnabled")
        .and_then(|e| e.dyn_into::<web_sys::HtmlInputElement>().ok())
    {
        input.set_checked(config.cache_enabled);
    }
    for (id, value) in [
        ("cacheMaxAge", config.cache_max_age as f64),
        (
            "maxConcurrentRequests",
            config.max_concurrent_requests as f64,
        ),
        ("retryAttempts", config.retry_attempts as f64),
    ] {
        if let Some(input) = document()
            .get_element_by_id(id)
            .and_then(|e| e.dyn_into::<web_sys::HtmlInputElement>().ok())
        {
            input.set_value(&format!("{value:.0}"));
        }
    }
    for element in selector_elements("[data-exp-feature]") {
        let Ok(input) = element.dyn_into::<web_sys::HtmlInputElement>() else {
            continue;
        };
        let checked = match input.get_attribute("data-exp-feature").as_deref() {
            Some("predictive_loading") => config.experimental_features.predictive_loading,
            Some("realtime_streaming") => config.experimental_features.realtime_streaming,
            Some("clustering_enabled") => config.experimental_features.clustering_enabled,
            Some("show_timeline_highlight") => config.experimental_features.show_timeline_highlight,
            _ => false,
        };
        input.set_checked(checked);
    }
    if let Some(container) = document().get_element_by_id("activeLayerConfigs") {
        let rows = config.polling_intervals.iter().filter(|(plugin_id, _)| {
            state.store.layers.get(*plugin_id).is_some_and(|layer| layer.enabled)
        }).map(|(plugin_id, interval)| {
            let name = state.layer_names.get(plugin_id).map(String::as_str).unwrap_or(plugin_id);
            let settings = if has_plugin_component(plugin_id, "settings") {
                format!(
                    r#"<div class="plugin-settings-host" data-plugin-settings-host="{}"></div>"#,
                    escape_html(plugin_id)
                )
            } else {
                String::new()
            };
            let highlighted = state.store.highlight_layer_id.as_deref() == Some(plugin_id.as_str());
            format!(
                r#"<div class="active-layer-config{}" data-layer-config-plugin="{}"><div class="active-layer-config__name">{} Layer</div><label>Polling Interval (ms)<input data-polling-plugin="{}" type="number" value="{}" /></label>{}</div>"#,
                if highlighted { " active-layer-config--highlighted" } else { "" },
                escape_html(plugin_id),
                escape_html(name), escape_html(plugin_id), interval, settings
            )
        }).collect::<String>();
        for old_host in selector_elements("[data-plugin-settings-host]") {
            unmount_plugin_component(old_host.into());
        }
        if rows.is_empty() {
            container.set_inner_html(r#"<div class="config-empty">No layers enabled. Turn on a layer to configure it.</div>"#);
        } else {
            container.set_inner_html(&rows);
            for host in selector_elements("[data-plugin-settings-host]") {
                let Some(plugin_id) = host.get_attribute("data-plugin-settings-host") else {
                    continue;
                };
                let props = json!({"pluginId":plugin_id}).to_string();
                let promise = render_plugin_component(&plugin_id, "settings", host.into(), &props);
                spawn_local(async move {
                    let _ = wasm_bindgen_futures::JsFuture::from(promise).await;
                });
            }
        }
    }
}

fn numeric_input_value(id: &str) -> Option<u64> {
    document()
        .get_element_by_id(id)
        .and_then(|element| element.dyn_into::<web_sys::HtmlInputElement>().ok())
        .and_then(|input| input.value().parse::<u64>().ok())
}

fn render_feedback(state: &FrontendState) {
    if let Some(overlay) = document().get_element_by_id("feedbackOverlay") {
        overlay
            .class_list()
            .toggle_with_force("hidden", !state.feedback_open)
            .ok();
    }
    if let Some(previews) = document().get_element_by_id("feedbackPreviews") {
        previews.set_inner_html(&state.feedback_screenshots.iter().enumerate().map(|(index,src)|format!(r#"<div class="feedback-preview"><img src="{}" alt="Screenshot {}"/><button type="button" data-feedback-remove="{}">×</button></div>"#,escape_html(src),index+1,index)).collect::<String>());
    }
    let description_len = document()
        .get_element_by_id("feedbackDescription")
        .and_then(|e| e.dyn_into::<web_sys::HtmlTextAreaElement>().ok())
        .map(|input| input.value().len())
        .unwrap_or(0);
    if let Some(count) = document().get_element_by_id("feedbackCharCount") {
        count.set_text_content(Some(&format!("{description_len}/50")));
        count
            .class_list()
            .toggle_with_force("valid", description_len >= 10)
            .ok();
    }
    if let Some(button) = document()
        .get_element_by_id("feedbackSubmit")
        .and_then(|e| e.dyn_into::<web_sys::HtmlButtonElement>().ok())
    {
        button.set_disabled(description_len < 10 || state.feedback_submitting);
        button.set_text_content(if state.feedback_submitting {
            Some("Submitting…")
        } else {
            Some("Submit Feedback")
        });
    }
}

fn feedback_value(id: &str) -> String {
    document()
        .get_element_by_id(id)
        .and_then(|e| e.dyn_into::<web_sys::HtmlTextAreaElement>().ok())
        .map(|input| input.value())
        .or_else(|| {
            document()
                .get_element_by_id(id)
                .and_then(|e| e.dyn_into::<web_sys::HtmlInputElement>().ok())
                .map(|input| input.value())
        })
        .unwrap_or_default()
}

fn wire_feedback(state: &Rc<RefCell<FrontendState>>) {
    if let Some(open) = document()
        .get_element_by_id("openFeedback")
        .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok())
    {
        let click_state = state.clone();
        let onclick = Closure::<dyn FnMut()>::new(move || {
            {
                let mut borrowed = click_state.borrow_mut();
                borrowed.feedback_open = true;
                render_feedback(&borrowed);
            }
            if let Some(input) = document()
                .get_element_by_id("feedbackEmail")
                .and_then(|e| e.dyn_into::<web_sys::HtmlInputElement>().ok())
            {
                if input.value().is_empty() {
                    if let Some(saved) = web_sys::window()
                        .and_then(|w| w.local_storage().ok().flatten())
                        .and_then(|storage| storage.get_item("wwv_feedback_email").ok().flatten())
                    {
                        input.set_value(&saved);
                    }
                }
            }
        });
        open.set_onclick(Some(onclick.as_ref().unchecked_ref()));
        onclick.forget();
    }
    if let Some(overlay) = document()
        .get_element_by_id("feedbackOverlay")
        .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok())
    {
        let click_state = state.clone();
        let onclick =
            Closure::<dyn FnMut(web_sys::MouseEvent)>::new(move |event: web_sys::MouseEvent| {
                let Some(target) = event
                    .target()
                    .and_then(|target| target.dyn_into::<web_sys::Element>().ok())
                else {
                    return;
                };
                if target.id() != "feedbackOverlay" {
                    return;
                }
                let mut borrowed = click_state.borrow_mut();
                borrowed.feedback_open = false;
                render_feedback(&borrowed);
            });
        overlay.set_onclick(Some(onclick.as_ref().unchecked_ref()));
        onclick.forget();
        let key_state = state.clone();
        let onkeydown = Closure::<dyn FnMut(web_sys::KeyboardEvent)>::new(
            move |event: web_sys::KeyboardEvent| {
                if event.key() != "Enter" && event.key() != " " {
                    return;
                }
                let Some(target) = event
                    .target()
                    .and_then(|target| target.dyn_into::<web_sys::Element>().ok())
                else {
                    return;
                };
                if target.id() != "feedbackOverlay" {
                    return;
                }
                let mut borrowed = key_state.borrow_mut();
                borrowed.feedback_open = false;
                render_feedback(&borrowed);
            },
        );
        overlay.set_onkeydown(Some(onkeydown.as_ref().unchecked_ref()));
        onkeydown.forget();
    }
    if let Some(close) = document()
        .get_element_by_id("feedbackClose")
        .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok())
    {
        let click_state = state.clone();
        let onclick = Closure::<dyn FnMut()>::new(move || {
            let mut borrowed = click_state.borrow_mut();
            borrowed.feedback_open = false;
            render_feedback(&borrowed);
        });
        close.set_onclick(Some(onclick.as_ref().unchecked_ref()));
        onclick.forget();
    }
    if let Some(input) = document()
        .get_element_by_id("feedbackDescription")
        .and_then(|e| e.dyn_into::<web_sys::HtmlTextAreaElement>().ok())
    {
        let input_state = state.clone();
        let oninput = Closure::<dyn FnMut()>::new(move || {
            render_feedback(&input_state.borrow());
        });
        input.set_oninput(Some(oninput.as_ref().unchecked_ref()));
        oninput.forget();
    }
    if let Some(input) = document()
        .get_element_by_id("feedbackEmail")
        .and_then(|e| e.dyn_into::<web_sys::HtmlInputElement>().ok())
    {
        let oninput = Closure::<dyn FnMut()>::new(move || {
            if let Some(storage) = web_sys::window().and_then(|w| w.local_storage().ok().flatten())
            {
                let value = feedback_value("feedbackEmail");
                let _ = storage.set_item("wwv_feedback_email", &value);
            }
        });
        input.set_oninput(Some(oninput.as_ref().unchecked_ref()));
        oninput.forget();
    }
    if let Some(upload) = document()
        .get_element_by_id("feedbackUpload")
        .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok())
    {
        let onclick = Closure::<dyn FnMut()>::new(move || {
            if let Some(input) = document()
                .get_element_by_id("feedbackFileInput")
                .and_then(|e| e.dyn_into::<web_sys::HtmlInputElement>().ok())
            {
                input.click();
            }
        });
        upload.set_onclick(Some(onclick.as_ref().unchecked_ref()));
        onclick.forget();
    }
    if let Some(capture) = document()
        .get_element_by_id("feedbackScreenshot")
        .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok())
    {
        let onclick = Closure::<dyn FnMut()>::new(move || {
            let _ = js_sys::eval(
                "window.WwvCaptureFeedbackScreenshot && window.WwvCaptureFeedbackScreenshot()",
            );
        });
        capture.set_onclick(Some(onclick.as_ref().unchecked_ref()));
        onclick.forget();
    }
    if let Some(file_input) = document()
        .get_element_by_id("feedbackFileInput")
        .and_then(|e| e.dyn_into::<web_sys::HtmlInputElement>().ok())
    {
        let file_state = state.clone();
        let onchange = Closure::<dyn FnMut()>::new(move || {
            let Some(input) = document()
                .get_element_by_id("feedbackFileInput")
                .and_then(|e| e.dyn_into::<web_sys::HtmlInputElement>().ok())
            else {
                return;
            };
            let Some(files) = input.files() else { return };
            for index in 0..files.length() {
                if let Some(file) = files.get(index) {
                    let reader = match web_sys::FileReader::new() {
                        Ok(reader) => reader,
                        Err(_) => continue,
                    };
                    let read_state = file_state.clone();
                    let reader_for_load = reader.clone();
                    let onload = Closure::<dyn FnMut()>::once(move || {
                        if let Ok(result) = reader_for_load.result() {
                            if let Some(url) = result.as_string() {
                                let mut borrowed = read_state.borrow_mut();
                                borrowed.feedback_screenshots.push(url);
                                render_feedback(&borrowed);
                            }
                        }
                    });
                    reader.set_onload(Some(onload.as_ref().unchecked_ref()));
                    let _ = reader.read_as_data_url(&file);
                    onload.forget();
                }
            }
            input.set_value("");
        });
        file_input.set_onchange(Some(onchange.as_ref().unchecked_ref()));
        onchange.forget();
    }
    if let Some(previews) = document().get_element_by_id("feedbackPreviews") {
        let click_state = state.clone();
        let onclick =
            Closure::<dyn FnMut(web_sys::MouseEvent)>::new(move |event: web_sys::MouseEvent| {
                let Some(target) = event.target() else { return };
                let Ok(element) = target.dyn_into::<web_sys::Element>() else {
                    return;
                };
                let Ok(Some(button)) = element.closest("[data-feedback-remove]") else {
                    return;
                };
                let Some(index) = button
                    .get_attribute("data-feedback-remove")
                    .and_then(|v| v.parse::<usize>().ok())
                else {
                    return;
                };
                let mut borrowed = click_state.borrow_mut();
                if index < borrowed.feedback_screenshots.len() {
                    borrowed.feedback_screenshots.remove(index);
                }
                render_feedback(&borrowed);
            });
        let _ =
            previews.add_event_listener_with_callback("click", onclick.as_ref().unchecked_ref());
        onclick.forget();
    }
    if let Some(submit) = document()
        .get_element_by_id("feedbackSubmit")
        .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok())
    {
        let submit_state = state.clone();
        let onclick = Closure::<dyn FnMut()>::new(move || {
            let description = feedback_value("feedbackDescription");
            if description.len() < 10 {
                return;
            }
            let steps = feedback_value("feedbackSteps");
            let email = feedback_value("feedbackEmail");
            let feedback_type = document()
                .query_selector("input[name='feedbackType']:checked")
                .ok()
                .flatten()
                .and_then(|e| e.dyn_into::<web_sys::HtmlInputElement>().ok())
                .map(|input| input.value())
                .unwrap_or_else(|| "Bug Report".into());
            let attach_logs = document()
                .get_element_by_id("feedbackAttachLogs")
                .and_then(|e| e.dyn_into::<web_sys::HtmlInputElement>().ok())
                .is_some_and(|input| input.checked());
            let (screenshots, request_state) = {
                {
                    let mut borrowed = submit_state.borrow_mut();
                    borrowed.feedback_submitting = true;
                    render_feedback(&borrowed);
                    (borrowed.feedback_screenshots.clone(), submit_state.clone())
                }
            };
            spawn_local(async move {
                let result=post_json("/api/feedback",serde_json::json!({"type":feedback_type,"description":description,"steps":steps,"attachLogs":attach_logs,"email":email,"screenshots":screenshots,"timestamp":chrono::Utc::now().to_rfc3339()})).await;
                let mut borrowed = request_state.borrow_mut();
                borrowed.feedback_submitting = false;
                if result.is_ok() {
                    borrowed.feedback_screenshots.clear();
                    borrowed.feedback_open = false;
                    if let Some(input) = document()
                        .get_element_by_id("feedbackDescription")
                        .and_then(|e| e.dyn_into::<web_sys::HtmlTextAreaElement>().ok())
                    {
                        input.set_value("");
                    }
                    if let Some(input) = document()
                        .get_element_by_id("feedbackSteps")
                        .and_then(|e| e.dyn_into::<web_sys::HtmlTextAreaElement>().ok())
                    {
                        input.set_value("");
                    }
                    if let Some(error) = document().get_element_by_id("feedbackError") {
                        error.set_text_content(None);
                    }
                } else if let Some(error) = document().get_element_by_id("feedbackError") {
                    error.set_text_content(Some(
                        "Failed to submit feedback. Please try again later.",
                    ));
                }
                render_feedback(&borrowed);
            });
        });
        submit.set_onclick(Some(onclick.as_ref().unchecked_ref()));
        onclick.forget();
    }
}

#[wasm_bindgen(js_name = feedbackAddScreenshot)]
pub fn feedback_add_screenshot(data_url: String) {
    APP_STATE.with(|slot| {
        if let Some(state) = slot.borrow().as_ref() {
            let mut borrowed = state.borrow_mut();
            borrowed.feedback_screenshots.push(data_url);
            render_feedback(&borrowed);
        }
    });
}

fn wire_data_config_panel(state: &Rc<RefCell<FrontendState>>) {
    if let Some(intel) = document()
        .get_element_by_id("configIntelContent")
        .and_then(|element| element.dyn_into::<web_sys::HtmlElement>().ok())
    {
        let click_state = state.clone();
        let onclick =
            Closure::<dyn FnMut(web_sys::MouseEvent)>::new(move |event: web_sys::MouseEvent| {
                let Some(target) = event.target() else { return };
                let Ok(element) = target.dyn_into::<web_sys::Element>() else {
                    return;
                };
                let button = element.closest("[data-intel-action]").ok().flatten();
                if button.is_none() {
                    if element
                        .closest("input[data-legend-input]")
                        .ok()
                        .flatten()
                        .is_none()
                    {
                        if let Ok(Some(row)) = element.closest("[data-legend-item]") {
                            if let Ok(Some(input)) = row.query_selector("[data-legend-input]") {
                                if let Ok(input) = input.dyn_into::<web_sys::HtmlElement>() {
                                    input.click();
                                }
                            }
                        }
                    }
                    return;
                }
                let Some(button) = button else { return };
                let Some(action) = button.get_attribute("data-intel-action") else {
                    return;
                };
                if action == "legend-filter" {
                    let (Some(plugin_id), Some(filter_id), Some(filter_value)) = (
                        button.get_attribute("data-plugin"),
                        button.get_attribute("data-filter-id"),
                        button.get_attribute("data-filter-value"),
                    ) else {
                        return;
                    };
                    let mut borrowed = click_state.borrow_mut();
                    let current = borrowed
                        .store
                        .filters
                        .get(&plugin_id)
                        .and_then(|filters| filters.get(&filter_id))
                        .cloned();
                    let current_values = match current {
                        Some(FilterValue::Select { values }) => values,
                        _ => Vec::new(),
                    };
                    let next_values = if current_values.is_empty() {
                        vec![filter_value.clone()]
                    } else if current_values.iter().any(|value| value == &filter_value) {
                        current_values
                            .into_iter()
                            .filter(|value| value != &filter_value)
                            .collect()
                    } else {
                        let mut values = current_values;
                        values.push(filter_value);
                        values
                    };
                    borrowed.store.set_filter(
                        &plugin_id,
                        &filter_id,
                        FilterValue::Select {
                            values: next_values,
                        },
                    );
                    drop(borrowed);
                    sync(&click_state);
                    return;
                }
                if action == "legend-reset" {
                    let Some(plugin_id) = button.get_attribute("data-plugin") else {
                        return;
                    };
                    update_legend_color(
                        &click_state,
                        &plugin_id,
                        button.get_attribute("data-original").as_deref(),
                        button.get_attribute("data-default").as_deref() == Some("true"),
                        None,
                    );
                    return;
                }
                let Some(entity) = click_state.borrow().store.selected_entity.clone() else {
                    return;
                };
                match action.as_str() {
                    "timestamp" => {
                        if let Ok(Some(container)) = button.closest(".intel-timestamp") {
                            if let Ok(Some(utc)) = container.query_selector(".intel-timestamp__utc")
                            {
                                if utc.class_list().contains("hidden") {
                                    let _ = utc.class_list().remove_1("hidden");
                                } else {
                                    let _ = utc.class_list().add_1("hidden");
                                }
                            }
                        }
                    }
                    "favorite" => toggle_selected_favorite(click_state.clone()),
                    "face" => camera_face_towards(
                        entity.latitude,
                        entity.longitude,
                        entity.altitude.unwrap_or(0.0),
                    ),
                    "goto" => {
                        let behavior = if click_state
                            .borrow()
                            .dynamic_plugins
                            .contains_key(&entity.plugin_id)
                        {
                            serde_wasm_bindgen::from_value::<Value>(plugin_selection_behavior(
                                &entity.plugin_id,
                                entity_to_js(&entity),
                            ))
                            .unwrap_or(Value::Null)
                        } else {
                            Value::Null
                        };
                        let distance = behavior
                            .get("flyToBaseDistance")
                            .and_then(Value::as_f64)
                            .unwrap_or(f64::NAN);
                        camera_go_to(
                            entity.latitude,
                            entity.longitude,
                            entity.altitude.unwrap_or(0.0),
                            distance,
                            f64::NAN,
                            f64::NAN,
                        );
                    }
                    "lock" => {
                        let mut borrowed = click_state.borrow_mut();
                        let was_locked =
                            borrowed.store.locked_entity_id.as_deref() == Some(entity.id.as_str());
                        borrowed.store.locked_entity_id = if was_locked {
                            None
                        } else {
                            Some(entity.id.clone())
                        };
                        let key = if was_locked {
                            String::new()
                        } else {
                            FrontendState::key(&entity)
                        };
                        drop(borrowed);
                        set_camera_lock(&key);
                        render_data_config(&click_state.borrow());
                    }
                    _ => {}
                }
            });
        intel.set_onclick(Some(onclick.as_ref().unchecked_ref()));
        onclick.forget();
        let input_state = state.clone();
        let oninput = Closure::<dyn FnMut(web_sys::Event)>::new(move |event: web_sys::Event| {
            let Some(target) = event.target() else { return };
            let Ok(element) = target.dyn_into::<web_sys::Element>() else {
                return;
            };
            let Ok(Some(input_element)) = element.closest("[data-legend-input]") else {
                return;
            };
            let Ok(input) = input_element.dyn_into::<web_sys::HtmlInputElement>() else {
                return;
            };
            let Some(plugin_id) = input.get_attribute("data-plugin") else {
                return;
            };
            update_legend_color(
                &input_state,
                &plugin_id,
                input.get_attribute("data-original").as_deref(),
                input.get_attribute("data-default").as_deref() == Some("true"),
                Some(input.value()),
            );
        });
        let _ = intel.add_event_listener_with_callback("input", oninput.as_ref().unchecked_ref());
        oninput.forget();
    }
    if let Some(tabs) = document()
        .query_selector(".config-tabs")
        .ok()
        .flatten()
        .and_then(|element| element.dyn_into::<web_sys::HtmlElement>().ok())
    {
        let onwheel =
            Closure::<dyn FnMut(web_sys::WheelEvent)>::new(move |event: web_sys::WheelEvent| {
                if let Some(tabs) = document()
                    .query_selector(".config-tabs")
                    .ok()
                    .flatten()
                    .and_then(|element| element.dyn_into::<web_sys::HtmlElement>().ok())
                {
                    tabs.set_scroll_left(tabs.scroll_left() + event.delta_y() as i32);
                    event.prevent_default();
                }
            });
        let _ = tabs.add_event_listener_with_callback("wheel", onwheel.as_ref().unchecked_ref());
        onwheel.forget();
    }
    for (id, tab) in [
        ("configTabIntel", "intel"),
        ("configTabFilters", "filters"),
        ("configTabOverlay", "overlay"),
        ("configTabAlerts", "alerts"),
        ("configTabAi", "ai"),
    ] {
        if let Some(button) = document()
            .get_element_by_id(id)
            .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok())
        {
            let onclick = Closure::<dyn FnMut()>::new(move || set_config_tab(tab));
            button.set_onclick(Some(onclick.as_ref().unchecked_ref()));
            onclick.forget();
        }
    }
    if let Some(input) = document()
        .get_element_by_id("cacheEnabled")
        .and_then(|e| e.dyn_into::<web_sys::HtmlInputElement>().ok())
    {
        let input_state = state.clone();
        let onchange = Closure::<dyn FnMut()>::new(move || {
            if let Some(input) = document()
                .get_element_by_id("cacheEnabled")
                .and_then(|e| e.dyn_into::<web_sys::HtmlInputElement>().ok())
            {
                input_state.borrow_mut().store.data_config.cache_enabled = input.checked();
            }
        });
        input.set_onchange(Some(onchange.as_ref().unchecked_ref()));
        onchange.forget();
    }
    for (id, field) in [
        ("cacheMaxAge", "cache"),
        ("maxConcurrentRequests", "concurrent"),
        ("retryAttempts", "retry"),
    ] {
        if let Some(input) = document()
            .get_element_by_id(id)
            .and_then(|e| e.dyn_into::<web_sys::HtmlInputElement>().ok())
        {
            let input_state = state.clone();
            let onchange = Closure::<dyn FnMut()>::new(move || {
                let Some(value) = numeric_input_value(id) else {
                    return;
                };
                let mut borrowed = input_state.borrow_mut();
                match field {
                    "cache" => borrowed.store.data_config.cache_max_age = value,
                    "concurrent" => {
                        borrowed.store.data_config.max_concurrent_requests = value as u32
                    }
                    "retry" => borrowed.store.data_config.retry_attempts = value as u32,
                    _ => {}
                }
            });
            input.set_onchange(Some(onchange.as_ref().unchecked_ref()));
            onchange.forget();
        }
    }
    for element in selector_elements("[data-exp-feature]") {
        let Ok(input) = element.dyn_into::<web_sys::HtmlInputElement>() else {
            continue;
        };
        let Some(feature) = input.get_attribute("data-exp-feature") else {
            continue;
        };
        let input_state = state.clone();
        let onchange = Closure::<dyn FnMut()>::new(move || {
            let Some(input) = document()
                .query_selector(&format!("[data-exp-feature='{feature}']"))
                .ok()
                .flatten()
                .and_then(|e| e.dyn_into::<web_sys::HtmlInputElement>().ok())
            else {
                return;
            };
            let mut borrowed = input_state.borrow_mut();
            match feature.as_str() {
                "predictive_loading" => {
                    borrowed
                        .store
                        .data_config
                        .experimental_features
                        .predictive_loading = input.checked()
                }
                "realtime_streaming" => {
                    borrowed
                        .store
                        .data_config
                        .experimental_features
                        .realtime_streaming = input.checked()
                }
                "clustering_enabled" => {
                    borrowed
                        .store
                        .data_config
                        .experimental_features
                        .clustering_enabled = input.checked()
                }
                "show_timeline_highlight" => {
                    borrowed
                        .store
                        .data_config
                        .experimental_features
                        .show_timeline_highlight = input.checked()
                }
                _ => {}
            }
            drop(borrowed);
            render_timeline(&input_state.borrow());
        });
        input.set_onchange(Some(onchange.as_ref().unchecked_ref()));
        onchange.forget();
    }
    if let Some(container) = document().get_element_by_id("activeLayerConfigs") {
        let input_state = state.clone();
        let oninput = Closure::<dyn FnMut(web_sys::Event)>::new(move |event: web_sys::Event| {
            let Some(target) = event.target() else { return };
            let Ok(input) = target.dyn_into::<web_sys::HtmlInputElement>() else {
                return;
            };
            let Some(plugin_id) = input.get_attribute("data-polling-plugin") else {
                return;
            };
            let Ok(interval) = input.value().parse::<u64>() else {
                return;
            };
            input_state
                .borrow_mut()
                .store
                .set_polling_interval(&plugin_id, interval);
            if input_state
                .borrow()
                .dynamic_plugins
                .contains_key(&plugin_id)
            {
                begin_dynamic_plugin_fetch(input_state.clone(), plugin_id, interval as u32);
            }
        });
        if let Some(element) = container.dyn_ref::<web_sys::HtmlElement>() {
            element.set_oninput(Some(oninput.as_ref().unchecked_ref()));
        }
        oninput.forget();
        let click_state = state.clone();
        let onclick =
            Closure::<dyn FnMut(web_sys::MouseEvent)>::new(move |event: web_sys::MouseEvent| {
                let Some(target) = event.target() else { return };
                let Ok(element) = target.dyn_into::<web_sys::Element>() else {
                    return;
                };
                let Ok(Some(card)) = element.closest("[data-layer-config-plugin]") else {
                    return;
                };
                let Some(plugin_id) = card.get_attribute("data-layer-config-plugin") else {
                    return;
                };
                let mut borrowed = click_state.borrow_mut();
                if borrowed.store.highlight_layer_id.as_deref() == Some(plugin_id.as_str()) {
                    borrowed.store.highlight_layer_id = None;
                    drop(borrowed);
                    render_data_config(&click_state.borrow());
                }
            });
        if let Some(element) = container.dyn_ref::<web_sys::HtmlElement>() {
            element.set_onclick(Some(onclick.as_ref().unchecked_ref()));
        }
        onclick.forget();
    }
}

fn render_plugin_management(state: &FrontendState) {
    let Some(list) = document().get_element_by_id("pluginList") else {
        return;
    };
    if state.marketplace_plugins.is_empty() {
        list.set_inner_html(r#"<div class="plugin-empty">No marketplace plugins installed.</div>"#);
        return;
    }
    let rows = state.marketplace_plugins.iter().filter_map(|row| {
        let plugin_id = row.get("pluginId").and_then(Value::as_str)?;
        let config = row.get("config").and_then(Value::as_str).and_then(|raw| serde_json::from_str::<Value>(raw).ok()).unwrap_or(Value::Null);
        let name = config.get("name").and_then(Value::as_str).unwrap_or(plugin_id);
        let trust = config.get("trust").and_then(Value::as_str).unwrap_or("unverified");
        let version = row.get("version").and_then(Value::as_str).unwrap_or("unknown");
        let enabled = row.get("enabled").and_then(Value::as_bool).unwrap_or(false);
        let update = state.plugin_updates.get(plugin_id);
        let actions = if let Some(update_version) = update {
            format!(
                r#"<button data-plugin-update="{}" data-update-version="{}" type="button" {}>Update (v{})</button>"#,
                escape_html(plugin_id),
                escape_html(update_version),
                if state.updating_plugin.as_deref() == Some(plugin_id) { "disabled" } else { "" },
                escape_html(update_version),
            )
        } else {
            format!(
                r#"<button data-plugin-toggle="{}" type="button">{}</button><button data-plugin-uninstall="{}" type="button">Uninstall</button>"#,
                escape_html(plugin_id),
                if enabled { "Disable" } else { "Enable" },
                escape_html(plugin_id),
            )
        };
        Some(format!(
            r#"<div class="plugin-item{}"><div class="plugin-item__head"><span class="plugin-item__name">{}</span><span class="plugin-trust{}">{}</span></div><div class="plugin-item__meta">{} · v{} · {}</div><div class="plugin-item__actions">{}</div></div>"#,
            if enabled { "" } else { " plugin-item--disabled" },
            escape_html(name),
            if trust == "built-in" { " plugin-trust--built-in" } else { "" },
            escape_html(trust),
            escape_html(plugin_id),
            escape_html(version),
            if enabled { "enabled" } else { "disabled" },
            actions,
        ))
    }).collect::<String>();
    let reload_notice = if state.plugin_needs_reload {
        r#"<div class="plugin-reload-notice"><span>Changes require a reload.</span><button data-plugin-reload type="button">Reload App</button></div>"#
    } else {
        ""
    };
    let update_all = if state.plugin_updates.len() > 1 {
        format!(
            r#"<button data-plugin-update-all type="button" {}>Update All ({})</button>"#,
            if state.updating_plugin.is_some() {
                "disabled"
            } else {
                ""
            },
            state.plugin_updates.len(),
        )
    } else {
        String::new()
    };
    let actions = format!(
        r#"<div class="plugins-actions"><button data-plugin-check-updates type="button" {}>{}</button>{}</div>"#,
        if state.checking_plugin_updates {
            "disabled"
        } else {
            ""
        },
        if state.checking_plugin_updates {
            "Checking…"
        } else {
            "Check for Updates"
        },
        update_all,
    );
    list.set_inner_html(&(reload_notice.to_owned() + &rows + &actions));
}

async fn refresh_plugin_management(state: Rc<RefCell<FrontendState>>) {
    let Ok(value) = fetch_json("/api/marketplace/status").await else {
        return;
    };
    let plugins = value
        .get("plugins")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    state.borrow_mut().marketplace_plugins = plugins;
    render_plugin_management(&state.borrow());
}

fn unload_dynamic_plugin(state: &Rc<RefCell<FrontendState>>, plugin_id: &str) {
    unregister_plugin(plugin_id);
    cache_plugin_invalidate(plugin_id);
    let mut borrowed = state.borrow_mut();
    borrowed.dynamic_plugins.remove(plugin_id);
    borrowed.store.remove_layer(plugin_id);
    borrowed.store.entities_by_plugin.remove(plugin_id);
    borrowed.layer_names.remove(plugin_id);
    borrowed.layer_renderings.remove(plugin_id);
}

fn wire_plugin_management(state: &Rc<RefCell<FrontendState>>) {
    let Some(list) = document().get_element_by_id("pluginList") else {
        return;
    };
    let click_state = state.clone();
    let onclick =
        Closure::<dyn FnMut(web_sys::MouseEvent)>::new(move |event: web_sys::MouseEvent| {
            let Some(target) = event.target() else { return };
            let Ok(element) = target.dyn_into::<web_sys::Element>() else {
                return;
            };
            if element
                .closest("[data-plugin-reload]")
                .ok()
                .flatten()
                .is_some()
            {
                if let Some(window) = web_sys::window() {
                    let _ = window.location().reload();
                }
                return;
            }
            if element
                .closest("[data-plugin-check-updates]")
                .ok()
                .flatten()
                .is_some()
            {
                click_state.borrow_mut().checking_plugin_updates = true;
                render_plugin_management(&click_state.borrow());
                let next_state = click_state.clone();
                spawn_local(async move {
                    if let Ok(value) = fetch_json("/api/marketplace/check-updates").await {
                        let mut borrowed = next_state.borrow_mut();
                        borrowed.plugin_updates = value
                            .get("updates")
                            .and_then(Value::as_object)
                            .map(|updates| {
                                updates
                                    .iter()
                                    .filter_map(|(id, version)| {
                                        version
                                            .as_str()
                                            .map(|version| (id.clone(), version.to_owned()))
                                    })
                                    .collect()
                            })
                            .unwrap_or_default();
                        borrowed.checking_plugin_updates = false;
                    } else {
                        next_state.borrow_mut().checking_plugin_updates = false;
                    }
                    render_plugin_management(&next_state.borrow());
                });
                return;
            }
            if let Ok(Some(button)) = element.closest("[data-plugin-update-all]") {
                let updates = click_state.borrow().plugin_updates.clone();
                let next_state = click_state.clone();
                spawn_local(async move {
                    let mut all_success = true;
                    for (plugin_id, version) in updates {
                        next_state.borrow_mut().updating_plugin = Some(plugin_id.clone());
                        render_plugin_management(&next_state.borrow());
                        let result = post_json(
                            "/api/marketplace/install",
                            json!({"pluginId":plugin_id,"version":version}),
                        )
                        .await;
                        if result.is_ok() {
                            next_state.borrow_mut().plugin_updates.remove(&plugin_id);
                        } else {
                            all_success = false;
                        }
                    }
                    {
                        let mut borrowed = next_state.borrow_mut();
                        borrowed.updating_plugin = None;
                        borrowed.plugin_needs_reload =
                            all_success && borrowed.plugin_updates.is_empty();
                    }
                    render_plugin_management(&next_state.borrow());
                });
                return;
            }
            if let Ok(Some(button)) = element.closest("[data-plugin-update]") {
                let Some(plugin_id) = button.get_attribute("data-plugin-update") else {
                    return;
                };
                let Some(version) = button.get_attribute("data-update-version") else {
                    return;
                };
                click_state.borrow_mut().updating_plugin = Some(plugin_id.clone());
                render_plugin_management(&click_state.borrow());
                let next_state = click_state.clone();
                spawn_local(async move {
                    let result = post_json(
                        "/api/marketplace/install",
                        json!({"pluginId":plugin_id,"version":version}),
                    )
                    .await;
                    {
                        let mut borrowed = next_state.borrow_mut();
                        borrowed.updating_plugin = None;
                        if result.is_ok() {
                            borrowed.plugin_updates.remove(&plugin_id);
                            borrowed.plugin_needs_reload = true;
                        }
                    }
                    refresh_plugin_management(next_state.clone()).await;
                    render_plugin_management(&next_state.borrow());
                });
                return;
            }
            if let Ok(Some(button)) = element.closest("[data-plugin-uninstall]") {
                let Some(plugin_id) = button.get_attribute("data-plugin-uninstall") else {
                    return;
                };
                unload_dynamic_plugin(&click_state, &plugin_id);
                let refresh_state = click_state.clone();
                spawn_local(async move {
                    let uninstall_result =
                        post_json("/api/marketplace/uninstall", json!({"pluginId":plugin_id}))
                            .await;
                    if uninstall_result.is_ok() {
                        refresh_state.borrow_mut().plugin_needs_reload = true;
                    }
                    refresh_plugin_management(refresh_state.clone()).await;
                    sync(&refresh_state);
                });
                return;
            }
            let Ok(Some(button)) = element.closest("[data-plugin-toggle]") else {
                return;
            };
            let Some(plugin_id) = button.get_attribute("data-plugin-toggle") else {
                return;
            };
            let enabled = click_state
                .borrow()
                .marketplace_plugins
                .iter()
                .find(|row| row.get("pluginId").and_then(Value::as_str) == Some(plugin_id.as_str()))
                .and_then(|row| row.get("enabled"))
                .and_then(Value::as_bool)
                .unwrap_or(false);
            let action = if enabled { "disable" } else { "enable" };
            let refresh_state = click_state.clone();
            spawn_local(async move {
                let _ = post_json(
                    &format!("/api/marketplace/{action}"),
                    json!({"pluginId":plugin_id}),
                )
                .await;
                if !enabled {
                    sync_marketplace_plugins(refresh_state.clone()).await;
                } else {
                    unload_dynamic_plugin(&refresh_state, &plugin_id);
                }
                refresh_plugin_management(refresh_state.clone()).await;
                sync(&refresh_state);
            });
        });
    if let Some(element) = list.dyn_ref::<web_sys::HtmlElement>() {
        element.set_onclick(Some(onclick.as_ref().unchecked_ref()));
    }
    onclick.forget();
}

fn input_value(id: &str) -> String {
    document()
        .get_element_by_id(id)
        .and_then(|element| element.dyn_into::<web_sys::HtmlInputElement>().ok())
        .map(|input| input.value())
        .unwrap_or_default()
}

fn current_path() -> String {
    web_sys::window()
        .and_then(|window| window.location().pathname().ok())
        .unwrap_or_else(|| "/".into())
}

fn query_param(name: &str) -> Option<String> {
    let search = web_sys::window()?.location().search().ok()?;
    for pair in search.trim_start_matches('?').split('&') {
        let Some((key, value)) = pair.split_once('=') else {
            continue;
        };
        if key == name {
            return urlencoding::decode(value)
                .ok()
                .map(|value| value.into_owned());
        }
    }
    None
}

fn prepare_auth_page() {
    set_hidden("bootOverlay", true);
    if let Some(app) = document().get_element_by_id("app") {
        let _ = app.set_attribute("style", "display:none");
    }
    if let Some(body) = document().body() {
        let _ = body.style().set_property("overflow", "auto");
        if document().get_element_by_id("authPage").is_none() {
            let _ = body.insert_adjacent_html("beforeend", r#"<div class="auth-page" id="authPage"><div class="auth-card" id="authCard"></div></div>"#);
        }
    }
}

fn set_auth_card(title: &str, subtitle: &str, content: &str) {
    prepare_auth_page();
    if let Some(card) = document().get_element_by_id("authCard") {
        card.set_inner_html(&format!(
            r#"<div class="auth-logo">W</div><h1 class="auth-title">{}</h1><p class="auth-subtitle">{}</p>{}"#,
            escape_html(title),
            escape_html(subtitle),
            content
        ));
    }
}

fn set_auth_error(message: &str) {
    set_text("authError", message);
}

fn set_auth_loading(button_id: &str, loading: bool, idle: &str, busy: &str) {
    if let Some(button) = document()
        .get_element_by_id(button_id)
        .and_then(|element| element.dyn_into::<web_sys::HtmlButtonElement>().ok())
    {
        button.set_disabled(loading);
        button.set_text_content(Some(if loading { busy } else { idle }));
    }
}

fn wire_form_submit(id: &str, mut submit: impl FnMut() + 'static) {
    let Some(form) = document()
        .get_element_by_id(id)
        .and_then(|element| element.dyn_into::<web_sys::HtmlFormElement>().ok())
    else {
        return;
    };
    let closure = Closure::<dyn FnMut(web_sys::Event)>::new(move |event: web_sys::Event| {
        event.prevent_default();
        submit();
    });
    form.set_onsubmit(Some(closure.as_ref().unchecked_ref()));
    closure.forget();
}

fn safe_login_redirect(next: Option<String>) -> String {
    let Some(next) = next.filter(|value| !value.is_empty()) else {
        return "/".into();
    };
    if next.starts_with('/') {
        let bytes = next.as_bytes();
        if bytes.get(1) != Some(&b'/') && bytes.get(1) != Some(&b'\\') {
            return next;
        }
    }
    if let (Ok(parsed), Some(window)) = (url::Url::parse(&next), web_sys::window()) {
        if let Ok(origin) = window.location().origin() {
            if parsed.origin().ascii_serialization() == origin {
                return next;
            }
        }
    }
    "/".into()
}

fn render_login_page() {
    let demo = runtime_edition() == "demo";
    let placeholder = if demo {
        "admin@worldwideview.local"
    } else {
        "admin@example.com"
    };
    set_auth_card(
        "Sign in to WorldWideView",
        "Enter your credentials to continue",
        &format!(
            r#"<form id="loginForm" class="auth-form" method="post"><label class="auth-label" for="loginEmail">Email<input id="loginEmail" name="email" type="email" required class="auth-input" placeholder="{placeholder}" /></label><label class="auth-label" for="loginPassword">Password<input id="loginPassword" name="password" type="password" required class="auth-input" /></label><p id="authError" class="auth-error" role="alert"></p><button id="loginSubmit" type="submit" class="auth-submit">Sign In</button></form>"#
        ),
    );
    let next = query_param("next");
    wire_form_submit("loginForm", move || {
        let redirect = safe_login_redirect(next.clone());
        let email = input_value("loginEmail");
        let password = input_value("loginPassword");
        set_auth_error("");
        set_auth_loading("loginSubmit", true, "Sign In", "Signing in...");
        spawn_local(async move {
            let sign_in = || {
                post_json(
                    "/api/ba/sign-in/email",
                    json!({"email":email.clone(),"password":password.clone()}),
                )
            };
            match sign_in().await {
                Ok(_) => {
                    if let Some(window) = web_sys::window() {
                        let _ = window.location().set_href(&redirect);
                    }
                }
                Err(error) if error == "fetch failed" => {
                    set_auth_error(
                        "Could not reach the sign-in service. Check your connection and try again.",
                    );
                    set_auth_loading("loginSubmit", false, "Sign In", "Signing in...");
                }
                Err(_) => {
                    let migrated = match post_json(
                        "/api/auth/migrate-legacy",
                        json!({"email":email,"password":password}),
                    )
                    .await
                    {
                        Ok(value) => value.get("migrated").and_then(Value::as_bool) == Some(true),
                        Err(_) => {
                            set_auth_error(
                                "Could not reach the sign-in service. Check your connection and try again.",
                            );
                            set_auth_loading("loginSubmit", false, "Sign In", "Signing in...");
                            return;
                        }
                    };
                    if !migrated {
                        set_auth_error("Sign in failed. Check your credentials and try again.");
                        set_auth_loading("loginSubmit", false, "Sign In", "Signing in...");
                        return;
                    }
                    match post_json(
                        "/api/ba/sign-in/email",
                        json!({"email":email,"password":password}),
                    )
                    .await
                    {
                        Ok(_) => {
                            if let Some(window) = web_sys::window() {
                                let _ = window.location().set_href(&redirect);
                            }
                        }
                        Err(_) => {
                            set_auth_error("Sign in failed after migration. Try again.");
                            set_auth_loading("loginSubmit", false, "Sign In", "Signing in...");
                        }
                    }
                }
            }
        });
    });
}

fn setup_input(label: &str, id: &str, input_type: &str, placeholder: &str, extra: &str) -> String {
    format!(
        r#"<label class="auth-label" for="{id}">{}<input id="{id}" name="{id}" type="{input_type}" required class="auth-input" placeholder="{}" {extra}/></label>"#,
        escape_html(label),
        escape_html(placeholder)
    )
}

fn render_setup_error_page(error: &str) {
    set_auth_card(
        "Invalid Setup Link",
        "",
        &format!(
            r#"<p class="auth-error" role="alert">{}</p>"#,
            escape_html(if error.is_empty() {
                "This setup link is invalid or has expired."
            } else {
                error
            })
        ),
    );
}

fn render_cloud_activation_form(token: String, email: String, name: String) {
    let email_html = escape_html(&email);
    let name_html = escape_html(&name);
    set_auth_card(
        "Activate Your Account",
        "Set up your password to activate your WorldWideView account",
        &format!(
            r#"<form id="setupForm" class="auth-form" method="post">{}<label class="auth-label" for="setupEmail">Email<input id="setupEmail" name="email" type="email" required class="auth-input" value="{email_html}" readonly /></label>{}{}<p id="authError" class="auth-error" role="alert"></p><button id="setupSubmit" type="submit" class="auth-submit">Activate Account</button></form>"#,
            setup_input(
                "Display Name",
                "setupName",
                "text",
                "Your name",
                &format!(r#"value="{name_html}""#)
            ),
            setup_input(
                "Password",
                "setupPassword",
                "password",
                "Min. 8 characters",
                r#"minlength="8""#
            ),
            setup_input(
                "Confirm Password",
                "setupConfirm",
                "password",
                "",
                r#"minlength="8""#
            )
        ),
    );
    wire_form_submit("setupForm", move || {
        let token = token.clone();
        let name = input_value("setupName");
        let email = input_value("setupEmail");
        let password = input_value("setupPassword");
        set_auth_error("");
        set_auth_loading("setupSubmit", true, "Activate Account", "Activating...");
        spawn_local(async move {
            match post_json(
                "/api/setup/activate",
                json!({"token":token,"name":name,"email":email,"password":password}),
            )
            .await
            {
                Ok(_) => {
                    if let Some(window) = web_sys::window() {
                        let _ = window.location().set_href("/login");
                    }
                }
                Err(error) => {
                    set_auth_error(&error);
                    set_auth_loading("setupSubmit", false, "Activate Account", "Activating...");
                }
            }
        });
    });
}

async fn drive_cloud_setup(token: String) {
    match post_json("/api/setup/validate", json!({"token":token})).await {
        Ok(value) if value.get("valid").and_then(Value::as_bool) == Some(true) => {
            render_cloud_activation_form(
                token,
                value
                    .get("email")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_owned(),
                value
                    .get("name")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_owned(),
            );
        }
        Ok(_) => render_setup_error_page("This setup link is invalid or has expired."),
        Err(error) => render_setup_error_page(&error),
    }
}

fn render_manual_setup_form(initial_error: String) {
    set_auth_card(
        "Welcome to WorldWideView",
        "Create your admin account to get started",
        &format!(
            r#"<form id="setupForm" class="auth-form" method="post">{}{}{}{}<p id="authError" class="auth-error" role="alert">{}</p><button id="setupSubmit" type="submit" class="auth-submit">Create Admin Account</button></form>"#,
            setup_input("Display Name", "setupName", "text", "Admin", ""),
            setup_input("Email", "setupEmail", "email", "admin@example.com", ""),
            setup_input(
                "Password",
                "setupPassword",
                "password",
                "Min. 8 characters",
                r#"minlength="8""#
            ),
            setup_input(
                "Confirm Password",
                "setupConfirm",
                "password",
                "",
                r#"minlength="8""#
            ),
            escape_html(&initial_error)
        ),
    );
    wire_form_submit("setupForm", move || {
        let name = input_value("setupName");
        let email = input_value("setupEmail");
        let password = input_value("setupPassword");
        let confirm = input_value("setupConfirm");
        set_auth_error("");
        set_auth_loading("setupSubmit", true, "Create Admin Account", "Creating...");
        spawn_local(async move {
            match post_json(
                "/api/setup/create-admin",
                json!({"name":name,"email":email,"password":password,"confirm":confirm}),
            )
            .await
            {
                Ok(_) => {
                    if let Some(window) = web_sys::window() {
                        let _ = window.location().set_href("/login");
                    }
                }
                Err(error) => {
                    set_auth_error(&error);
                    set_auth_loading("setupSubmit", false, "Create Admin Account", "Creating...");
                }
            }
        });
    });
}

async fn drive_local_setup() {
    match post_json("/api/setup/ensure-admin", json!({})).await {
        Ok(value) => {
            if value.get("seeded").and_then(Value::as_bool) == Some(true) {
                let email = value
                    .get("email")
                    .and_then(Value::as_str)
                    .unwrap_or("admin@worldwideview.local");
                set_auth_card(
                    "Admin Account Ready",
                    "An admin account was auto-seeded successfully.",
                    &format!(
                        r#"<p class="auth-note">Sign in with <strong>{}</strong> and the configured admin password.</p><a href="/login" class="auth-link">Go to Login</a>"#,
                        escape_html(email)
                    ),
                );
            } else {
                render_manual_setup_form(
                    value
                        .get("error")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_owned(),
                );
            }
        }
        Err(error) => render_manual_setup_form(error),
    }
}

fn render_setup_page() {
    let token = query_param("token");
    if let Some(token) = token.clone().filter(|value| !value.is_empty()) {
        prepare_auth_page();
        if let Some(card) = document().get_element_by_id("authCard") {
            card.set_inner_html(r#"<p class="auth-subtitle">Validating setup link...</p>"#);
        }
        spawn_local(async move { drive_cloud_setup(token).await });
    } else {
        set_auth_card("Welcome to WorldWideView", "Checking setup state...", "");
        spawn_local(async move { drive_local_setup().await });
    }
}

fn render_locked_page() {
    set_hidden("bootOverlay", true);
    if let Some(app) = document().get_element_by_id("app") {
        let _ = app.set_attribute("style", "display:none");
    }
    if let Some(body) = document().body() {
        let _ = body.style().set_property("overflow", "auto");
        let reason = query_param("reason")
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| "This workspace is locked. Contact the workspace owner.".into());
        let _ = body.insert_adjacent_html(
            "beforeend",
            &format!(
                r#"<div style="display:flex;flex-direction:column;align-items:center;justify-content:center;min-height:100vh;padding:2rem;text-align:center"><h1 style="font-size:2rem;margin-bottom:1rem">Workspace Locked</h1><p style="color:#666;max-width:400px">{}</p></div>"#,
                escape_html(&reason)
            ),
        );
    }
}

fn render_marketplace_connect_status_page() {
    prepare_auth_page();
    let connected = query_param("connected");
    let error = query_param("error");
    let (icon, title, message, try_again) = if connected.as_deref() == Some("true") {
        (
            "✔️",
            "Successfully Connected!",
            "Your globe is now linked to your marketplace account. You can browse and install plugins directly from the marketplace.",
            false,
        )
    } else {
        match error.as_deref() {
            Some("state_mismatch") => (
                "🔒",
                "Security Check Failed",
                "The connection request could not be verified. This usually happens when the authentication session expired. Please try connecting again.",
                true,
            ),
            Some("missing_verifier") => (
                "⏳",
                "Session Expired",
                "The connection request took too long and the security credentials expired. Please try connecting again.",
                true,
            ),
            Some("token_exchange_failed") => (
                "⚠",
                "Connection Failed",
                "Could not complete the connection. The marketplace may be temporarily unavailable. Please try again later.",
                true,
            ),
            Some("encryption_failed") => (
                "🗝",
                "Configuration Error",
                "Could not secure your connection. The server is missing the required encryption key (ENCRYPTION_MASTER_KEY). Contact your administrator.",
                true,
            ),
            _ => (
                "❗",
                "Something Went Wrong",
                "An unexpected error occurred during the connection process. Please try again.",
                true,
            ),
        }
    };
    let retry = if try_again {
        r#"<a href="/api/marketplace/connect" class="connect-status-btn connect-status-primary">Try Again</a>"#
    } else {
        ""
    };
    if let Some(container) = document().get_element_by_id("authPage") {
        let _ = container.set_attribute("class", "connect-status-page");
        container.set_inner_html(&format!(
            r#"<div class="connect-status-card"><span class="connect-status-icon">{}</span><h1 class="connect-status-title">{}</h1><p class="connect-status-message">{}</p><div class="connect-status-actions"><a href="/" class="connect-status-btn connect-status-secondary">← Back to Globe</a>{}</div></div>"#,
            icon, title, message, retry
        ));
    }
}

fn render_auth_route_page() -> bool {
    match current_path().as_str() {
        "/login" => {
            render_login_page();
            true
        }
        "/setup" => {
            render_setup_page();
            true
        }
        "/locked" => {
            render_locked_page();
            true
        }
        "/marketplace/connect-status" => {
            render_marketplace_connect_status_page();
            true
        }
        _ => false,
    }
}

fn update_auth_ui(session: Option<&Value>) {
    let label = session
        .and_then(|session| session.get("user"))
        .and_then(|user| user.get("email"))
        .and_then(Value::as_str)
        .unwrap_or("Sign in");
    set_text("authButton", label);
    set_hidden("signOutButton", session.is_none());
    set_hidden("authPanel", session.is_some());
}

fn apply_auth_session(state: &Rc<RefCell<FrontendState>>, session: Option<&Value>) {
    let role = session
        .and_then(|session| session.get("user"))
        .and_then(|user| user.get("role"))
        .and_then(Value::as_str)
        .map(str::to_owned);
    state.borrow_mut().session_user_role = role;
    update_auth_ui(session);
    render_timeline(&state.borrow());
}

async fn refresh_session_ui(state: Rc<RefCell<FrontendState>>) {
    if let Ok(value) = fetch_json("/api/ba/get-session").await {
        apply_auth_session(&state, if value.is_null() { None } else { Some(&value) });
    }
}

fn submit_auth(state: Rc<RefCell<FrontendState>>, session_id: String, sign_up: bool) {
    spawn_local(async move {
        let email = input_value("authEmail");
        let password = input_value("authPassword");
        let name = input_value("authName");
        if email.is_empty() || password.is_empty() {
            set_text("authMessage", "Email and password are required");
            return;
        }
        let mut body = serde_json::json!({"email":email,"password":password});
        if sign_up && !name.is_empty() {
            body["name"] = Value::String(name);
        }
        let url = if sign_up {
            "/api/ba/sign-up/email"
        } else {
            "/api/ba/sign-in/email"
        };
        match post_json(url, body).await {
            Ok(value) => {
                set_text("authMessage", "");
                apply_auth_session(
                    &state,
                    Some(
                        &serde_json::json!({"user":value.get("user").cloned().unwrap_or(Value::Null)}),
                    ),
                );
                push_globe_state(state, session_id).await;
            }
            Err(error) => set_text("authMessage", &error),
        }
    });
}

fn wire_sign_out(state: &Rc<RefCell<FrontendState>>) {
    let Some(button) = document()
        .get_element_by_id("signOutButton")
        .and_then(|element| element.dyn_into::<web_sys::HtmlElement>().ok())
    else {
        return;
    };
    let click_state = state.clone();
    let onclick = Closure::<dyn FnMut()>::new(move || {
        let click_state = click_state.clone();
        spawn_local(async move {
            let _ = post_json("/api/ba/sign-out", json!({})).await;
            apply_auth_session(&click_state, None);
            set_hidden("authPanel", false);
        });
    });
    button.set_onclick(Some(onclick.as_ref().unchecked_ref()));
    onclick.forget();
}

fn close_keys_modal() {
    let Some(overlay) = document().get_element_by_id("apiKeysModalOverlay") else {
        return;
    };
    if let (Some(keys), Some(placeholder)) = (
        document().get_element_by_id("keysTab"),
        document().get_element_by_id("keysTabPlaceholder"),
    ) {
        if let Some(parent) = placeholder.parent_node() {
            let _ = parent.insert_before(&keys, Some(&placeholder));
        }
        placeholder.remove();
        let keys_active = document()
            .get_element_by_id("tabKeys")
            .is_some_and(|tab| tab.class_name().contains("panel-tab--active"));
        let _ = keys.class_list().toggle_with_force("hidden", !keys_active);
    }
    let _ = overlay.class_list().add_1("hidden");
}

fn open_keys_modal() {
    let (Some(overlay), Some(body), Some(keys)) = (
        document().get_element_by_id("apiKeysModalOverlay"),
        document().get_element_by_id("apiKeysModalBody"),
        document().get_element_by_id("keysTab"),
    ) else {
        return;
    };
    if document().get_element_by_id("keysTabPlaceholder").is_none() {
        if let (Some(parent), Ok(placeholder)) =
            (keys.parent_node(), document().create_element("div"))
        {
            placeholder.set_id("keysTabPlaceholder");
            let _ = placeholder.class_list().add_1("hidden");
            let _ = parent.insert_before(&placeholder, Some(&keys));
        }
    }
    let _ = body.append_child(&keys);
    let _ = keys.class_list().remove_1("hidden");
    let _ = overlay.class_list().remove_1("hidden");
}

fn wire_keys_modal() {
    if let Some(button) = document()
        .get_element_by_id("apiKeysButton")
        .and_then(|element| element.dyn_into::<web_sys::HtmlElement>().ok())
    {
        let onclick = Closure::<dyn FnMut()>::new(open_keys_modal);
        button.set_onclick(Some(onclick.as_ref().unchecked_ref()));
        onclick.forget();
    }
    if let Some(button) = document()
        .get_element_by_id("apiKeysModalClose")
        .and_then(|element| element.dyn_into::<web_sys::HtmlElement>().ok())
    {
        let onclick = Closure::<dyn FnMut()>::new(close_keys_modal);
        button.set_onclick(Some(onclick.as_ref().unchecked_ref()));
        onclick.forget();
    }
    if let Some(overlay) = document()
        .get_element_by_id("apiKeysModalOverlay")
        .and_then(|element| element.dyn_into::<web_sys::HtmlElement>().ok())
    {
        let onclick =
            Closure::<dyn FnMut(web_sys::MouseEvent)>::new(move |event: web_sys::MouseEvent| {
                if event
                    .target()
                    .and_then(|target| target.dyn_into::<web_sys::Element>().ok())
                    .is_some_and(|target| target.id() == "apiKeysModalOverlay")
                {
                    close_keys_modal();
                }
            });
        overlay.set_onclick(Some(onclick.as_ref().unchecked_ref()));
        onclick.forget();
    }
}

fn wire_auth(state: &Rc<RefCell<FrontendState>>, session_id: &str) {
    if let Some(button) = document().get_element_by_id("authButton") {
        let onclick = Closure::<dyn FnMut()>::new(move || {
            let panel = document().get_element_by_id("authPanel");
            let hidden = panel.is_some_and(|element| element.class_name().contains("hidden"));
            set_hidden("authPanel", !hidden);
        });
        if let Some(element) = button.dyn_ref::<web_sys::HtmlElement>() {
            element.set_onclick(Some(onclick.as_ref().unchecked_ref()));
        }
        onclick.forget();
    }
    if let Some(button) = document().get_element_by_id("authClose") {
        let onclick = Closure::<dyn FnMut()>::new(move || set_hidden("authPanel", true));
        if let Some(element) = button.dyn_ref::<web_sys::HtmlElement>() {
            element.set_onclick(Some(onclick.as_ref().unchecked_ref()));
        }
        onclick.forget();
    }
    for (id, sign_up) in [("signInButton", false), ("signUpButton", true)] {
        if let Some(button) = document().get_element_by_id(id) {
            let click_state = state.clone();
            let click_session = session_id.to_owned();
            let onclick = Closure::<dyn FnMut()>::new(move || {
                submit_auth(click_state.clone(), click_session.clone(), sign_up)
            });
            if let Some(element) = button.dyn_ref::<web_sys::HtmlElement>() {
                element.set_onclick(Some(onclick.as_ref().unchecked_ref()));
            }
            onclick.forget();
        }
    }
    let refresh_state = state.clone();
    spawn_local(async move { refresh_session_ui(refresh_state).await });
}

async fn publish_mcp_catalog(
    manifests: &[ManifestSummary],
    filter_definitions: &BTreeMap<String, Vec<FilterDefinition>>,
) {
    let mut capabilities = manifests
        .iter()
        .flat_map(|manifest| manifest.mcp_capabilities.iter().cloned())
        .collect::<Vec<_>>();
    capabilities.sort();
    capabilities.dedup();
    let tools = manifests
        .iter()
        .flat_map(|manifest| {
            manifest.mcp_tools.iter().filter_map(move |tool| {
                let name = tool.get("name").and_then(Value::as_str)?;
                Some(serde_json::json!({
                    "namespacedName": format!("{}__{}", manifest.id, name),
                    "pluginId": manifest.id,
                    "description": tool.get("description").and_then(Value::as_str).unwrap_or_default(),
                    "inputSchema": tool.get("inputSchema").cloned().unwrap_or_else(|| serde_json::json!({"type":"object"})),
                    "mcpCapabilities": if manifest.mcp_capabilities.is_empty() { Value::Null } else { serde_json::json!(manifest.mcp_capabilities) },
                }))
            })
        })
        .collect::<Vec<_>>();
    if tools.is_empty() && filter_definitions.is_empty() {
        return;
    }
    let payload = serde_json::json!({
        "tools": tools,
        "capabilities": capabilities,
        "filterDefinitions": filter_definitions,
    });
    let _ = post_json("/api/mcp/catalog", payload).await;
}

async fn publish_state_catalog(state: Rc<RefCell<FrontendState>>) {
    let (manifests, filter_definitions) = {
        let borrowed = state.borrow();
        (
            borrowed
                .catalog_manifests
                .values()
                .cloned()
                .collect::<Vec<_>>(),
            borrowed.filter_definitions.clone(),
        )
    };
    publish_mcp_catalog(&manifests, &filter_definitions).await;
}

fn time_range_js(state: &FrontendState) -> JsValue {
    serde_json::json!({
        "start": state.store.time_range.start.to_rfc3339(),
        "end": state.store.time_range.end.to_rfc3339(),
    })
    .serialize(&serde_wasm_bindgen::Serializer::json_compatible())
    .unwrap_or(JsValue::NULL)
}

const CLOUD_ENGINE_URL: &str = "wss://dataenginev2.worldwideview.dev/stream"; // lint-url: allow

fn engine_config_value(key: &str) -> Option<String> {
    let window = web_sys::window()?;
    let config = js_sys::Reflect::get(&window, &JsValue::from_str("WWV_ENGINE_CONFIG")).ok()?;
    js_sys::Reflect::get(&config, &JsValue::from_str(key))
        .ok()
        .and_then(|value| value.as_string())
        .filter(|value| !value.is_empty())
}

fn engine_config_bool(key: &str, fallback: bool) -> bool {
    web_sys::window()
        .and_then(|window| {
            js_sys::Reflect::get(&window, &JsValue::from_str("WWV_ENGINE_CONFIG")).ok()
        })
        .and_then(|config| js_sys::Reflect::get(&config, &JsValue::from_str(key)).ok())
        .and_then(|value| value.as_bool())
        .unwrap_or(fallback)
}

fn engine_config_u32(key: &str, fallback: u32) -> u32 {
    let window = web_sys::window();
    window
        .and_then(|window| {
            js_sys::Reflect::get(&window, &JsValue::from_str("WWV_ENGINE_CONFIG")).ok()
        })
        .and_then(|config| js_sys::Reflect::get(&config, &JsValue::from_str(key)).ok())
        .and_then(|value| value.as_f64())
        .filter(|value| *value > 0.0)
        .map(|value| value as u32)
        .unwrap_or(fallback)
}

fn normalize_ws_stream_url(url: &str) -> String {
    let mut normalized = url
        .trim()
        .replace("https://", "wss://")
        .replace("http://", "ws://");
    while normalized.ends_with('/') {
        normalized.pop();
    }
    if !normalized.ends_with("/stream") {
        normalized = format!("{normalized}/stream");
    }
    normalized
}

fn default_engine_url() -> String {
    engine_config_value("pluginDataEngineUrl")
        .map(|url| normalize_ws_stream_url(&url))
        .unwrap_or_else(|| CLOUD_ENGINE_URL.into())
}

fn local_engine_port() -> String {
    engine_config_value("localEnginePort").unwrap_or_else(|| "5000".into())
}

fn local_engine_http_url() -> String {
    let window = web_sys::window().expect("window");
    let location = window.location();
    let protocol = location.protocol().unwrap_or_else(|_| "http:".into());
    let hostname = location.hostname().unwrap_or_else(|_| "localhost".into());
    format!("{protocol}//{hostname}:{}/manifest", local_engine_port())
}

fn local_engine_ws_url() -> String {
    let window = web_sys::window().expect("window");
    let location = window.location();
    let secure = location.protocol().as_deref() == Ok("https:");
    let hostname = location.hostname().unwrap_or_else(|_| "localhost".into());
    format!(
        "{}//{}:{}/stream",
        if secure { "wss:" } else { "ws:" },
        hostname,
        local_engine_port()
    )
}

fn local_engine_blocklisted(plugin_id: &str) -> bool {
    engine_config_value("localEngineBlocklist")
        .map(|list| list.split(',').map(str::trim).any(|id| id == plugin_id))
        .unwrap_or(false)
}

fn resolve_dynamic_stream_url(state: &FrontendState, plugin_id: &str) -> Option<String> {
    let local_available = state
        .local_engine_plugins
        .as_ref()
        .is_some_and(|plugins| plugins.contains(plugin_id));
    if local_available && !local_engine_blocklisted(plugin_id) {
        return Some(local_engine_ws_url());
    }
    state
        .dynamic_plugins
        .get(plugin_id)
        .and_then(|meta| meta.stream_url.clone())
        .or_else(|| Some(default_engine_url()))
}

fn start_local_engine_manifest_discovery(state: Rc<RefCell<FrontendState>>) {
    {
        let borrowed = state.borrow();
        if borrowed.local_engine_manifest_fetched {
            return;
        }
        let retry_ms = engine_config_u32("discoveryRetryMs", 30_000) as f64;
        if borrowed.local_engine_last_failure_ms > 0.0
            && js_sys::Date::now() - borrowed.local_engine_last_failure_ms < retry_ms
        {
            return;
        }
    }
    spawn_local(async move {
        let result = async {
            let window = web_sys::window().ok_or("missing window")?;
            let controller = web_sys::AbortController::new().map_err(|_| "abort unavailable")?;
            let signal = controller.signal();
            let headers = web_sys::Headers::new().map_err(|_| "headers unavailable")?;
            let init = web_sys::RequestInit::new();
            init.set_method("GET");
            init.set_headers(&headers);
            init.set_signal(Some(&signal));
            let timeout_ms = engine_config_u32("discoveryTimeoutMs", 2_000) as i32;
            let abort_controller = controller.clone();
            let abort = Closure::<dyn FnMut()>::new(move || abort_controller.abort());
            let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(
                abort.as_ref().unchecked_ref(),
                timeout_ms,
            );
            abort.forget();
            let response_value = wasm_bindgen_futures::JsFuture::from(
                window.fetch_with_str_and_init(&local_engine_http_url(), &init),
            )
            .await
            .map_err(|_| "manifest fetch failed".to_string())?;
            let response: web_sys::Response =
                response_value.dyn_into().map_err(|_| "invalid response")?;
            if !response.ok() {
                return Err("manifest fetch rejected".to_string());
            }
            let json_promise = response.json().map_err(|_| "json unavailable")?;
            let value = wasm_bindgen_futures::JsFuture::from(json_promise)
                .await
                .map_err(|_| "json parse failed")?;
            let value: Value =
                serde_wasm_bindgen::from_value(value).map_err(|err| err.to_string())?;
            let plugins = value
                .get("plugins")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default()
                .into_iter()
                .filter_map(|id| id.as_str().map(str::to_owned))
                .collect::<std::collections::BTreeSet<_>>();
            Ok(plugins)
        }
        .await;
        match result {
            Ok(plugins) => {
                let mut borrowed = state.borrow_mut();
                borrowed.local_engine_plugins = Some(plugins);
                borrowed.local_engine_manifest_fetched = true;
                borrowed.local_engine_last_failure_ms = 0.0;
            }
            Err(_) => {
                state.borrow_mut().local_engine_last_failure_ms = js_sys::Date::now();
            }
        }
        let plugin_ids = state
            .borrow()
            .dynamic_plugins
            .keys()
            .cloned()
            .collect::<Vec<_>>();
        for plugin_id in plugin_ids {
            sync_dynamic_plugin_stream(&state, &plugin_id);
        }
    });
}

fn sync_dynamic_plugin_stream(state: &Rc<RefCell<FrontendState>>, plugin_id: &str) {
    let active = state
        .borrow()
        .store
        .layers
        .get(plugin_id)
        .is_some_and(|layer| layer.enabled);
    let Some(resolved_url) = resolve_dynamic_stream_url(&state.borrow(), plugin_id) else {
        return;
    };
    let previous_url = {
        let mut borrowed = state.borrow_mut();
        let Some(meta) = borrowed.dynamic_plugins.get_mut(plugin_id) else {
            return;
        };
        let previous = meta.subscribed_stream_url.clone();
        if active {
            if previous.as_deref() != Some(resolved_url.as_str()) {
                meta.subscribed_stream_url = Some(resolved_url.clone());
            }
        } else {
            meta.subscribed_stream_url = None;
        }
        previous
    };
    if active {
        if previous_url.as_deref() != Some(resolved_url.as_str()) {
            if let Some(previous) = previous_url {
                unsubscribe_plugin_stream(plugin_id, &previous);
            }
            subscribe_plugin_stream(plugin_id, &resolved_url);
        }
    } else if let Some(previous) = previous_url {
        unsubscribe_plugin_stream(plugin_id, &previous);
    } else {
        unsubscribe_plugin_stream(plugin_id, &resolved_url);
    }
    if state.borrow().store.is_playback_mode {
        if active {
            fetch_timeline_availability(state.clone(), plugin_id.to_owned());
        } else {
            clear_timeline_availability(state, plugin_id);
        }
    }
}

fn trigger_dynamic_plugin_fetch(state: Rc<RefCell<FrontendState>>, plugin_id: String) {
    if !state.borrow().dynamic_plugins.contains_key(&plugin_id) {
        return;
    }
    state.borrow_mut().store.set_layer_loading(&plugin_id, true);
    spawn_local(async move {
        let cache_enabled = state.borrow().store.data_config.cache_enabled;
        if cache_enabled {
            if let Ok(cached) =
                wasm_bindgen_futures::JsFuture::from(cache_plugin_get(&plugin_id)).await
            {
                let entities =
                    serde_wasm_bindgen::from_value::<Vec<GeoEntity>>(cached).unwrap_or_default();
                if !entities.is_empty() {
                    state.borrow_mut().replace_layer(&plugin_id, entities);
                    sync(&state);
                }
            }
        }
        let time_range = {
            let borrowed = state.borrow();
            time_range_js(&borrowed)
        };
        set_plugin_time_range(&plugin_id, time_range.clone());
        let promise = fetch_plugin(&plugin_id, time_range);
        match wasm_bindgen_futures::JsFuture::from(promise).await {
            Ok(value) => {
                let entities =
                    serde_wasm_bindgen::from_value::<Vec<GeoEntity>>(value).unwrap_or_default();
                {
                    let mut borrowed = state.borrow_mut();
                    borrowed.replace_layer(&plugin_id, entities);
                    borrowed.store.set_layer_loading(&plugin_id, false);
                    borrowed
                        .store
                        .set_layer_fetched_at(&plugin_id, Some(chrono::Utc::now().to_rfc3339()));
                }
                sync(&state);
            }
            Err(error) => {
                state
                    .borrow_mut()
                    .store
                    .set_layer_loading(&plugin_id, false);
                warn(&format!(
                    "plugin {plugin_id} fetch failed: {}",
                    js_error_message(error)
                ));
            }
        }
    });
}

fn schedule_alert_toast_dismissal(toast_id: String) {
    let closure = Closure::<dyn FnMut()>::once(move || {
        APP_STATE.with(|slot| {
            if let Some(state) = slot.borrow().as_ref().cloned() {
                state
                    .borrow_mut()
                    .alert_toasts
                    .retain(|toast| toast.get("id").and_then(Value::as_str) != Some(&toast_id));
                sync(&state);
            }
        });
    });
    let _ = web_sys::window()
        .expect("window")
        .set_timeout_with_callback_and_timeout_and_arguments_0(
            closure.as_ref().unchecked_ref(),
            8_000,
        );
    closure.forget();
}

async fn refresh_seeder_health(state: Rc<RefCell<FrontendState>>) {
    if let Ok(value) = fetch_json("/api/health").await {
        if let Some(entries) = value.get("seederHealth").and_then(Value::as_object) {
            {
                let mut borrowed = state.borrow_mut();
                for (plugin_id, health) in entries {
                    borrowed
                        .store
                        .update_seeder_health(plugin_id, health.clone());
                }
            }
            sync(&state);
        }
    }
}

async fn refresh_alert_rules(state: Rc<RefCell<FrontendState>>) {
    state.borrow_mut().alert_rules_loading = true;
    match fetch_json("/api/alerts").await {
        Ok(value) => {
            let rules = value
                .get("rules")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            let mut borrowed = state.borrow_mut();
            borrowed.alert_rules = rules;
            borrowed.alert_rules_loading = false;
            borrowed.alert_rules_error = None;
            borrowed.alert_ui_revision += 1;
            render_alerts_panel(&borrowed);
        }
        Err(error) => {
            let mut borrowed = state.borrow_mut();
            borrowed.alert_rules_loading = false;
            borrowed.alert_rules_error = Some(error);
            borrowed.alert_ui_revision += 1;
            render_alerts_panel(&borrowed);
        }
    }
}

fn schedule_alert_rules_refresh(state: Rc<RefCell<FrontendState>>) {
    let tick_state = state.clone();
    let closure = Closure::<dyn FnMut()>::once(move || {
        let next_state = tick_state.clone();
        spawn_local(async move {
            refresh_alert_rules(next_state.clone()).await;
            schedule_alert_rules_refresh(next_state);
        });
    });
    let _ = web_sys::window()
        .expect("window")
        .set_timeout_with_callback_and_timeout_and_arguments_0(
            closure.as_ref().unchecked_ref(),
            60_000,
        );
    closure.forget();
}

fn begin_dynamic_plugin_fetch(
    state: Rc<RefCell<FrontendState>>,
    plugin_id: String,
    interval_ms: u32,
) {
    let generation = {
        let mut borrowed = state.borrow_mut();
        let generation = borrowed
            .poll_generations
            .get(&plugin_id)
            .copied()
            .unwrap_or(0)
            + 1;
        borrowed
            .poll_generations
            .insert(plugin_id.clone(), generation);
        generation
    };
    schedule_dynamic_plugin_fetch(state, plugin_id, interval_ms, generation);
}

fn schedule_dynamic_plugin_fetch(
    state: Rc<RefCell<FrontendState>>,
    plugin_id: String,
    interval_ms: u32,
    generation: u64,
) {
    let tick_state = state.clone();
    let tick_plugin = plugin_id.clone();
    let closure = Closure::<dyn FnMut()>::once(move || {
        let next_state = tick_state.clone();
        let next_plugin = tick_plugin.clone();
        spawn_local(async move {
            if next_state
                .borrow()
                .poll_generations
                .get(&next_plugin)
                .copied()
                != Some(generation)
            {
                return;
            }
            let (enabled, time_range) = {
                let borrowed = next_state.borrow();
                (
                    borrowed
                        .store
                        .layers
                        .get(&next_plugin)
                        .is_some_and(|layer| layer.enabled),
                    time_range_js(&borrowed),
                )
            };
            if enabled {
                next_state
                    .borrow_mut()
                    .store
                    .set_layer_loading(&next_plugin, true);
                set_plugin_time_range(&next_plugin, time_range.clone());
                let promise = fetch_plugin(&next_plugin, time_range);
                match wasm_bindgen_futures::JsFuture::from(promise).await {
                    Ok(value) => {
                        let entities = serde_wasm_bindgen::from_value::<Vec<GeoEntity>>(value)
                            .unwrap_or_default();
                        {
                            let mut borrowed = next_state.borrow_mut();
                            borrowed.replace_layer(&next_plugin, entities);
                            borrowed.store.set_layer_loading(&next_plugin, false);
                            borrowed.store.set_layer_fetched_at(
                                &next_plugin,
                                Some(chrono::Utc::now().to_rfc3339()),
                            );
                        }
                        sync(&next_state);
                    }
                    Err(error) => {
                        next_state
                            .borrow_mut()
                            .store
                            .set_layer_loading(&next_plugin, false);
                        warn(&format!(
                            "plugin {next_plugin} fetch failed: {}",
                            js_error_message(error)
                        ));
                    }
                }
            }
            let configured_interval = next_state
                .borrow()
                .store
                .data_config
                .polling_intervals
                .get(&next_plugin)
                .copied()
                .unwrap_or(interval_ms as u64)
                .clamp(1_000, 3_600_000) as u32;
            if next_state
                .borrow()
                .poll_generations
                .get(&next_plugin)
                .copied()
                == Some(generation)
            {
                schedule_dynamic_plugin_fetch(
                    next_state,
                    next_plugin,
                    configured_interval,
                    generation,
                );
            }
        });
    });
    let _ = web_sys::window()
        .expect("window")
        .set_timeout_with_callback_and_timeout_and_arguments_0(
            closure.as_ref().unchecked_ref(),
            interval_ms as i32,
        );
    closure.forget();
}

fn local_storage_string_set(key: &str) -> BTreeSet<String> {
    let Some(storage) = web_sys::window().and_then(|window| window.local_storage().ok().flatten())
    else {
        return BTreeSet::new();
    };
    storage
        .get_item(key)
        .ok()
        .flatten()
        .and_then(|raw| serde_json::from_str::<Vec<String>>(&raw).ok())
        .unwrap_or_default()
        .into_iter()
        .collect()
}

fn write_local_storage_string_set(key: &str, values: &BTreeSet<String>) {
    let Some(storage) = web_sys::window().and_then(|window| window.local_storage().ok().flatten())
    else {
        return;
    };
    let values = values.iter().cloned().collect::<Vec<_>>();
    if let Ok(raw) = serde_json::to_string(&values) {
        storage.set_item(key, &raw).ok();
    }
}

fn approve_unverified_plugin(plugin_id: &str) {
    let mut approved = local_storage_string_set("wwv_approved_unverified_plugins");
    approved.insert(plugin_id.to_owned());
    write_local_storage_string_set("wwv_approved_unverified_plugins", &approved);
    let mut denied = local_storage_string_set("wwv_denied_unverified_plugins");
    if denied.remove(plugin_id) {
        write_local_storage_string_set("wwv_denied_unverified_plugins", &denied);
    }
}

fn deny_unverified_plugin(plugin_id: &str) {
    let mut denied = local_storage_string_set("wwv_denied_unverified_plugins");
    denied.insert(plugin_id.to_owned());
    write_local_storage_string_set("wwv_denied_unverified_plugins", &denied);
}

fn dynamic_plugin_disabled(plugin_id: &str) -> bool {
    let Some(storage) = web_sys::window().and_then(|window| window.local_storage().ok().flatten())
    else {
        return false;
    };
    let Ok(Some(raw)) = storage.get_item("wwv-disabled-plugins") else {
        return false;
    };
    serde_json::from_str::<Vec<String>>(&raw)
        .map(|ids| ids.iter().any(|id| id == plugin_id))
        .unwrap_or(false)
}

async fn fetch_disabled_builtin_ids() -> Option<BTreeSet<String>> {
    let value = fetch_json("/api/marketplace/disabled-builtins")
        .await
        .ok()?;
    Some(
        value
            .get("disabledIds")
            .and_then(Value::as_array)?
            .iter()
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect(),
    )
}

async fn sync_marketplace_plugins(state: Rc<RefCell<FrontendState>>) {
    let already_syncing = MARKETPLACE_SYNC_IN_FLIGHT.with(|slot| {
        if *slot.borrow() {
            true
        } else {
            *slot.borrow_mut() = true;
            false
        }
    });
    if already_syncing {
        return;
    }
    if let Some(current_disabled) = fetch_disabled_builtin_ids().await {
        let mut borrowed = state.borrow_mut();
        if let Some(initial) = borrowed.initial_disabled_builtin_ids.as_ref() {
            if *initial != current_disabled {
                borrowed.plugin_needs_reload = true;
                render_reload_toast(&borrowed);
            }
        } else {
            borrowed.initial_disabled_builtin_ids = Some(current_disabled);
        }
        drop(borrowed);
    }
    let Ok(value) = fetch_json("/api/marketplace/load").await else {
        MARKETPLACE_SYNC_IN_FLIGHT.with(|slot| *slot.borrow_mut() = false);
        return;
    };
    let manifests = value
        .get("manifests")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut loaded_any = false;
    let approved_unverified = local_storage_string_set("wwv_approved_unverified_plugins");
    let denied_unverified = local_storage_string_set("wwv_denied_unverified_plugins");
    let mut new_pending = Vec::new();
    for manifest_value in manifests {
        let Ok(summary) = serde_json::from_value::<ManifestSummary>(manifest_value.clone()) else {
            continue;
        };
        if summary.trust.as_deref() == Some("unverified")
            && !approved_unverified.contains(&summary.id)
        {
            if !denied_unverified.contains(&summary.id) {
                new_pending.push(manifest_value.clone());
            }
            continue;
        }
        if dynamic_plugin_disabled(&summary.id)
            || state.borrow().dynamic_plugins.contains_key(&summary.id)
        {
            continue;
        }
        let manifest_js = manifest_value
            .serialize(&serde_wasm_bindgen::Serializer::json_compatible())
            .unwrap_or(JsValue::NULL);
        let promise = load_plugin(manifest_js);
        let meta = match wasm_bindgen_futures::JsFuture::from(promise).await {
            Ok(value) => js_to_json(value).unwrap_or(Value::Null),
            Err(error) => {
                warn(&format!(
                    "marketplace plugin {} failed to load: {}",
                    summary.id,
                    js_error_message(error)
                ));
                continue;
            }
        };
        let plugin_id = meta
            .get("id")
            .and_then(Value::as_str)
            .unwrap_or(&summary.id)
            .to_owned();
        let interval_ms = meta
            .get("pollingInterval")
            .and_then(Value::as_u64)
            .unwrap_or(30_000)
            .clamp(1_000, 3_600_000) as u32;
        let stream_url = meta
            .get("streamUrl")
            .and_then(Value::as_str)
            .filter(|value| !value.is_empty())
            .map(str::to_owned);
        let api_base_path = meta
            .get("apiBasePath")
            .and_then(Value::as_str)
            .filter(|value| !value.is_empty())
            .map(str::to_owned);
        let availability_enabled = meta
            .get("availabilityEnabled")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let definitions = serde_wasm_bindgen::from_value::<Vec<FilterDefinition>>(
            plugin_filter_definitions(&plugin_id),
        )
        .unwrap_or_default();
        let alert_definitions = serde_wasm_bindgen::from_value::<Vec<AlertFieldDefinition>>(
            plugin_alert_definitions(&plugin_id),
        )
        .unwrap_or_default();
        let disable_default_rendering = js_to_json(plugin_layer_config(&plugin_id))
            .and_then(|config| {
                config
                    .get("disableDefaultRendering")
                    .and_then(Value::as_bool)
            })
            .unwrap_or(false);
        {
            let mut borrowed = state.borrow_mut();
            borrowed.dynamic_plugins.insert(
                plugin_id.clone(),
                DynamicPluginMeta {
                    polling_interval_ms: interval_ms,
                    stream_url,
                    api_base_path,
                    availability_enabled,
                    subscribed_stream_url: None,
                    disable_default_rendering,
                },
            );
            borrowed.store.init_layer(&plugin_id, false);
            borrowed
                .layer_names
                .insert(plugin_id.clone(), summary.name.clone());
            if let Some(rendering) = summary.rendering.clone() {
                borrowed
                    .layer_renderings
                    .insert(plugin_id.clone(), rendering);
            }
            if !definitions.is_empty() {
                borrowed
                    .filter_definitions
                    .insert(plugin_id.clone(), definitions);
            }
            if !alert_definitions.is_empty() {
                borrowed
                    .alert_definitions
                    .insert(plugin_id.clone(), alert_definitions);
                borrowed.alert_ui_revision += 1;
            }
            borrowed
                .store
                .data_config
                .polling_intervals
                .entry(plugin_id.clone())
                .or_insert(interval_ms as u64);
            borrowed
                .catalog_manifests
                .insert(plugin_id.clone(), summary.clone());
        }
        let scheduled_interval_ms = state
            .borrow()
            .dynamic_plugins
            .get(&plugin_id)
            .map(|meta| meta.polling_interval_ms)
            .unwrap_or(interval_ms);
        begin_dynamic_plugin_fetch(state.clone(), plugin_id, scheduled_interval_ms);
        loaded_any = true;
    }
    if !new_pending.is_empty() {
        let mut borrowed = state.borrow_mut();
        let existing = borrowed
            .pending_unverified_plugins
            .iter()
            .filter_map(|manifest| {
                manifest
                    .get("id")
                    .and_then(Value::as_str)
                    .map(str::to_owned)
            })
            .collect::<BTreeSet<_>>();
        for manifest in new_pending {
            let Some(id) = manifest
                .get("id")
                .and_then(Value::as_str)
                .map(str::to_owned)
            else {
                continue;
            };
            if existing.contains(&id) {
                continue;
            }
            borrowed.unverified_selected.insert(id);
            borrowed.pending_unverified_plugins.push(manifest);
        }
        drop(borrowed);
        render_unverified_dialog(&state.borrow());
    }
    if loaded_any {
        publish_state_catalog(state.clone()).await;
        sync(&state);
        render_bottom_panel(&state.borrow());
    }
    MARKETPLACE_SYNC_IN_FLIGHT.with(|slot| *slot.borrow_mut() = false);
}

fn wire_marketplace_focus_sync(state: &Rc<RefCell<FrontendState>>) {
    let Some(window) = web_sys::window() else {
        return;
    };
    let focus_state = state.clone();
    let onfocus = Closure::<dyn FnMut()>::new(move || {
        let now = js_sys::Date::now();
        let should_sync = MARKETPLACE_LAST_SYNC_MS.with(|last| {
            if now - last.get() < 1_500.0 {
                false
            } else {
                last.set(now);
                true
            }
        });
        if !should_sync {
            return;
        }
        let next_state = focus_state.clone();
        spawn_local(async move { sync_marketplace_plugins(next_state).await });
    });
    let _ = window.add_event_listener_with_callback("focus", onfocus.as_ref().unchecked_ref());
    onfocus.forget();
}

fn wire_sidebar_resizer(
    handle_id: &str,
    panel_id: &str,
    css_var: &str,
    direction: &str,
    initial_width: f64,
    min_width: f64,
    max_width: f64,
) {
    if let Some(root) = document().document_element() {
        root.dyn_ref::<web_sys::HtmlElement>().map(|element| {
            element
                .style()
                .set_property(css_var, &format!("{initial_width}px"))
                .ok()
        });
    }
    let Some(handle) = document()
        .get_element_by_id(handle_id)
        .and_then(|element| element.dyn_into::<web_sys::HtmlElement>().ok())
    else {
        return;
    };
    let resizing = Rc::new(Cell::new(false));
    let down_resizing = resizing.clone();
    let ondown =
        Closure::<dyn FnMut(web_sys::MouseEvent)>::new(move |event: web_sys::MouseEvent| {
            event.prevent_default();
            down_resizing.set(true);
            if let Some(body) = document().body() {
                body.style().set_property("cursor", "col-resize").ok();
                body.style().set_property("user-select", "none").ok();
                body.class_list().add_1("is-resizing-sidebar").ok();
            }
        });
    handle.set_onmousedown(Some(ondown.as_ref().unchecked_ref()));
    ondown.forget();

    let Some(window) = web_sys::window() else {
        return;
    };
    let move_resizing = resizing.clone();
    let panel_id = panel_id.to_owned();
    let css_var = css_var.to_owned();
    let direction = direction.to_owned();
    let onmove =
        Closure::<dyn FnMut(web_sys::MouseEvent)>::new(move |event: web_sys::MouseEvent| {
            if !move_resizing.get() {
                return;
            }
            let viewport = web_sys::window()
                .and_then(|window| window.inner_width().ok())
                .and_then(|value| value.as_f64())
                .unwrap_or(1024.0);
            let raw_width = if direction == "left" {
                f64::from(event.client_x())
            } else {
                viewport - f64::from(event.client_x())
            };
            let width = raw_width.clamp(min_width, max_width);
            if let Some(panel) = document()
                .get_element_by_id(&panel_id)
                .and_then(|element| element.dyn_into::<web_sys::HtmlElement>().ok())
            {
                panel
                    .style()
                    .set_property("width", &format!("{width}px"))
                    .ok();
            }
            if let Some(root) = document().document_element() {
                root.dyn_ref::<web_sys::HtmlElement>().map(|element| {
                    element
                        .style()
                        .set_property(&css_var, &format!("{width}px"))
                        .ok()
                });
            }
        });
    window
        .add_event_listener_with_callback("mousemove", onmove.as_ref().unchecked_ref())
        .ok();
    onmove.forget();

    let up_resizing = resizing.clone();
    let onup = Closure::<dyn FnMut()>::new(move || {
        if !up_resizing.replace(false) {
            return;
        }
        if let Some(body) = document().body() {
            body.style().set_property("cursor", "default").ok();
            body.style().set_property("user-select", "auto").ok();
            body.class_list().remove_1("is-resizing-sidebar").ok();
        }
    });
    window
        .add_event_listener_with_callback("mouseup", onup.as_ref().unchecked_ref())
        .ok();
    onup.forget();
}

fn apply_current_map_config(map_config: &state::MapConfig) {
    if let Ok(config) = map_config.serialize(&serde_wasm_bindgen::Serializer::json_compatible()) {
        apply_map_config_js(config);
    }
}

fn percent_encode(value: &str) -> String {
    let mut output = String::new();
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            output.push(char::from(byte));
        } else {
            output.push_str(&format!("%{byte:02X}"));
        }
    }
    output
}

fn percent_decode(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut output = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' && index + 2 < bytes.len() {
            if let Ok(hex) = u8::from_str_radix(&value[index + 1..index + 3], 16) {
                output.push(hex);
                index += 3;
                continue;
            }
        }
        output.push(bytes[index]);
        index += 1;
    }
    String::from_utf8_lossy(&output).into_owned()
}

fn read_cookie(name: &str) -> Option<String> {
    let prefix = format!("{name}=");
    document()
        .unchecked_into::<web_sys::HtmlDocument>()
        .cookie()
        .ok()?
        .split(';')
        .map(str::trim)
        .find_map(|entry| entry.strip_prefix(&prefix).map(str::to_owned))
}

fn persist_map_config(config: &state::MapConfig) {
    if let Some(storage) = web_sys::window().unwrap().local_storage().ok().flatten() {
        let _ = storage.set_item("wwv_map_layer", &config.base_layer_id);
    }
    let graphics = json!({
        "resolutionScale": config.resolution_scale,
        "antiAliasing": config.anti_aliasing,
        "maxScreenSpaceError": config.max_screen_space_error,
        "shadowsEnabled": config.shadows_enabled,
        "enableLighting": config.enable_lighting,
        "showFps": config.show_fps,
        "showOsmBuildings": config.show_osm_buildings,
        "weatherOverlay": config.weather_overlay,
    });
    let _ = document()
        .unchecked_into::<web_sys::HtmlDocument>()
        .set_cookie(&format!(
            "wwv_graphics={}; path=/; max-age=31536000",
            percent_encode(&graphics.to_string())
        ));
}

fn public_google_maps_key() -> Option<String> {
    let window = web_sys::window()?;
    let config =
        js_sys::Reflect::get(&window, &JsValue::from_str("WWV_GOOGLE_MAPS_CONFIG")).ok()?;
    js_sys::Reflect::get(&config, &JsValue::from_str("key"))
        .ok()
        .and_then(|value| value.as_string())
}

fn load_persisted_map_config(state: &mut FrontendState) {
    let mut stored_layer = None;
    if let Some(storage) = web_sys::window().unwrap().local_storage().ok().flatten() {
        if let Ok(Some(layer)) = storage.get_item("wwv_map_layer") {
            if !layer.is_empty() {
                stored_layer = Some(layer);
            }
        }
    }
    state.store.map_config.base_layer_id = state::resolve_default_base_layer_id(
        stored_layer.as_deref(),
        public_google_maps_key().as_deref(),
    );
    let Some(cookie) = read_cookie("wwv_graphics") else {
        return;
    };
    let Ok(value) = serde_json::from_str::<Value>(&percent_decode(&cookie)) else {
        return;
    };
    let config = &mut state.store.map_config;
    if let Some(v) = value.get("resolutionScale").and_then(Value::as_f64) {
        config.resolution_scale = v;
    }
    if let Some(v) = value.get("antiAliasing").and_then(Value::as_str) {
        config.anti_aliasing = v.to_owned();
    }
    if let Some(v) = value.get("maxScreenSpaceError").and_then(Value::as_u64) {
        config.max_screen_space_error = v as u32;
    }
    if let Some(v) = value.get("shadowsEnabled").and_then(Value::as_bool) {
        config.shadows_enabled = v;
    }
    if let Some(v) = value.get("enableLighting").and_then(Value::as_bool) {
        config.enable_lighting = v;
    }
    if let Some(v) = value.get("showFps").and_then(Value::as_bool) {
        config.show_fps = v;
    }
    if let Some(v) = value.get("showOsmBuildings").and_then(Value::as_bool) {
        config.show_osm_buildings = v;
    }
    if value.get("weatherOverlay").is_some() {
        config.weather_overlay = value
            .get("weatherOverlay")
            .and_then(Value::as_str)
            .filter(|v| !v.is_empty())
            .map(str::to_owned);
    }
}

fn update_map_config_with(
    state: &Rc<RefCell<FrontendState>>,
    update: impl FnOnce(&mut state::MapConfig),
) {
    {
        let mut borrowed = state.borrow_mut();
        update(&mut borrowed.store.map_config);
        persist_map_config(&borrowed.store.map_config);
    }
    let map_config = state.borrow().store.map_config.clone();
    apply_current_map_config(&map_config);
    refresh_map_config_ui(&state.borrow());
}

fn selector_elements(selector: &str) -> Vec<web_sys::Element> {
    let Ok(nodes) = document().query_selector_all(selector) else {
        return Vec::new();
    };
    let mut output = Vec::new();
    for index in 0..nodes.length() {
        if let Some(node) = nodes.item(index) {
            if let Ok(element) = node.dyn_into::<web_sys::Element>() {
                output.push(element);
            }
        }
    }
    output
}

fn select_element(id: &str) -> Option<web_sys::HtmlSelectElement> {
    document()
        .get_element_by_id(id)
        .and_then(|e| e.dyn_into::<web_sys::HtmlSelectElement>().ok())
}

fn refresh_map_config_ui(state: &FrontendState) {
    let config = &state.store.map_config;
    for element in selector_elements("[data-scene-mode]") {
        let selected = element
            .get_attribute("data-scene-mode")
            .and_then(|v| v.parse::<u8>().ok())
            == Some(config.scene_mode);
        element
            .class_list()
            .toggle_with_force("mode-btn--active", selected)
            .ok();
    }
    let active_layer = config
        .fallback_layer_id
        .as_deref()
        .unwrap_or(&config.base_layer_id);
    for element in selector_elements("[data-imagery-layer]") {
        let Some(layer) = element.get_attribute("data-imagery-layer") else {
            continue;
        };
        let selected_base = layer == config.base_layer_id;
        let fallback = config.fallback_layer_id.as_deref() == Some(layer.as_str());
        element
            .class_list()
            .toggle_with_force(
                "imagery-item--active",
                active_layer == layer && config.fallback_layer_id.is_none(),
            )
            .ok();
        element
            .class_list()
            .toggle_with_force("imagery-item--fallback", fallback)
            .ok();
        element
            .class_list()
            .toggle_with_force(
                "imagery-item--failed",
                selected_base && config.fallback_layer_id.is_some(),
            )
            .ok();
    }
    if let Some(select) = select_element("gfxResolution") {
        select.set_value(&config.resolution_scale.to_string());
    }
    if let Some(select) = select_element("gfxAntiAliasing") {
        select.set_value(&config.anti_aliasing);
    }
    if let Some(input) = document()
        .get_element_by_id("gfxTileDetail")
        .and_then(|e| e.dyn_into::<web_sys::HtmlInputElement>().ok())
    {
        input.set_value(&config.max_screen_space_error.to_string());
    }
    if let Some(value) = document().get_element_by_id("gfxTileDetailValue") {
        value.set_text_content(Some(&config.max_screen_space_error.to_string()));
    }
    if let Some(select) = select_element("gfxWeather") {
        select.set_value(config.weather_overlay.as_deref().unwrap_or(""));
    }
    for element in selector_elements("[data-gfx-toggle]") {
        let enabled = match element.get_attribute("data-gfx-toggle").as_deref() {
            Some("shadowsEnabled") => config.shadows_enabled,
            Some("enableLighting") => config.enable_lighting,
            Some("showOsmBuildings") => config.show_osm_buildings,
            Some("showFps") => config.show_fps,
            _ => false,
        };
        element
            .class_list()
            .toggle_with_force("gfx-toggle--on", enabled)
            .ok();
    }
}

fn set_sidebar_tab(tab: &str) {
    for (panel_id, button_id, name) in [
        ("layersTab", "tabLayers", "layers"),
        ("imageryTab", "tabImagery", "imagery"),
        ("favoritesTab", "tabFavorites", "favorites"),
        ("importTab", "tabImport", "import"),
        ("pluginsTab", "tabPlugins", "plugins"),
        ("keysTab", "tabKeys", "keys"),
    ] {
        let active = tab == name;
        if let Some(element) = document().get_element_by_id(panel_id) {
            element
                .class_list()
                .toggle_with_force("hidden", !active)
                .ok();
        }
        if let Some(element) = document().get_element_by_id(button_id) {
            element
                .class_list()
                .toggle_with_force("panel-tab--active", active)
                .ok();
        }
    }
}

const SERVICE_KEY_DEFINITIONS: [(&str, &str); 2] = [
    ("google_maps", "wwv_key_google_maps"),
    ("nasa_firms", "wwv_key_nasa_firms"),
];

fn local_storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}

fn service_key_input(service: &str) -> Option<web_sys::HtmlInputElement> {
    document()
        .get_element_by_id(&format!("key-{service}"))
        .and_then(|element| element.dyn_into::<web_sys::HtmlInputElement>().ok())
}

fn render_service_keys(state: &FrontendState) {
    for (service, _) in SERVICE_KEY_DEFINITIONS {
        let status = state
            .service_key_status
            .get(service)
            .map(String::as_str)
            .unwrap_or("idle");
        let error = state.service_key_errors.get(service);
        if let Some(element) = document()
            .query_selector(&format!("[data-key-status='{service}']"))
            .ok()
            .flatten()
        {
            let text = match status {
                "verifying" => "Verifying…".into(),
                "valid" => "Key verified ✓".into(),
                "invalid" => error.cloned().unwrap_or_else(|| "Invalid key".into()),
                _ => error.cloned().unwrap_or_default(),
            };
            element.set_text_content(Some(&text));
            element
                .class_list()
                .toggle_with_force("valid", status == "valid")
                .ok();
            element
                .class_list()
                .toggle_with_force("invalid", status == "invalid")
                .ok();
        }
        if let Some(input) = service_key_input(service) {
            let border = match status {
                "valid" => "1px solid rgba(34,197,94,.5)",
                "invalid" => "1px solid rgba(239,68,68,.5)",
                _ => "",
            };
            if !border.is_empty() {
                input.style().set_property("border", border).ok();
            } else {
                input.style().remove_property("border").ok();
            }
        }
    }
    if let Some(notice) = document().get_element_by_id("keysReloadNotice") {
        notice
            .class_list()
            .toggle_with_force("hidden", !state.service_key_needs_reload)
            .ok();
    }
}

fn verify_service_key(state: Rc<RefCell<FrontendState>>, service: String) {
    let Some(input) = service_key_input(&service) else {
        return;
    };
    let key = input.value();
    if key.len() < 20 {
        return;
    }
    {
        let mut borrowed = state.borrow_mut();
        borrowed
            .service_key_status
            .insert(service.clone(), "verifying".into());
        borrowed.service_key_errors.remove(&service);
        render_service_keys(&borrowed);
    }
    spawn_local(async move {
        let result = post_json(
            "/api/keys/verify",
            serde_json::json!({"service":service,"key":key}),
        )
        .await;
        let mut borrowed = state.borrow_mut();
        match result {
            Ok(value) if value.get("valid").and_then(Value::as_bool) == Some(true) => {
                borrowed
                    .service_key_status
                    .insert(service.clone(), "valid".into());
                borrowed.service_key_errors.remove(&service);
                if service == "google_maps" {
                    borrowed.service_key_needs_reload = true;
                }
            }
            Ok(value) => {
                borrowed
                    .service_key_status
                    .insert(service.clone(), "invalid".into());
                borrowed.service_key_errors.insert(
                    service.clone(),
                    value
                        .get("error")
                        .and_then(Value::as_str)
                        .unwrap_or("Invalid key")
                        .into(),
                );
            }
            Err(error) => {
                borrowed
                    .service_key_status
                    .insert(service.clone(), "invalid".into());
                borrowed.service_key_errors.insert(service.clone(), error);
            }
        }
        render_service_keys(&borrowed);
    });
}

fn schedule_service_key_verify(state: Rc<RefCell<FrontendState>>, service: String) {
    let generation = {
        let mut borrowed = state.borrow_mut();
        let generation = borrowed
            .service_key_generation
            .get(&service)
            .copied()
            .unwrap_or(0)
            + 1;
        borrowed
            .service_key_generation
            .insert(service.clone(), generation);
        generation
    };
    let closure = Closure::<dyn FnMut()>::once(move || {
        let current = state
            .borrow()
            .service_key_generation
            .get(&service)
            .copied()
            .unwrap_or(0);
        if current == generation {
            verify_service_key(state, service);
        }
    });
    let _ = web_sys::window()
        .expect("window")
        .set_timeout_with_callback_and_timeout_and_arguments_0(
            closure.as_ref().unchecked_ref(),
            800,
        );
    closure.forget();
}

fn personal_key_date(value: Option<&Value>) -> String {
    value
        .and_then(Value::as_str)
        .and_then(|raw| chrono::DateTime::parse_from_rfc3339(raw).ok())
        .map(|date| date.format("%b %d, %Y").to_string())
        .unwrap_or_else(|| "unknown".into())
}

fn personal_key_last_used(value: Option<&Value>) -> String {
    let Some(raw) = value.and_then(Value::as_str) else {
        return "Never used".into();
    };
    let Ok(date) = chrono::DateTime::parse_from_rfc3339(raw) else {
        return "Never used".into();
    };
    let days = (chrono::Utc::now() - date.with_timezone(&chrono::Utc)).num_days();
    if days <= 0 {
        "Last used today".into()
    } else if days == 1 {
        "Last used 1 day ago".into()
    } else {
        format!("Last used {days} days ago")
    }
}

fn copy_text_to_clipboard(text: &str) {
    let encoded = serde_json::to_string(text).unwrap_or_else(|_| "\"\"".into());
    let _ = js_sys::eval(&format!(
        "navigator.clipboard&&navigator.clipboard.writeText({encoded})"
    ));
}

fn agent_connect_values(token: &str) -> (String, String, String, String) {
    let origin = web_sys::window()
        .and_then(|window| window.location().origin().ok())
        .unwrap_or_else(|| "http://localhost".into());
    let endpoint = format!("{origin}/api/mcp");
    let mcp = serde_json::json!({"mcpServers":{"worldwideview":{"url":endpoint,"headers":{"Authorization":format!("Bearer {token}")}}}});
    let mcp_json = serde_json::to_string_pretty(&mcp).unwrap_or_default();
    let authorization = format!("Bearer {token}");
    let tools = [
        ("search_entities", "find entities across active plugin data"),
        ("get_entity_details", "inspect one entity in detail"),
        (
            "list_available_plugins",
            "list streaming plugins and current counts",
        ),
        (
            "query_plugin_data",
            "query plugin entities by filters or bbox",
        ),
        ("geocode_location", "geocode a place through Nominatim"),
        ("fly_to", "move the camera to coordinates or a bounding box"),
        ("pan_globe", "pan the globe camera"),
        ("zoom_globe", "zoom the globe camera"),
        ("set_camera", "set exact camera position"),
        ("toggle_layer", "enable or disable a layer"),
        ("set_filter", "apply a plugin filter"),
        ("clear_filters", "clear filters"),
        ("get_plugin_filters", "inspect available plugin filters"),
        ("investigate_area", "geocode and investigate a target area"),
        ("find_nearby_entities", "find entities near coordinates"),
        ("get_globe_context", "inspect active globe context"),
    ];
    let mut brief = format!("WorldWideView MCP -- agent setup brief\nEdition: local\n\nEndpoint: {endpoint}\n\nAuth: every request carries the header \"Authorization: Bearer <your token>\"; the token never goes in the URL. The token appears exactly once in this brief -- already filled in below -- and never becomes part of a URL.\n\nClaude Desktop and Cursor read this \"mcpServers\" object:\n{mcp_json}\n\nOne-line connection check:\ncurl -sS {endpoint} -H \"Authorization: Bearer <TOKEN>\" -H \"Content-Type: application/json\" -H \"Accept: application/json, text/event-stream\" -d '{{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"tools/list\"}}'\n\nTools this instance exposes ({}):\n", tools.len());
    for (name, summary) in tools {
        brief.push_str(&format!("  {name} -- {summary}\n"));
    }
    brief.push_str("\nPlugin tools appear alongside these as \"<pluginId>__<toolName>\" once a browser tab has loaded that plugin; re-call tools/list for the current set.\nLocal edition: the app must be running for any tool to answer, and command tools need a signed-in globe tab.");
    (endpoint, mcp_json, authorization, brief)
}

fn render_personal_api_keys(state: &FrontendState) {
    if let Some(list) = document().get_element_by_id("personalApiKeysList") {
        let html = if state.personal_api_keys_loading {
            r#"<div class="keys-help">Loading…</div>"#.to_owned()
        } else if state.personal_api_keys.is_empty() && state.personal_api_key_error.is_empty() {
            r#"<div class="keys-help">No API keys yet<br/>Generate a key to authenticate API and MCP requests.</div>"#.to_owned()
        } else {
            state.personal_api_keys.iter().map(|key|{
                let id=escape_html(key.get("id").and_then(Value::as_str).unwrap_or(""));
                let name=escape_html(key.get("name").and_then(Value::as_str).unwrap_or("API Key"));
                let created=personal_key_date(key.get("createdAt"));
                let used=personal_key_last_used(key.get("lastUsedAt"));
                if state.personal_key_revoke_confirm.as_deref()==Some(id.as_str()) {
                    format!(r#"<div class="personal-key-row"><div><strong>{name}</strong><small>Created {created} · {used}</small></div><div><button type="button" class="danger" data-personal-revoke-confirm="{id}">Revoke?</button><button type="button" data-personal-revoke-cancel="1">Cancel</button></div></div>"#)
                } else {
                    format!(r#"<div class="personal-key-row"><div><strong>{name}</strong><small>Created {created} · {used}</small></div><button type="button" title="Revoke key" aria-label="Revoke key" data-personal-revoke="{id}">🗑</button></div>"#)
                }
            }).collect::<String>()
        };
        list.set_inner_html(&html);
    }
    if let Some(error) = document().get_element_by_id("personalApiKeyError") {
        error.set_text_content(Some(&state.personal_api_key_error));
    }
    if let Some(reveal) = document().get_element_by_id("personalApiKeyReveal") {
        reveal
            .class_list()
            .toggle_with_force("hidden", state.personal_api_key_token.is_none())
            .ok();
    }
    let display_token = state
        .personal_api_key_token
        .clone()
        .unwrap_or_else(|| "wwv_<prefix>.<secret>".into());
    if let Some(input) = document()
        .get_element_by_id("personalApiKeyToken")
        .and_then(|e| e.dyn_into::<web_sys::HtmlInputElement>().ok())
    {
        input.set_value(state.personal_api_key_token.as_deref().unwrap_or(""));
    }
    let (endpoint, mcp_json, authorization, brief) = agent_connect_values(&display_token);
    if let Some(input) = document()
        .get_element_by_id("connectEndpoint")
        .and_then(|e| e.dyn_into::<web_sys::HtmlInputElement>().ok())
    {
        input.set_value(&endpoint);
    }
    if let Some(input) = document()
        .get_element_by_id("connectAuthorization")
        .and_then(|e| e.dyn_into::<web_sys::HtmlInputElement>().ok())
    {
        input.set_value(&authorization);
    }
    if let Some(input) = document()
        .get_element_by_id("connectMcpJson")
        .and_then(|e| e.dyn_into::<web_sys::HtmlTextAreaElement>().ok())
    {
        input.set_value(&mcp_json);
    }
    if let Some(input) = document()
        .get_element_by_id("connectAgentBrief")
        .and_then(|e| e.dyn_into::<web_sys::HtmlTextAreaElement>().ok())
    {
        input.set_value(&brief);
    }
    if let Some(button) = document().get_element_by_id("personalApiKeyCopy") {
        button.set_text_content(Some(if state.personal_api_key_copied {
            "Copied!"
        } else {
            "Copy"
        }));
    }
    if let Some(button) = document()
        .get_element_by_id("personalApiKeyGenerate")
        .and_then(|e| e.dyn_into::<web_sys::HtmlButtonElement>().ok())
    {
        button.set_disabled(state.personal_api_keys.len() >= 3);
    }
}

fn load_personal_api_keys(state: Rc<RefCell<FrontendState>>) {
    {
        let mut borrowed = state.borrow_mut();
        borrowed.personal_api_keys_loading = true;
        borrowed.personal_api_key_error.clear();
        render_personal_api_keys(&borrowed);
    }
    spawn_local(async move {
        let result = fetch_json("/api/api-keys").await;
        let mut borrowed = state.borrow_mut();
        borrowed.personal_api_keys_loading = false;
        match result {
            Ok(value) => {
                borrowed.personal_api_keys = value
                    .get("keys")
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default();
                borrowed.personal_api_key_error.clear();
            }
            Err(_) => {
                borrowed.personal_api_key_error =
                    "Could not load keys. Try closing and reopening this panel.".into();
            }
        }
        render_personal_api_keys(&borrowed);
    });
}

fn wire_personal_api_keys(state: &Rc<RefCell<FrontendState>>) {
    load_personal_api_keys(state.clone());
    if let Some(button) = document()
        .get_element_by_id("personalApiKeyGenerate")
        .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok())
    {
        let generate_state = state.clone();
        let onclick = Closure::<dyn FnMut()>::new(move || {
            if generate_state.borrow().personal_api_keys.len() >= 3 {
                return;
            }
            let name = document()
                .get_element_by_id("personalApiKeyName")
                .and_then(|e| e.dyn_into::<web_sys::HtmlInputElement>().ok())
                .map(|input| input.value())
                .unwrap_or_default();
            let async_state = generate_state.clone();
            spawn_local(async move {
                let result =
                    post_json("/api/api-keys", serde_json::json!({"name":name.trim()})).await;
                let mut borrowed = async_state.borrow_mut();
                match result {
                    Ok(value) => {
                        if let Some(key) = value.get("key") {
                            borrowed.personal_api_keys.insert(0, key.clone());
                            borrowed.personal_api_key_token = key
                                .get("fullToken")
                                .and_then(Value::as_str)
                                .map(str::to_owned);
                            borrowed.personal_api_key_error.clear();
                            if let Some(input) = document()
                                .get_element_by_id("personalApiKeyName")
                                .and_then(|e| e.dyn_into::<web_sys::HtmlInputElement>().ok())
                            {
                                input.set_value("");
                            }
                        }
                    }
                    Err(error) => {
                        borrowed.personal_api_key_error = if error.contains("max") {
                            "Maximum of 3 keys reached".into()
                        } else {
                            "Failed to generate key. Please try again.".into()
                        };
                    }
                }
                render_personal_api_keys(&borrowed);
            });
        });
        button.set_onclick(Some(onclick.as_ref().unchecked_ref()));
        onclick.forget();
    }
    if let Some(list) = document().get_element_by_id("personalApiKeysList") {
        let click_state = state.clone();
        let onclick =
            Closure::<dyn FnMut(web_sys::MouseEvent)>::new(move |event: web_sys::MouseEvent| {
                let Some(target) = event.target() else { return };
                let Ok(element) = target.dyn_into::<web_sys::Element>() else {
                    return;
                };
                if let Ok(Some(button)) = element.closest("[data-personal-revoke]") {
                    if let Some(id) = button.get_attribute("data-personal-revoke") {
                        let mut borrowed = click_state.borrow_mut();
                        borrowed.personal_key_revoke_confirm = Some(id);
                        render_personal_api_keys(&borrowed);
                    }
                    return;
                }
                if element
                    .closest("[data-personal-revoke-cancel]")
                    .ok()
                    .flatten()
                    .is_some()
                {
                    let mut borrowed = click_state.borrow_mut();
                    borrowed.personal_key_revoke_confirm = None;
                    render_personal_api_keys(&borrowed);
                    return;
                }
                if let Ok(Some(button)) = element.closest("[data-personal-revoke-confirm]") {
                    if let Some(id) = button.get_attribute("data-personal-revoke-confirm") {
                        let async_state = click_state.clone();
                        spawn_local(async move {
                            let result = delete_json(&format!("/api/api-keys/{id}")).await;
                            let mut borrowed = async_state.borrow_mut();
                            if result.is_ok() {
                                borrowed.personal_api_keys.retain(|key| {
                                    key.get("id").and_then(Value::as_str) != Some(id.as_str())
                                });
                            }
                            borrowed.personal_key_revoke_confirm = None;
                            render_personal_api_keys(&borrowed);
                        });
                    }
                }
            });
        let _ = list.add_event_listener_with_callback("click", onclick.as_ref().unchecked_ref());
        onclick.forget();
    }
    if let Some(button) = document()
        .get_element_by_id("personalApiKeyCopy")
        .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok())
    {
        let copy_state = state.clone();
        let onclick = Closure::<dyn FnMut()>::new(move || {
            let token = copy_state.borrow().personal_api_key_token.clone();
            if let Some(token) = token {
                copy_text_to_clipboard(&token);
                let mut borrowed = copy_state.borrow_mut();
                borrowed.personal_api_key_copied = true;
                render_personal_api_keys(&borrowed);
            }
        });
        button.set_onclick(Some(onclick.as_ref().unchecked_ref()));
        onclick.forget();
    }
    if let Some(button) = document()
        .get_element_by_id("personalApiKeyDone")
        .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok())
    {
        let done_state = state.clone();
        let onclick = Closure::<dyn FnMut()>::new(move || {
            let mut borrowed = done_state.borrow_mut();
            borrowed.personal_api_key_token = None;
            borrowed.personal_api_key_copied = false;
            render_personal_api_keys(&borrowed);
        });
        button.set_onclick(Some(onclick.as_ref().unchecked_ref()));
        onclick.forget();
    }
    if let Some(tab) = document().get_element_by_id("keysTab") {
        let copy_state = state.clone();
        let onclick =
            Closure::<dyn FnMut(web_sys::MouseEvent)>::new(move |event: web_sys::MouseEvent| {
                let Some(target) = event.target() else { return };
                let Ok(element) = target.dyn_into::<web_sys::Element>() else {
                    return;
                };
                if let Ok(Some(button)) = element.closest("[data-copy-connect]") {
                    if let Some(id) = button.get_attribute("data-copy-connect") {
                        let text = document()
                            .get_element_by_id(&id)
                            .and_then(|e| e.dyn_into::<web_sys::HtmlInputElement>().ok())
                            .map(|input| input.value())
                            .or_else(|| {
                                document()
                                    .get_element_by_id(&id)
                                    .and_then(|e| e.dyn_into::<web_sys::HtmlTextAreaElement>().ok())
                                    .map(|input| input.value())
                            });
                        if let Some(text) = text {
                            copy_text_to_clipboard(&text);
                            button.set_text_content(Some("Copied!"));
                            let reset = button.clone();
                            let closure = Closure::<dyn FnMut()>::once(move || {
                                reset.set_text_content(Some("Copy"))
                            });
                            let _ = web_sys::window()
                                .expect("window")
                                .set_timeout_with_callback_and_timeout_and_arguments_0(
                                    closure.as_ref().unchecked_ref(),
                                    1500,
                                );
                            closure.forget();
                        }
                    }
                }
            });
        let _ = tab.add_event_listener_with_callback("click", onclick.as_ref().unchecked_ref());
        onclick.forget();
    }
    render_personal_api_keys(&state.borrow());
}

fn wire_service_keys(state: &Rc<RefCell<FrontendState>>) {
    if let Some(storage) = local_storage() {
        for (service, storage_key) in SERVICE_KEY_DEFINITIONS {
            if let Some(input) = service_key_input(service) {
                input.set_value(
                    &storage
                        .get_item(storage_key)
                        .ok()
                        .flatten()
                        .unwrap_or_default(),
                );
            }
        }
    }
    for (service, storage_key) in SERVICE_KEY_DEFINITIONS {
        if let Some(input) = service_key_input(service) {
            let input_state = state.clone();
            let service_name = service.to_owned();
            let storage_key = storage_key.to_owned();
            let oninput = Closure::<dyn FnMut()>::new(move || {
                let Some(input) = service_key_input(&service_name) else {
                    return;
                };
                let value = input.value();
                if let Some(storage) = local_storage() {
                    if value.is_empty() {
                        storage.remove_item(&storage_key).ok();
                    } else {
                        storage.set_item(&storage_key, &value).ok();
                    }
                }
                {
                    let mut borrowed = input_state.borrow_mut();
                    borrowed
                        .service_key_status
                        .insert(service_name.clone(), "idle".into());
                    borrowed.service_key_errors.remove(&service_name);
                    render_service_keys(&borrowed);
                }
                if value.len() >= 20 {
                    schedule_service_key_verify(input_state.clone(), service_name.clone());
                }
            });
            input.set_oninput(Some(oninput.as_ref().unchecked_ref()));
            oninput.forget();
            if input.value().len() >= 20 {
                verify_service_key(state.clone(), service.to_owned());
            }
        }
    }
    if let Some(panel) = document().get_element_by_id("keysTab") {
        let click_state = state.clone();
        let onclick =
            Closure::<dyn FnMut(web_sys::MouseEvent)>::new(move |event: web_sys::MouseEvent| {
                let Some(target) = event.target() else { return };
                let Ok(element) = target.dyn_into::<web_sys::Element>() else {
                    return;
                };
                if let Ok(Some(button)) = element.closest("[data-key-visible]") {
                    let Some(service) = button.get_attribute("data-key-visible") else {
                        return;
                    };
                    if let Some(input) = service_key_input(&service) {
                        let visible = input.type_() == "text";
                        input.set_type(if visible { "password" } else { "text" });
                        button.set_text_content(Some(if visible { "Show" } else { "Hide" }));
                    }
                    return;
                }
                if let Ok(Some(button)) = element.closest("[data-key-verify]") {
                    if let Some(service) = button.get_attribute("data-key-verify") {
                        verify_service_key(click_state.clone(), service);
                    }
                }
            });
        let _ = panel.add_event_listener_with_callback("click", onclick.as_ref().unchecked_ref());
        onclick.forget();
    }
    if let Some(button) = document()
        .get_element_by_id("keysClearAll")
        .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok())
    {
        let clear_state = state.clone();
        let onclick = Closure::<dyn FnMut()>::new(move || {
            if let Some(storage) = local_storage() {
                for (_, key) in SERVICE_KEY_DEFINITIONS {
                    storage.remove_item(key).ok();
                }
            }
            for (service, _) in SERVICE_KEY_DEFINITIONS {
                if let Some(input) = service_key_input(service) {
                    input.set_value("");
                }
            }
            let mut borrowed = clear_state.borrow_mut();
            borrowed.service_key_status.clear();
            borrowed.service_key_errors.clear();
            render_service_keys(&borrowed);
        });
        button.set_onclick(Some(onclick.as_ref().unchecked_ref()));
        onclick.forget();
    }
    if let Some(button) = document()
        .get_element_by_id("keysReloadButton")
        .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok())
    {
        let onclick = Closure::<dyn FnMut()>::new(move || {
            if let Some(window) = web_sys::window() {
                window.location().reload().ok();
            }
        });
        button.set_onclick(Some(onclick.as_ref().unchecked_ref()));
        onclick.forget();
    }
    render_service_keys(&state.borrow());
}

fn wire_imagery_panel(state: &Rc<RefCell<FrontendState>>) {
    for (id, tab) in [
        ("tabLayers", "layers"),
        ("tabImagery", "imagery"),
        ("tabFavorites", "favorites"),
        ("tabImport", "import"),
        ("tabPlugins", "plugins"),
        ("tabKeys", "keys"),
    ] {
        if let Some(button) = document().get_element_by_id(id) {
            let onclick = Closure::<dyn FnMut()>::new(move || set_sidebar_tab(tab));
            if let Some(element) = button.dyn_ref::<web_sys::HtmlElement>() {
                element.set_onclick(Some(onclick.as_ref().unchecked_ref()));
            }
            onclick.forget();
        }
    }
    for element in selector_elements("[data-scene-mode]") {
        let Some(mode) = element
            .get_attribute("data-scene-mode")
            .and_then(|v| v.parse::<u8>().ok())
        else {
            continue;
        };
        let click_state = state.clone();
        let onclick = Closure::<dyn FnMut()>::new(move || {
            update_map_config_with(&click_state, |config| config.scene_mode = mode);
        });
        if let Some(html) = element.dyn_ref::<web_sys::HtmlElement>() {
            html.set_onclick(Some(onclick.as_ref().unchecked_ref()));
        }
        onclick.forget();
    }
    for element in selector_elements("[data-imagery-layer]") {
        let Some(layer) = element.get_attribute("data-imagery-layer") else {
            continue;
        };
        let click_state = state.clone();
        let onclick = Closure::<dyn FnMut()>::new(move || {
            update_map_config_with(&click_state, |config| {
                config.base_layer_id = layer.clone();
                config.fallback_layer_id = None;
            });
        });
        if let Some(html) = element.dyn_ref::<web_sys::HtmlElement>() {
            html.set_onclick(Some(onclick.as_ref().unchecked_ref()));
        }
        onclick.forget();
    }
    for element in selector_elements("[data-gfx-toggle]") {
        let Some(key) = element.get_attribute("data-gfx-toggle") else {
            continue;
        };
        let click_state = state.clone();
        let onclick = Closure::<dyn FnMut()>::new(move || {
            update_map_config_with(&click_state, |config| match key.as_str() {
                "shadowsEnabled" => config.shadows_enabled = !config.shadows_enabled,
                "enableLighting" => config.enable_lighting = !config.enable_lighting,
                "showOsmBuildings" => config.show_osm_buildings = !config.show_osm_buildings,
                "showFps" => config.show_fps = !config.show_fps,
                _ => {}
            });
        });
        if let Some(html) = element.dyn_ref::<web_sys::HtmlElement>() {
            html.set_onclick(Some(onclick.as_ref().unchecked_ref()));
        }
        onclick.forget();
    }
    if let Some(select) = select_element("gfxResolution") {
        let change_state = state.clone();
        let select_ref = select.clone();
        let onchange = Closure::<dyn FnMut()>::new(move || {
            if let Ok(value) = select_ref.value().parse::<f64>() {
                update_map_config_with(&change_state, |config| config.resolution_scale = value);
            }
        });
        select.set_onchange(Some(onchange.as_ref().unchecked_ref()));
        onchange.forget();
    }
    if let Some(select) = select_element("gfxAntiAliasing") {
        let change_state = state.clone();
        let select_ref = select.clone();
        let onchange = Closure::<dyn FnMut()>::new(move || {
            let value = select_ref.value();
            update_map_config_with(&change_state, |config| config.anti_aliasing = value.clone());
        });
        select.set_onchange(Some(onchange.as_ref().unchecked_ref()));
        onchange.forget();
    }
    if let Some(input) = document()
        .get_element_by_id("gfxTileDetail")
        .and_then(|e| e.dyn_into::<web_sys::HtmlInputElement>().ok())
    {
        let change_state = state.clone();
        let input_ref = input.clone();
        let oninput = Closure::<dyn FnMut()>::new(move || {
            if let Ok(value) = input_ref.value().parse::<u32>() {
                update_map_config_with(&change_state, |config| {
                    config.max_screen_space_error = value
                });
            }
        });
        input.set_oninput(Some(oninput.as_ref().unchecked_ref()));
        oninput.forget();
    }
    if let Some(select) = select_element("gfxWeather") {
        let change_state = state.clone();
        let select_ref = select.clone();
        let onchange = Closure::<dyn FnMut()>::new(move || {
            let value = select_ref.value();
            update_map_config_with(&change_state, |config| {
                config.weather_overlay = (!value.is_empty()).then(|| value.clone());
            });
        });
        select.set_onchange(Some(onchange.as_ref().unchecked_ref()));
        onchange.forget();
    }
    if let Some(button) = document().get_element_by_id("gfxReset") {
        let click_state = state.clone();
        let onclick = Closure::<dyn FnMut()>::new(move || {
            update_map_config_with(&click_state, |config| {
                config.resolution_scale = 1.0;
                config.anti_aliasing = "fxaa".into();
                config.max_screen_space_error = 16;
                config.shadows_enabled = false;
                config.enable_lighting = false;
                config.show_fps = false;
                config.show_osm_buildings = true;
                config.weather_overlay = None;
            });
        });
        if let Some(element) = button.dyn_ref::<web_sys::HtmlElement>() {
            element.set_onclick(Some(onclick.as_ref().unchecked_ref()));
        }
        onclick.forget();
    }
}

#[wasm_bindgen(js_name = hoverEntity)]
pub fn hover_entity(key: String, x: f64, y: f64) {
    APP_STATE.with(|slot| {
        if let Some(state) = slot.borrow().as_ref() {
            {
                let mut borrowed = state.borrow_mut();
                if key.is_empty() {
                    borrowed.store.hovered_entity = None;
                    borrowed.store.hovered_screen_position = None;
                } else {
                    let entity = borrowed
                        .store
                        .entities_by_plugin
                        .values()
                        .flatten()
                        .find(|entity| FrontendState::key(entity) == key)
                        .cloned();
                    borrowed.store.hovered_entity = entity;
                    borrowed.store.hovered_screen_position = Some(state::ScreenPosition { x, y });
                }
            }
            render_hover_card(&state.borrow());
            let (selected_key, hovered_key) = {
                let borrowed = state.borrow();
                (
                    borrowed
                        .store
                        .selected_entity
                        .as_ref()
                        .map(FrontendState::key)
                        .unwrap_or_default(),
                    borrowed
                        .store
                        .hovered_entity
                        .as_ref()
                        .map(FrontendState::key)
                        .unwrap_or_default(),
                )
            };
            set_highlight(&selected_key, &hovered_key);
        }
    });
}

#[wasm_bindgen(js_name = setMapFallback)]
pub fn set_map_fallback(layer: String) {
    APP_STATE.with(|slot| {
        if let Some(state) = slot.borrow().as_ref() {
            update_map_config_with(state, |config| {
                config.fallback_layer_id = Some(layer.clone())
            });
        }
    });
}

#[wasm_bindgen(js_name = setMapBaseLayer)]
pub fn set_map_base_layer(layer: String) {
    APP_STATE.with(|slot| {
        if let Some(state) = slot.borrow().as_ref() {
            update_map_config_with(state, |config| {
                config.base_layer_id = layer.clone();
                config.fallback_layer_id = None;
            });
        }
    });
}

#[wasm_bindgen(js_name = setMapFallbackIfBaseLayer)]
pub fn set_map_fallback_if_base_layer(expected_base: String, fallback: String) {
    APP_STATE.with(|slot| {
        if let Some(state) = slot.borrow().as_ref() {
            if state.borrow().store.map_config.base_layer_id == expected_base {
                update_map_config_with(state, |config| {
                    config.fallback_layer_id = Some(fallback.clone())
                });
            }
        }
    });
}

fn form_input_value(id: &str) -> String {
    document()
        .get_element_by_id(id)
        .and_then(|element| element.dyn_into::<web_sys::HtmlInputElement>().ok())
        .map(|input| input.value())
        .unwrap_or_default()
}

fn render_geojson_import(state: &FrontendState) {
    if let Some(list) = document().get_element_by_id("importedLayerList") {
        if state.imported_layers.is_empty() {
            list.set_inner_html(r#"<div class="geojson-empty">No imported layers yet. Click "Import GeoJSON" to add one.</div>"#);
        } else {
            let html = state.imported_layers.iter().map(|layer| format!(
                r#"<div class="geojson-layer-item"><span class="geojson-layer-item__color" style="background-color:{}"></span><div class="geojson-layer-item__info"><div class="geojson-layer-item__name">{}</div><div class="geojson-layer-item__count">{} features</div></div><button class="geojson-layer-item__btn" data-remove-import="{}" type="button" title="Delete">×</button></div>"#,
                escape_html(&layer.color), escape_html(&layer.name), layer.feature_collection.features.len(), escape_html(&layer.id)
            )).collect::<String>();
            list.set_inner_html(&html);
        }
    }
    if let Some(error) = document().get_element_by_id("geojsonError") {
        if let Some(message) = &state.geojson_error {
            error.set_text_content(Some(message));
            error.class_list().remove_1("hidden").ok();
        } else {
            error.set_text_content(None);
            error.class_list().add_1("hidden").ok();
        }
    }
    if let Some(preview) = document().get_element_by_id("geojsonPreview") {
        if let Some(result) = &state.geojson_preview {
            preview.set_text_content(Some(&format!(
                "{} valid features · {} skipped · {}",
                result.collection.features.len(),
                result.skipped_count,
                result.geometry_types.join(", ")
            )));
            preview.class_list().remove_1("hidden").ok();
        } else {
            preview.class_list().add_1("hidden").ok();
        }
    }
    for (id, visible) in [("geojsonMetadata", state.geojson_preview.is_some())] {
        if let Some(element) = document().get_element_by_id(id) {
            element
                .class_list()
                .toggle_with_force("hidden", !visible)
                .ok();
        }
    }
    let method = if state.geojson_method.is_empty() {
        "file"
    } else {
        state.geojson_method.as_str()
    };
    for (id, active) in [
        ("geojsonMethodFile", method == "file"),
        ("geojsonMethodPaste", method == "paste"),
        ("geojsonMethodCustom", method == "custom"),
    ] {
        if let Some(button) = document().get_element_by_id(id) {
            button
                .class_list()
                .toggle_with_force("geojson-tab--active", active)
                .ok();
        }
    }
    for (id, visible) in [
        ("geojsonFilePane", method == "file"),
        ("geojsonTextPane", method != "file"),
    ] {
        if let Some(element) = document().get_element_by_id(id) {
            element
                .class_list()
                .toggle_with_force("hidden", !visible)
                .ok();
        }
    }
    if let Some(textarea) = document()
        .get_element_by_id("geojsonText")
        .and_then(|element| element.dyn_into::<web_sys::HtmlTextAreaElement>().ok())
    {
        textarea.set_placeholder(if method == "custom" {
            "Paste custom JSON array (with lat/lon fields)..."
        } else {
            "Paste GeoJSON here..."
        });
    }
    if let Some(button) = document().get_element_by_id("geojsonConfirm") {
        if let Ok(button) = button.dyn_into::<web_sys::HtmlButtonElement>() {
            button.set_disabled(state.geojson_preview.is_none());
        }
    }
}

fn close_geojson_modal(state: &Rc<RefCell<FrontendState>>) {
    {
        let mut borrowed = state.borrow_mut();
        borrowed.geojson_preview = None;
        borrowed.geojson_error = None;
    }
    if let Some(modal) = document().get_element_by_id("geojsonModal") {
        modal.class_list().add_1("hidden").ok();
    }
    render_geojson_import(&state.borrow());
}

fn parse_geojson_input(state: Rc<RefCell<FrontendState>>, raw: String) {
    {
        let mut borrowed = state.borrow_mut();
        match normalize_to_geojson(&raw) {
            Ok(result) => {
                borrowed.geojson_preview = Some(result);
                borrowed.geojson_error = None;
            }
            Err(error) => {
                borrowed.geojson_preview = None;
                borrowed.geojson_error = Some(error);
            }
        }
    }
    render_geojson_import(&state.borrow());
}

fn confirm_geojson_import(state: Rc<RefCell<FrontendState>>) {
    let Some(result) = state.borrow().geojson_preview.clone() else {
        return;
    };
    let now_ms = chrono::Utc::now().timestamp_millis();
    let layer_id = format!("geojson-{now_ms}");
    let name = {
        let raw = form_input_value("geojsonName");
        if raw.trim().is_empty() {
            "Untitled Layer".into()
        } else {
            raw.trim().to_owned()
        }
    };
    let description = form_input_value("geojsonDescription").trim().to_owned();
    let color = form_input_value("geojsonColor");
    let entities = features_to_entities(&result.collection.features, &layer_id);
    {
        let mut borrowed = state.borrow_mut();
        borrowed.imported_layers.push(ImportedLayer {
            id: layer_id.clone(),
            name: name.clone(),
            description,
            color: color.clone(),
            visible: true,
            feature_collection: result.collection,
        });
        borrowed.store.init_layer(&layer_id, true);
        borrowed.layer_names.insert(layer_id.clone(), name);
        borrowed.layer_renderings.insert(
            layer_id.clone(),
            RenderingConfig {
                entity_type: "point".into(),
                color: Some(color),
                icon: None,
                icon_color: None,
                icon_scale: None,
                size_field: None,
                label_field: None,
                model_url: None,
                min_zoom_level: None,
                cluster_enabled: true,
                cluster_distance: Some(40),
                max_entities: None,
            },
        );
        borrowed.store.entities_by_plugin.insert(layer_id, entities);
    }
    close_geojson_modal(&state);
    sync(&state);
}

fn process_geojson_file(state: Rc<RefCell<FrontendState>>, file: web_sys::File) {
    let name = file.name().replace(".geojson", "").replace(".json", "");
    if let Some(name_input) = document()
        .get_element_by_id("geojsonName")
        .and_then(|e| e.dyn_into::<web_sys::HtmlInputElement>().ok())
    {
        name_input.set_value(&name);
    }
    if let Ok(reader) = web_sys::FileReader::new() {
        let reader_clone = reader.clone();
        let parse_state = state.clone();
        let onload = Closure::<dyn FnMut()>::new(move || {
            if let Ok(result) = reader_clone.result() {
                if let Some(raw) = result.as_string() {
                    if let Some(textarea) = document()
                        .get_element_by_id("geojsonText")
                        .and_then(|e| e.dyn_into::<web_sys::HtmlTextAreaElement>().ok())
                    {
                        textarea.set_value(&raw);
                    }
                    parse_geojson_input(parse_state.clone(), raw);
                }
            }
        });
        reader.set_onload(Some(onload.as_ref().unchecked_ref()));
        onload.forget();
        let _ = reader.read_as_text(&file);
    }
}

fn wire_geojson_import(state: &Rc<RefCell<FrontendState>>) {
    if let Some(button) = document()
        .get_element_by_id("openGeojsonImport")
        .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok())
    {
        let open_state = state.clone();
        let onclick = Closure::<dyn FnMut()>::new(move || {
            if let Some(modal) = document().get_element_by_id("geojsonModal") {
                modal.class_list().remove_1("hidden").ok();
            }
            render_geojson_import(&open_state.borrow());
        });
        button.set_onclick(Some(onclick.as_ref().unchecked_ref()));
        onclick.forget();
    }
    for id in ["geojsonClose", "geojsonCancel"] {
        if let Some(element) = document()
            .get_element_by_id(id)
            .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok())
        {
            let close_state = state.clone();
            let onclick = Closure::<dyn FnMut()>::new(move || close_geojson_modal(&close_state));
            element.set_onclick(Some(onclick.as_ref().unchecked_ref()));
            onclick.forget();
        }
    }
    for (id, method) in [
        ("geojsonMethodFile", "file"),
        ("geojsonMethodPaste", "paste"),
        ("geojsonMethodCustom", "custom"),
    ] {
        if let Some(element) = document()
            .get_element_by_id(id)
            .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok())
        {
            let tab_state = state.clone();
            let onclick = Closure::<dyn FnMut()>::new(move || {
                let mut borrowed = tab_state.borrow_mut();
                borrowed.geojson_method = method.to_owned();
                borrowed.geojson_preview = None;
                borrowed.geojson_error = None;
                render_geojson_import(&borrowed);
            });
            element.set_onclick(Some(onclick.as_ref().unchecked_ref()));
            onclick.forget();
        }
    }
    if let Some(overlay) = document()
        .get_element_by_id("geojsonModal")
        .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok())
    {
        let overlay_state = state.clone();
        let onclick =
            Closure::<dyn FnMut(web_sys::MouseEvent)>::new(move |event: web_sys::MouseEvent| {
                let Some(target) = event
                    .target()
                    .and_then(|target| target.dyn_into::<web_sys::Element>().ok())
                else {
                    return;
                };
                if target.id() == "geojsonModal" {
                    close_geojson_modal(&overlay_state);
                }
            });
        overlay.set_onclick(Some(onclick.as_ref().unchecked_ref()));
        onclick.forget();
    }
    if let Some(dropzone) = document()
        .get_element_by_id("geojsonDropZone")
        .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok())
    {
        let click = Closure::<dyn FnMut()>::new(move || {
            if let Some(input) = document()
                .get_element_by_id("geojsonFile")
                .and_then(|e| e.dyn_into::<web_sys::HtmlInputElement>().ok())
            {
                input.click();
            }
        });
        dropzone.set_onclick(Some(click.as_ref().unchecked_ref()));
        click.forget();
        let keydown = Closure::<dyn FnMut(web_sys::KeyboardEvent)>::new(
            move |event: web_sys::KeyboardEvent| {
                if event.key() == "Enter" || event.key() == " " {
                    if let Some(input) = document()
                        .get_element_by_id("geojsonFile")
                        .and_then(|e| e.dyn_into::<web_sys::HtmlInputElement>().ok())
                    {
                        input.click();
                    }
                }
            },
        );
        dropzone.set_onkeydown(Some(keydown.as_ref().unchecked_ref()));
        keydown.forget();
        let dragover =
            Closure::<dyn FnMut(web_sys::DragEvent)>::new(move |event: web_sys::DragEvent| {
                event.prevent_default();
                if let Some(element) = document().get_element_by_id("geojsonDropZone") {
                    element.class_list().add_1("geojson-dropzone--active").ok();
                }
            });
        dropzone.set_ondragover(Some(dragover.as_ref().unchecked_ref()));
        dragover.forget();
        let dragleave =
            Closure::<dyn FnMut(web_sys::DragEvent)>::new(move |_event: web_sys::DragEvent| {
                if let Some(element) = document().get_element_by_id("geojsonDropZone") {
                    element
                        .class_list()
                        .remove_1("geojson-dropzone--active")
                        .ok();
                }
            });
        dropzone.set_ondragleave(Some(dragleave.as_ref().unchecked_ref()));
        dragleave.forget();
        let drop_state = state.clone();
        let drop =
            Closure::<dyn FnMut(web_sys::DragEvent)>::new(move |event: web_sys::DragEvent| {
                event.prevent_default();
                if let Some(element) = document().get_element_by_id("geojsonDropZone") {
                    element
                        .class_list()
                        .remove_1("geojson-dropzone--active")
                        .ok();
                }
                if let Some(file) = event
                    .data_transfer()
                    .and_then(|transfer| transfer.files())
                    .and_then(|files| files.item(0))
                {
                    process_geojson_file(drop_state.clone(), file);
                }
            });
        dropzone.set_ondrop(Some(drop.as_ref().unchecked_ref()));
        drop.forget();
    }
    if let Some(element) = document()
        .get_element_by_id("geojsonParse")
        .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok())
    {
        let parse_state = state.clone();
        let onclick = Closure::<dyn FnMut()>::new(move || {
            let raw = document()
                .get_element_by_id("geojsonText")
                .and_then(|element| element.dyn_into::<web_sys::HtmlTextAreaElement>().ok())
                .map(|textarea| textarea.value())
                .unwrap_or_default();
            parse_geojson_input(parse_state.clone(), raw);
        });
        element.set_onclick(Some(onclick.as_ref().unchecked_ref()));
        onclick.forget();
    }
    if let Some(element) = document()
        .get_element_by_id("geojsonConfirm")
        .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok())
    {
        let confirm_state = state.clone();
        let onclick =
            Closure::<dyn FnMut()>::new(move || confirm_geojson_import(confirm_state.clone()));
        element.set_onclick(Some(onclick.as_ref().unchecked_ref()));
        onclick.forget();
    }
    if let Some(list) = document().get_element_by_id("importedLayerList") {
        let list_state = state.clone();
        let onclick =
            Closure::<dyn FnMut(web_sys::MouseEvent)>::new(move |event: web_sys::MouseEvent| {
                let Some(target) = event.target() else { return };
                let Ok(element) = target.dyn_into::<web_sys::Element>() else {
                    return;
                };
                let Ok(Some(button)) = element.closest("[data-remove-import]") else {
                    return;
                };
                let Some(layer_id) = button.get_attribute("data-remove-import") else {
                    return;
                };
                {
                    let mut borrowed = list_state.borrow_mut();
                    borrowed
                        .imported_layers
                        .retain(|layer| layer.id != layer_id.as_str());
                    borrowed.store.remove_layer(&layer_id);
                    borrowed.store.entities_by_plugin.remove(&layer_id);
                    borrowed.layer_names.remove(&layer_id);
                    borrowed.layer_renderings.remove(&layer_id);
                }
                render_geojson_import(&list_state.borrow());
                sync(&list_state);
            });
        if let Some(element) = list.dyn_ref::<web_sys::HtmlElement>() {
            element.set_onclick(Some(onclick.as_ref().unchecked_ref()));
        }
        onclick.forget();
    }
    if let Some(input) = document()
        .get_element_by_id("geojsonFile")
        .and_then(|e| e.dyn_into::<web_sys::HtmlInputElement>().ok())
    {
        let file_state = state.clone();
        let onchange = Closure::<dyn FnMut()>::new(move || {
            let Some(input) = document()
                .get_element_by_id("geojsonFile")
                .and_then(|e| e.dyn_into::<web_sys::HtmlInputElement>().ok())
            else {
                return;
            };
            let Some(file) = input.files().and_then(|files| files.item(0)) else {
                return;
            };
            process_geojson_file(file_state.clone(), file);
        });
        input.set_onchange(Some(onchange.as_ref().unchecked_ref()));
        onchange.forget();
    }
}

fn wire_layer_search(state: &Rc<RefCell<FrontendState>>) {
    for (id, source_catalog) in [("layerSearch", false), ("sourceCatalogSearch", true)] {
        let Some(input) = document()
            .get_element_by_id(id)
            .and_then(|element| element.dyn_into::<web_sys::HtmlInputElement>().ok())
        else {
            continue;
        };
        let input_state = state.clone();
        let oninput = Closure::<dyn FnMut()>::new(move || {
            let Some(input) = document()
                .get_element_by_id(id)
                .and_then(|element| element.dyn_into::<web_sys::HtmlInputElement>().ok())
            else {
                return;
            };
            {
                let mut borrowed = input_state.borrow_mut();
                if source_catalog {
                    borrowed.source_catalog_search_query = input.value();
                } else {
                    borrowed.layer_search_query = input.value();
                }
            }
            if source_catalog {
                spawn_local(refresh_source_catalog_results(input_state.clone()));
            } else {
                sync(&input_state);
            }
        });
        input.set_oninput(Some(oninput.as_ref().unchecked_ref()));
        oninput.forget();
    }
}

fn render_favorites(state: &FrontendState) {
    let Some(list) = document().get_element_by_id("favoritesList") else {
        return;
    };
    if state.store.favorites.is_empty() {
        list.set_inner_html(r#"<div class="favorite-empty">No favorite items yet. Select an entity and click the star icon to add it here.</div>"#);
        return;
    }
    let mut accessible = String::new();
    let mut inaccessible = String::new();
    for favorite in &state.store.favorites {
        let entity_exists = state
            .store
            .entities_by_plugin
            .get(&favorite.plugin_id)
            .is_some_and(|entities| entities.iter().any(|entity| entity.id == favorite.id));
        let layer_enabled = state
            .store
            .layers
            .get(&favorite.plugin_id)
            .is_some_and(|layer| layer.enabled);
        let available = entity_exists && layer_enabled;
        let html = format!(
            r#"<div class="favorite-item{fav_class}" data-favorite-id="{id}" data-favorite-plugin="{plugin}"><span class="favorite-item__icon">◆</span><div class="favorite-item__info"><div class="favorite-item__name">{label}</div><div class="favorite-item__plugin">{plugin_name}{suffix}</div></div><button class="favorite-item__remove" data-remove-favorite="{id}" type="button" title="Remove from favorites">×</button></div>"#,
            fav_class = if available {
                ""
            } else {
                " favorite-item--inaccessible"
            },
            id = escape_html(&favorite.id),
            plugin = escape_html(&favorite.plugin_id),
            label = escape_html(&favorite.label),
            plugin_name = escape_html(&favorite.plugin_name),
            suffix = if available {
                ""
            } else {
                " (Layer Disabled or Item Lost)"
            },
        );
        if available {
            accessible.push_str(&html);
        } else {
            inaccessible.push_str(&html);
        }
    }
    let mut output = String::new();
    if !accessible.is_empty() {
        output.push_str(r#"<div class="favorite-group-title">Accessible</div>"#);
        output.push_str(&accessible);
    }
    if !inaccessible.is_empty() {
        output.push_str(r#"<div class="favorite-group-title favorite-group-title--inaccessible">Inaccessible</div>"#);
        output.push_str(&inaccessible);
    }
    list.set_inner_html(&output);
}

async fn refresh_favorites(state: Rc<RefCell<FrontendState>>) {
    let Ok(value) = fetch_json("/api/user/favorites").await else {
        return;
    };
    let Some(rows) = value.as_array() else { return };
    let mut favorites = Vec::new();
    for row in rows {
        let Some(entity_id) = row.get("entityId").and_then(Value::as_str) else {
            continue;
        };
        let Some(plugin_id) = row.get("pluginId").and_then(Value::as_str) else {
            continue;
        };
        favorites.push(state::FavoriteItem {
            id: entity_id.to_owned(),
            plugin_id: plugin_id.to_owned(),
            label: row
                .get("label")
                .and_then(Value::as_str)
                .unwrap_or(entity_id)
                .to_owned(),
            plugin_name: row
                .get("pluginName")
                .and_then(Value::as_str)
                .unwrap_or(plugin_id)
                .to_owned(),
            icon: None,
            last_seen: 0,
        });
    }
    state.borrow_mut().store.favorites = favorites;
    render_favorites(&state.borrow());
    render_data_config(&state.borrow());
}

fn remove_favorite(state: Rc<RefCell<FrontendState>>, entity_id: String) {
    state.borrow_mut().store.remove_favorite(&entity_id);
    render_favorites(&state.borrow());
    render_data_config(&state.borrow());
    spawn_local(async move {
        let _ = delete_json(&format!("/api/user/favorites?entityId={entity_id}")).await;
    });
}

fn toggle_selected_favorite(state: Rc<RefCell<FrontendState>>) {
    let Some(entity) = state.borrow().store.selected_entity.clone() else {
        return;
    };
    let exists = state
        .borrow()
        .store
        .favorites
        .iter()
        .any(|favorite| favorite.id == entity.id && favorite.plugin_id == entity.plugin_id);
    if exists {
        remove_favorite(state, entity.id.clone());
        return;
    }
    let plugin_name = state
        .borrow()
        .layer_names
        .get(&entity.plugin_id)
        .cloned()
        .unwrap_or_else(|| entity.plugin_id.clone());
    let added = state.borrow_mut().store.add_favorite(
        &entity,
        &plugin_name,
        None,
        chrono::Utc::now().timestamp_millis(),
    );
    if added {
        render_favorites(&state.borrow());
        render_data_config(&state.borrow());
        let refresh_state = state.clone();
        spawn_local(async move {
            let body = json!({
                "entityId": entity.id,
                "pluginId": entity.plugin_id,
                "label": entity.label.unwrap_or_else(|| entity.id.clone()),
                "pluginName": plugin_name,
            });
            if post_json("/api/user/favorites", body).await.is_ok() {
                refresh_favorites(refresh_state).await;
            }
        });
    }
}

fn wire_favorites(state: &Rc<RefCell<FrontendState>>) {
    if let Some(list) = document().get_element_by_id("favoritesList") {
        let click_state = state.clone();
        let onclick =
            Closure::<dyn FnMut(web_sys::MouseEvent)>::new(move |event: web_sys::MouseEvent| {
                let Some(target) = event.target() else { return };
                let Ok(element) = target.dyn_into::<web_sys::Element>() else {
                    return;
                };
                if let Ok(Some(remove)) = element.closest("[data-remove-favorite]") {
                    event.stop_propagation();
                    if let Some(id) = remove.get_attribute("data-remove-favorite") {
                        remove_favorite(click_state.clone(), id);
                    }
                    return;
                }
                let Ok(Some(item)) = element.closest("[data-favorite-id]") else {
                    return;
                };
                let (Some(id), Some(plugin_id)) = (
                    item.get_attribute("data-favorite-id"),
                    item.get_attribute("data-favorite-plugin"),
                ) else {
                    return;
                };
                let entity = click_state
                    .borrow()
                    .store
                    .entities_by_plugin
                    .get(&plugin_id)
                    .and_then(|entities| entities.iter().find(|entity| entity.id == id).cloned());
                if let Some(entity) = entity {
                    click_state
                        .borrow_mut()
                        .store
                        .set_selected_entity(Some(entity));
                    sync(&click_state);
                }
            });
        if let Some(element) = list.dyn_ref::<web_sys::HtmlElement>() {
            element.set_onclick(Some(onclick.as_ref().unchecked_ref()));
        }
        onclick.forget();
    }
}

fn render_source_catalog(state: &FrontendState) {
    let Some(select) = document().get_element_by_id("sourceCatalogSelect") else {
        return;
    };
    let mut html = String::from("<option value=\"\">Activate a data source…</option>");
    if state.source_catalog_results_loaded {
        for manifest in &state.source_catalog_results {
            html.push_str(&format!(
                "<option value=\"{}\">{}</option>",
                escape_html(&manifest.id),
                escape_html(&manifest.name)
            ));
        }
    } else {
        let query = state.source_catalog_search_query.trim().to_lowercase();
        let mut shown = 0usize;
        for id in &state.inactive_source_ids {
            let Some(manifest) = state.catalog_manifests.get(id) else {
                continue;
            };
            if !query.is_empty()
                && !manifest.name.to_lowercase().contains(&query)
                && !id.to_lowercase().contains(&query)
            {
                continue;
            }
            if shown >= 200 {
                continue;
            }
            shown += 1;
            html.push_str(&format!(
                "<option value=\"{}\">{}</option>",
                escape_html(id),
                escape_html(&manifest.name)
            ));
        }
    }
    select.set_inner_html(&html);
}

async fn refresh_source_catalog_results(state: Rc<RefCell<FrontendState>>) {
    let (query, generation) = {
        let mut borrowed = state.borrow_mut();
        borrowed.source_catalog_request_generation =
            borrowed.source_catalog_request_generation.saturating_add(1);
        (
            borrowed.source_catalog_search_query.trim().to_owned(),
            borrowed.source_catalog_request_generation,
        )
    };
    let url = format!(
        "/api/data-sources/search?limit=200&q={}",
        urlencoding::encode(&query)
    );
    let Ok(value) = fetch_json(&url).await else {
        return;
    };
    let manifests = value
        .get("sources")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .filter_map(|row| serde_json::from_value::<ManifestSummary>(row).ok())
        .collect::<Vec<_>>();
    {
        let mut borrowed = state.borrow_mut();
        if borrowed.source_catalog_request_generation != generation {
            return;
        }
        for manifest in &manifests {
            borrowed
                .catalog_manifests
                .insert(manifest.id.clone(), manifest.clone());
        }
        borrowed.source_catalog_results = manifests;
        borrowed.source_catalog_results_loaded = true;
    }
    render_source_catalog(&state.borrow());
}

async fn refresh_layers(state: Rc<RefCell<FrontendState>>) {
    let catalog_url = if engine_config_bool("compactManifestCatalog", false) {
        "/api/data-sources/catalog?compact=1"
    } else {
        "/api/data-sources/catalog"
    };
    let catalog = fetch_json(catalog_url).await.ok();
    let catalog_ids = |name: &str| {
        catalog
            .as_ref()
            .and_then(|catalog| catalog.get(name).and_then(Value::as_array).cloned())
            .unwrap_or_default()
            .into_iter()
            .filter_map(|id| id.as_str().map(str::to_owned))
            .collect::<std::collections::BTreeSet<_>>()
    };
    let active_source_ids = catalog_ids("activeIds");
    let inactive_source_ids = catalog_ids("inactiveIds");
    let layers_url = if engine_config_bool("compactManifestCatalog", false) {
        "/api/layers?compact=1"
    } else {
        "/api/layers"
    };
    match fetch_json(layers_url).await {
        Ok(Value::Array(rows)) => {
            let manifests = rows
                .into_iter()
                .filter_map(|row| serde_json::from_value::<ManifestSummary>(row).ok())
                .collect::<Vec<_>>();
            state.borrow_mut().inactive_source_ids = inactive_source_ids;
            for manifest in &manifests {
                let mut borrowed = state.borrow_mut();
                let native = matches!(manifest.id.as_str(), "earthquakes" | "iss" | "borders");
                let active_source = active_source_ids.contains(&manifest.id);
                if native || active_source {
                    let auto_enable = native || engine_config_bool("autoEnableActiveSources", true);
                    borrowed.store.init_layer(&manifest.id, auto_enable);
                    if let Some(rendering) = manifest.rendering.clone() {
                        borrowed
                            .layer_renderings
                            .insert(manifest.id.clone(), rendering);
                    }
                    borrowed
                        .layer_names
                        .insert(manifest.id.clone(), manifest.name.clone());
                }
                borrowed
                    .catalog_manifests
                    .insert(manifest.id.clone(), manifest.clone());
            }
            refresh_source_catalog_results(state.clone()).await;
            publish_state_catalog(state.clone()).await;
            subscribe_active_main_stream_layers(&state);
            sync(&state);
        }
        Ok(_) => {}
        Err(err) => warn(&format!("layer refresh failed: {err}")),
    }
}

fn entities_from_value(value: Option<&Value>) -> Vec<GeoEntity> {
    value
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .filter_map(|row| serde_json::from_value(row).ok())
        .collect()
}

fn time_window_from_str(value: &str) -> Option<state::TimeWindow> {
    match value {
        "1h" => Some(state::TimeWindow::OneHour),
        "6h" => Some(state::TimeWindow::SixHours),
        "24h" => Some(state::TimeWindow::TwentyFourHours),
        "48h" => Some(state::TimeWindow::FortyEightHours),
        "7d" => Some(state::TimeWindow::SevenDays),
        _ => None,
    }
}

fn js_error_message(error: JsValue) -> String {
    error
        .as_string()
        .or_else(|| {
            js_sys::Reflect::get(&error, &JsValue::from_str("message"))
                .ok()
                .and_then(|value| value.as_string())
        })
        .unwrap_or_else(|| "unknown error".into())
}

async fn execute_mcp_invocation(session_id: String, invocation: Value) {
    let Some(request_id) = invocation.get("requestId").and_then(Value::as_str) else {
        return;
    };
    let tool = invocation
        .get("tool")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let args = invocation
        .get("args")
        .cloned()
        .unwrap_or_else(|| serde_json::json!({}));
    let result = if let Some((plugin_id, raw_tool_name)) = tool.split_once("__") {
        match serde_wasm_bindgen::to_value(&args) {
            Ok(args_js) => {
                let promise = invoke_plugin_tool(plugin_id, raw_tool_name, args_js);
                match wasm_bindgen_futures::JsFuture::from(promise).await {
                    Ok(value) => {
                        serde_wasm_bindgen::from_value::<Value>(value).unwrap_or(Value::Null)
                    }
                    Err(error) => serde_json::json!({
                        "error": format!("Plugin tool execution failed: {}", js_error_message(error))
                    }),
                }
            }
            Err(_) => serde_json::json!({"error":"Plugin tool arguments could not be serialized"}),
        }
    } else {
        serde_json::json!({"error":format!("Malformed tool name (no namespace separator): {tool}")})
    };
    let _ = post_json(
        "/api/mcp/results",
        serde_json::json!({
            "requestId": request_id,
            "sessionId": session_id,
            "result": result,
        }),
    )
    .await;
}

fn schedule_mcp_relay(session_id: String) {
    let poll_session = session_id.clone();
    let closure = Closure::<dyn FnMut()>::once(move || {
        let next_session = poll_session.clone();
        spawn_local(async move {
            if let Ok(value) =
                fetch_json(&format!("/api/mcp/invocations?sessionId={next_session}")).await
            {
                let invocations = value
                    .get("invocations")
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default();
                for invocation in invocations {
                    execute_mcp_invocation(next_session.clone(), invocation).await;
                }
            }
            schedule_mcp_relay(next_session);
        });
    });
    let _ = web_sys::window()
        .expect("window")
        .set_timeout_with_callback_and_timeout_and_arguments_0(
            closure.as_ref().unchecked_ref(),
            1500,
        );
    closure.forget();
}

fn apply_globe_command(state: Rc<RefCell<FrontendState>>, command: &Value) {
    let Some(kind) = command.get("type").and_then(Value::as_str) else {
        return;
    };
    match kind {
        "flyTo" => {
            if let Some(values) = command.get("bbox").and_then(Value::as_array) {
                if values.len() == 4 {
                    fly_to_bbox(
                        values[0].as_f64().unwrap_or_default(),
                        values[1].as_f64().unwrap_or_default(),
                        values[2].as_f64().unwrap_or_default(),
                        values[3].as_f64().unwrap_or_default(),
                    );
                }
                return;
            }
            let lat = command.get("lat").and_then(Value::as_f64);
            let lng = command.get("lng").and_then(Value::as_f64);
            if let (Some(lat), Some(lng)) = (lat, lng) {
                camera_go_to(
                    lat,
                    lng,
                    command
                        .get("alt")
                        .and_then(Value::as_f64)
                        .unwrap_or(15_000.0),
                    f64::NAN,
                    f64::NAN,
                    f64::NAN,
                );
            }
        }
        "pan" => {
            let lat = command.get("lat").and_then(Value::as_f64);
            let lon = command.get("lon").and_then(Value::as_f64);
            let alt = command.get("alt").and_then(Value::as_f64);
            if let (Some(lat), Some(lon), Some(alt)) = (lat, lon, alt) {
                camera_go_to(
                    lat,
                    lon,
                    alt,
                    f64::NAN,
                    f64::NAN,
                    command
                        .get("heading")
                        .and_then(Value::as_f64)
                        .unwrap_or(f64::NAN),
                );
            }
        }
        "toggleLayer" => {
            if let Some(layer) = command.get("layerId").and_then(Value::as_str) {
                let enabled = command
                    .get("enabled")
                    .and_then(Value::as_bool)
                    .unwrap_or_else(|| {
                        !state
                            .borrow()
                            .store
                            .layers
                            .get(layer)
                            .is_some_and(|layer| layer.enabled)
                    });
                state.borrow_mut().store.set_layer_active(layer, enabled);
                sync_dynamic_plugin_stream(&state, layer);
                if enabled {
                    trigger_dynamic_plugin_fetch(state.clone(), layer.to_owned());
                    subscribe_main_stream_layer(layer);
                } else {
                    unsubscribe_main_stream_layer(layer);
                }
                sync(&state);
            }
        }
        "setTimeline" => {
            let mut borrowed = state.borrow_mut();
            if let Some(window) = command
                .get("timeWindow")
                .and_then(Value::as_str)
                .and_then(time_window_from_str)
            {
                borrowed.store.set_time_window(window);
            }
            if let Some(playback) = command.get("isPlaybackMode").and_then(Value::as_bool) {
                borrowed.store.is_playback_mode = playback;
            }
            if let Some(time) = command
                .get("currentTime")
                .and_then(Value::as_str)
                .and_then(|value| chrono::DateTime::parse_from_rfc3339(value).ok())
            {
                borrowed.store.current_time = time.with_timezone(&chrono::Utc);
            }
            drop(borrowed);
            render_timeline(&state.borrow());
        }
        "setFilter" => {
            let Some(plugin_id) = command.get("pluginId").and_then(Value::as_str) else {
                return;
            };
            let Some(filters) = command.get("filters").and_then(Value::as_object) else {
                return;
            };
            let mut borrowed = state.borrow_mut();
            for (filter_id, value) in filters {
                if let Ok(filter) = serde_json::from_value::<FilterValue>(value.clone()) {
                    borrowed.store.set_filter(plugin_id, filter_id, filter);
                }
            }
            drop(borrowed);
            sync(&state);
        }
        "clearFilter" => {
            let mut borrowed = state.borrow_mut();
            if let Some(plugin_id) = command.get("pluginId").and_then(Value::as_str) {
                borrowed.store.clear_filters(plugin_id);
            } else {
                borrowed.store.clear_all_filters();
            }
            drop(borrowed);
            sync(&state);
        }
        "focusEntity" => {
            let lat = command.get("lat").and_then(Value::as_f64);
            let lon = command.get("lon").and_then(Value::as_f64);
            if let (Some(lat), Some(lon)) = (lat, lon) {
                camera_go_to(lat, lon, 0.0, f64::NAN, f64::NAN, f64::NAN);
            }
        }
        _ => {}
    }
}

fn stream_layer_enabled(state: &Rc<RefCell<FrontendState>>, layer: &str) -> bool {
    state
        .borrow()
        .store
        .layers
        .get(layer)
        .is_some_and(|layer_state| layer_state.enabled)
}

fn apply_stream_event(state: Rc<RefCell<FrontendState>>, event: Value) {
    let event_type = event
        .get("type")
        .and_then(Value::as_str)
        .unwrap_or_default();
    match event_type {
        "ready" => {
            let mut entities = entities_from_value(event.get("entities"));
            {
                let borrowed = state.borrow();
                entities.retain(|entity| {
                    borrowed
                        .store
                        .layers
                        .get(&entity.plugin_id)
                        .is_some_and(|layer| layer.enabled)
                });
            }
            state.borrow_mut().replace_all(entities);
            sync(&state);
        }
        "data" => {
            let layer = event
                .get("pluginId")
                .or_else(|| event.get("plugin_id"))
                .and_then(Value::as_str)
                .unwrap_or_default()
                .replace('_', "-");
            if !layer.is_empty() && stream_layer_enabled(&state, &layer) {
                let payload = event.get("payload");
                let entity_rows = payload
                    .filter(|payload| payload.is_array())
                    .or_else(|| payload.and_then(|payload| payload.get("items")));
                let fetched_at = payload
                    .and_then(|payload| payload.get("fetchedAt"))
                    .and_then(Value::as_str)
                    .map(str::to_owned);
                let mut borrowed = state.borrow_mut();
                if let Some(fetched_at) = fetched_at {
                    borrowed
                        .store
                        .set_layer_fetched_at(&layer, Some(fetched_at));
                }
                borrowed.replace_layer(&layer, entities_from_value(entity_rows));
                drop(borrowed);
                sync(&state);
            }
        }
        "snapshot" => {
            let layer = event
                .get("layer_id")
                .or_else(|| event.get("layerId"))
                .and_then(Value::as_str)
                .unwrap_or_default();
            if !layer.is_empty() && stream_layer_enabled(&state, layer) {
                state
                    .borrow_mut()
                    .replace_layer(layer, entities_from_value(event.get("entities")));
                sync(&state);
            }
        }
        "upsert" => {
            if let Some(row) = event.get("entity") {
                if let Ok(entity) = serde_json::from_value::<GeoEntity>(row.clone()) {
                    if stream_layer_enabled(&state, &entity.plugin_id) {
                        state.borrow_mut().upsert(entity);
                        sync(&state);
                    }
                }
            }
        }
        "remove" => {
            let layer = event
                .get("layer_id")
                .or_else(|| event.get("layerId"))
                .and_then(Value::as_str)
                .unwrap_or_default();
            let entity = event
                .get("entity_id")
                .or_else(|| event.get("entityId"))
                .and_then(Value::as_str)
                .unwrap_or_default();
            if !layer.is_empty() && !entity.is_empty() {
                state.borrow_mut().remove(layer, entity);
                sync(&state);
            }
        }
        _ => {}
    }
}

fn send_main_stream_layer_action(plugin_id: &str, action: &str) {
    MAIN_STREAM_SOCKET.with(|slot| {
        let borrowed = slot.borrow();
        let Some(socket) = borrowed.as_ref() else {
            return;
        };
        if socket.ready_state() == web_sys::WebSocket::OPEN {
            let frame = serde_json::json!({"action":action,"pluginId":plugin_id}).to_string();
            socket.send_with_str(&frame).ok();
        }
    });
}

fn subscribe_main_stream_layer(plugin_id: &str) {
    send_main_stream_layer_action(plugin_id, "subscribe");
}

fn unsubscribe_main_stream_layer(plugin_id: &str) {
    send_main_stream_layer_action(plugin_id, "unsubscribe");
}

fn subscribe_active_main_stream_layers(state: &Rc<RefCell<FrontendState>>) {
    MAIN_STREAM_SOCKET.with(|slot| {
        if let Some(socket) = slot.borrow().as_ref() {
            if socket.ready_state() == web_sys::WebSocket::OPEN {
                socket.send_with_str(r#"{"action":"selective"}"#).ok();
            }
        }
    });
    let layers = state
        .borrow()
        .store
        .layers
        .iter()
        .filter(|(_, layer)| layer.enabled)
        .map(|(id, _)| id.clone())
        .collect::<Vec<_>>();
    for layer in layers {
        subscribe_main_stream_layer(&layer);
    }
}

fn clear_main_stream_timer(slot: &'static std::thread::LocalKey<Cell<i32>>) {
    let timer = slot.with(|slot| slot.replace(0));
    if timer != 0 {
        if let Some(window) = web_sys::window() {
            window.clear_timeout_with_handle(timer);
        }
    }
}

fn clear_main_stream_reconnect_timer() {
    clear_main_stream_timer(&STREAM_RECONNECT_TIMER);
}

fn clear_main_stream_stable_timer() {
    clear_main_stream_timer(&STREAM_STABLE_TIMER);
}

fn page_transition_persisted(event: &web_sys::Event) -> bool {
    js_sys::Reflect::get(event.as_ref(), &JsValue::from_str("persisted"))
        .ok()
        .and_then(|value| value.as_bool())
        .unwrap_or(false)
}

fn restore_main_stream(state: Rc<RefCell<FrontendState>>) {
    STREAM_PAGE_FROZEN.with(|slot| slot.set(false));
    STREAM_RECONNECT_ATTEMPTS.with(|attempts| *attempts.borrow_mut() = 0);
    clear_main_stream_reconnect_timer();
    connect(state);
}

fn wire_main_stream_lifecycle(state: &Rc<RefCell<FrontendState>>) {
    let Some(window) = web_sys::window() else {
        return;
    };
    let pagehide_state = state.clone();
    let on_pagehide = Closure::<dyn FnMut(web_sys::Event)>::new(move |event| {
        if !page_transition_persisted(&event) {
            return;
        }
        STREAM_PAGE_FROZEN.with(|slot| slot.set(true));
        clear_main_stream_reconnect_timer();
        clear_main_stream_stable_timer();
        MAIN_STREAM_SOCKET.with(|slot| {
            if let Some(socket) = slot.borrow().as_ref() {
                if matches!(
                    socket.ready_state(),
                    web_sys::WebSocket::CONNECTING | web_sys::WebSocket::OPEN
                ) {
                    socket.close().ok();
                }
            }
        });
        let _ = &pagehide_state;
    });
    let _ =
        window.add_event_listener_with_callback("pagehide", on_pagehide.as_ref().unchecked_ref());
    on_pagehide.forget();

    let pageshow_state = state.clone();
    let on_pageshow = Closure::<dyn FnMut(web_sys::Event)>::new(move |event| {
        if page_transition_persisted(&event) {
            restore_main_stream(pageshow_state.clone());
        }
    });
    let _ =
        window.add_event_listener_with_callback("pageshow", on_pageshow.as_ref().unchecked_ref());
    on_pageshow.forget();

    let visibility_state = state.clone();
    let on_visibility = Closure::<dyn FnMut(web_sys::Event)>::new(move |_| {
        let visible =
            js_sys::Reflect::get(document().as_ref(), &JsValue::from_str("visibilityState"))
                .ok()
                .and_then(|value| value.as_string())
                .is_some_and(|value| value == "visible");
        if visible {
            restore_main_stream(visibility_state.clone());
        }
    });
    let _ = document().add_event_listener_with_callback(
        "visibilitychange",
        on_visibility.as_ref().unchecked_ref(),
    );
    on_visibility.forget();
}

fn connect(state: Rc<RefCell<FrontendState>>) {
    if MAIN_STREAM_SOCKET.with(|slot| {
        slot.borrow().as_ref().is_some_and(|socket| {
            matches!(
                socket.ready_state(),
                web_sys::WebSocket::CONNECTING | web_sys::WebSocket::OPEN
            )
        })
    }) {
        return;
    }
    let Some(window) = web_sys::window() else {
        return;
    };
    let protocol = window
        .location()
        .protocol()
        .unwrap_or_else(|_| "http:".into());
    let host = window
        .location()
        .host()
        .unwrap_or_else(|_| "localhost".into());
    let scheme = if protocol == "https:" { "wss" } else { "ws" };
    let Ok(socket) = web_sys::WebSocket::new(&format!("{scheme}://{host}/api/stream")) else {
        return;
    };
    MAIN_STREAM_SOCKET.with(|slot| *slot.borrow_mut() = Some(socket.clone()));

    let open_state = state.clone();
    let on_open = Closure::<dyn FnMut()>::new(move || {
        set_connection(true);
        subscribe_active_main_stream_layers(&open_state);
        let reset = Closure::<dyn FnMut()>::once(move || {
            STREAM_RECONNECT_ATTEMPTS.with(|attempts| *attempts.borrow_mut() = 0);
        });
        if let Ok(timer) = web_sys::window()
            .expect("window")
            .set_timeout_with_callback_and_timeout_and_arguments_0(
                reset.as_ref().unchecked_ref(),
                ws_protocol::STABLE_CONNECTION_MS as i32,
            )
        {
            STREAM_STABLE_TIMER.with(|slot| slot.set(timer));
        }
        reset.forget();
    });
    socket.set_onopen(Some(on_open.as_ref().unchecked_ref()));
    on_open.forget();

    let message_state = state.clone();
    let on_message =
        Closure::<dyn FnMut(web_sys::MessageEvent)>::new(move |event: web_sys::MessageEvent| {
            if let Some(text) = event.data().as_string() {
                match serde_json::from_str::<Value>(&text) {
                    Ok(value) => apply_stream_event(message_state.clone(), value),
                    Err(err) => warn(&format!("invalid stream event: {err}")),
                }
            }
        });
    socket.set_onmessage(Some(on_message.as_ref().unchecked_ref()));
    on_message.forget();

    let reconnect_state = state.clone();
    let close_socket = socket.clone();
    let on_close = Closure::<dyn FnMut()>::new(move || {
        let is_current = MAIN_STREAM_SOCKET.with(|slot| {
            slot.borrow()
                .as_ref()
                .is_some_and(|current| js_sys::Object::is(current.as_ref(), close_socket.as_ref()))
        });
        if !is_current {
            return;
        }
        MAIN_STREAM_SOCKET.with(|slot| *slot.borrow_mut() = None);
        clear_main_stream_stable_timer();
        set_connection(false);
        if STREAM_PAGE_FROZEN.with(|slot| slot.get()) {
            return;
        }
        let retry_state = reconnect_state.clone();
        let closure = Closure::<dyn FnMut()>::once(move || {
            STREAM_RECONNECT_TIMER.with(|slot| slot.set(0));
            connect(retry_state);
        });
        let attempts = STREAM_RECONNECT_ATTEMPTS.with(|attempts| {
            let mut attempts = attempts.borrow_mut();
            let current = *attempts;
            *attempts += 1;
            current
        });
        let delay = ws_protocol::reconnect_delay_ms(attempts, js_sys::Math::random());
        if let Ok(timer) = web_sys::window()
            .unwrap()
            .set_timeout_with_callback_and_timeout_and_arguments_0(
                closure.as_ref().unchecked_ref(),
                delay as i32,
            )
        {
            STREAM_RECONNECT_TIMER.with(|slot| slot.set(timer));
        }
        closure.forget();
    });
    socket.set_onclose(Some(on_close.as_ref().unchecked_ref()));
    on_close.forget();
    Box::leak(Box::new(socket));
}

fn globe_session_id() -> String {
    const KEY: &str = "wwv-globe-session-id";
    let storage = web_sys::window().and_then(|window| window.session_storage().ok().flatten());
    if let Some(existing) = storage
        .as_ref()
        .and_then(|storage| storage.get_item(KEY).ok().flatten())
    {
        return existing;
    }
    let id = uuid::Uuid::new_v4().to_string();
    if let Some(storage) = storage {
        let _ = storage.set_item(KEY, &id);
    }
    id
}

async fn push_globe_state(state: Rc<RefCell<FrontendState>>, session_id: String) {
    let snapshot = {
        let borrowed = state.borrow();
        globe_snapshot::build_globe_snapshot(&borrowed.store)
    };
    let body = serde_json::json!({"sessionId": session_id, "snapshot": snapshot}).to_string();
    let Ok(headers) = web_sys::Headers::new() else {
        return;
    };
    let _ = headers.set("Content-Type", "application/json");
    apply_user_key_headers(&headers);
    let init = web_sys::RequestInit::new();
    init.set_method("POST");
    init.set_headers(&headers);
    init.set_body(&JsValue::from_str(&body));
    let Some(window) = web_sys::window() else {
        return;
    };
    let _ = wasm_bindgen_futures::JsFuture::from(
        window.fetch_with_str_and_init("/api/globe/state", &init),
    )
    .await;
}

fn command_reconnect_delay_ms(attempt: u32) -> i32 {
    1_000i32
        .saturating_mul(2i32.saturating_pow(attempt.min(5)))
        .min(30_000)
}

fn schedule_command_reconnect(
    state: Rc<RefCell<FrontendState>>,
    session_id: String,
    attempts: Rc<Cell<u32>>,
) {
    let delay = command_reconnect_delay_ms(attempts.get());
    attempts.set(attempts.get().saturating_add(1));
    schedule_timeout(delay, move || {
        connect_command_stream_once(state.clone(), session_id.clone(), attempts.clone())
    });
}

fn connect_command_stream(state: Rc<RefCell<FrontendState>>, session_id: String) {
    connect_command_stream_once(state, session_id, Rc::new(Cell::new(0)));
}

fn connect_command_stream_once(
    state: Rc<RefCell<FrontendState>>,
    session_id: String,
    attempts: Rc<Cell<u32>>,
) {
    let url = format!("/api/globe/commands/stream?sessionId={session_id}");
    let Ok(source) = web_sys::EventSource::new(&url) else {
        schedule_command_reconnect(state, session_id, attempts);
        return;
    };
    COMMAND_EVENT_SOURCE.with(|slot| {
        if let Some(previous) = slot.borrow_mut().replace(source.clone()) {
            previous.close();
        }
    });
    let message_state = state.clone();
    let onmessage =
        Closure::<dyn FnMut(web_sys::MessageEvent)>::new(move |event: web_sys::MessageEvent| {
            let Some(text) = event.data().as_string() else {
                return;
            };
            let Ok(value) = serde_json::from_str::<Value>(&text) else {
                return;
            };
            if let Some(commands) = value.get("commands").and_then(Value::as_array) {
                for command in commands {
                    if globe_command::is_valid_globe_command(command) {
                        apply_globe_command(message_state.clone(), command);
                    }
                }
            }
        });
    source.set_onmessage(Some(onmessage.as_ref().unchecked_ref()));
    onmessage.forget();
    let open_attempts = attempts.clone();
    let onopen = Closure::<dyn FnMut()>::new(move || open_attempts.set(0));
    source.set_onopen(Some(onopen.as_ref().unchecked_ref()));
    onopen.forget();
    let reconnect_state = state.clone();
    let reconnect_session = session_id.clone();
    let reconnect_attempts = attempts.clone();
    let reconnect_source = source.clone();
    let reconnect_scheduled = Rc::new(Cell::new(false));
    let onerror = Closure::<dyn FnMut()>::new(move || {
        if reconnect_source.ready_state() == web_sys::EventSource::CLOSED
            && !reconnect_scheduled.replace(true)
        {
            schedule_command_reconnect(
                reconnect_state.clone(),
                reconnect_session.clone(),
                reconnect_attempts.clone(),
            );
        }
    });
    source.set_onerror(Some(onerror.as_ref().unchecked_ref()));
    onerror.forget();
}

fn schedule_globe_state_sync(state: Rc<RefCell<FrontendState>>, session_id: String) {
    let tick_state = state.clone();
    let tick_session = session_id.clone();
    let closure = Closure::<dyn FnMut()>::once(move || {
        let push_state = tick_state.clone();
        let push_session = tick_session.clone();
        spawn_local(async move { push_globe_state(push_state, push_session).await });
        schedule_globe_state_sync(tick_state, tick_session);
    });
    let _ = web_sys::window()
        .expect("window")
        .set_timeout_with_callback_and_timeout_and_arguments_0(
            closure.as_ref().unchecked_ref(),
            10_000,
        );
    closure.forget();
}

#[wasm_bindgen(js_name = updateCamera)]
pub fn update_camera(lat: f64, lon: f64, altitude: f64, heading: f64, pitch: f64, roll: f64) {
    APP_STATE.with(|slot| {
        if let Some(state) = slot.borrow().as_ref() {
            {
                let mut borrowed = state.borrow_mut();
                borrowed
                    .store
                    .set_camera_position(lat, lon, altitude, heading, pitch, roll);
                render_camera_stats(&borrowed);
            }
            schedule_debounced_globe_state_sync(state);
        }
    });
}

#[wasm_bindgen(js_name = addFloatingStream)]
pub fn add_floating_stream(id: String, stream_url: String, is_iframe: bool, label: String) {
    APP_STATE.with(|slot| {
        let Some(state) = slot.borrow().as_ref().cloned() else {
            return;
        };
        state
            .borrow_mut()
            .store
            .add_floating_stream(state::FloatingStream {
                id,
                stream_url,
                is_iframe,
                label,
                position: state::ScreenPosition { x: 100.0, y: 100.0 },
                size: state::StreamSize {
                    width: 400.0,
                    height: 260.0,
                },
                is_minimized: None,
                stream_type: None,
            });
        render_floating_streams(&state.borrow());
        sync_host_store_bridge();
    });
}

#[wasm_bindgen(js_name = removeFloatingStream)]
pub fn remove_floating_stream(id: String) {
    APP_STATE.with(|slot| {
        let Some(state) = slot.borrow().as_ref().cloned() else {
            return;
        };
        state.borrow_mut().store.remove_floating_stream(&id);
        state.borrow_mut().floating_stream_playing.remove(&id);
        render_floating_streams(&state.borrow());
        sync_host_store_bridge();
    });
}

#[wasm_bindgen(js_name = updateFloatingStream)]
pub fn update_floating_stream(id: String, position: JsValue, size: JsValue) {
    let parse_pair = |value: JsValue, first: &str, second: &str| -> Option<(f64, f64)> {
        let value = serde_wasm_bindgen::from_value::<Value>(value).ok()?;
        Some((value.get(first)?.as_f64()?, value.get(second)?.as_f64()?))
    };
    let position = parse_pair(position, "x", "y").map(|(x, y)| state::ScreenPosition { x, y });
    let size = parse_pair(size, "width", "height")
        .map(|(width, height)| state::StreamSize { width, height });
    APP_STATE.with(|slot| {
        let Some(state) = slot.borrow().as_ref().cloned() else {
            return;
        };
        state
            .borrow_mut()
            .store
            .update_floating_stream(&id, position, size);
        render_floating_streams(&state.borrow());
        sync_host_store_bridge();
    });
}

#[wasm_bindgen(js_name = pluginDataUpdate)]
pub fn plugin_data_update(plugin_id: String, entities: JsValue) {
    APP_STATE.with(|slot| {
        let Some(state) = slot.borrow().as_ref().cloned() else {
            return;
        };
        let parsed = serde_wasm_bindgen::from_value::<Vec<GeoEntity>>(entities).unwrap_or_default();
        state.borrow_mut().replace_layer(&plugin_id, parsed);
        sync(&state);
    });
}

#[wasm_bindgen(js_name = pluginError)]
pub fn plugin_error(plugin_id: String, message: String) {
    warn(&format!("plugin {plugin_id} error: {message}"));
    APP_STATE.with(|slot| {
        if let Some(state) = slot.borrow().as_ref() {
            show_error_toast(state, format!("Plugin {plugin_id}: {message}"));
        }
    });
}

#[wasm_bindgen(js_name = updateSeederHealth)]
pub fn update_seeder_health(plugin_id: String, health: JsValue) {
    APP_STATE.with(|slot| {
        let Some(state) = slot.borrow().as_ref().cloned() else {
            return;
        };
        let Ok(patch) = serde_wasm_bindgen::from_value::<Value>(health) else {
            return;
        };
        state
            .borrow_mut()
            .store
            .update_seeder_health(&plugin_id, patch);
        sync(&state);
    });
}

#[wasm_bindgen(js_name = setLayerFetchedAt)]
pub fn set_layer_fetched_at(plugin_id: &str, fetched_at: &str) {
    APP_STATE.with(|slot| {
        if let Some(state) = slot.borrow().as_ref() {
            let value = (!fetched_at.is_empty()).then(|| fetched_at.to_owned());
            state
                .borrow_mut()
                .store
                .set_layer_fetched_at(plugin_id, value);
        }
    });
}

#[wasm_bindgen(js_name = updateFps)]
pub fn update_fps(fps: u32) {
    APP_STATE.with(|slot| {
        if let Some(state) = slot.borrow().as_ref() {
            let mut borrowed = state.borrow_mut();
            borrowed.store.set_fps(fps);
            render_camera_stats(&borrowed);
        }
    });
}

fn layer_state_host_json(layer: &state::LayerState) -> Value {
    json!({
        "enabled": layer.enabled,
        "entityCount": layer.entity_count,
        "loading": layer.loading,
        "fetchedAt": layer.fetched_at,
        "budgetCap": layer.budget_cap,
        "renderedCount": layer.rendered_count,
        "budgetExceeded": layer.budget_exceeded,
    })
}

fn host_state_value(store: &AppStore) -> Value {
    let layers: serde_json::Map<String, Value> = store
        .layers
        .iter()
        .map(|(plugin_id, layer)| (plugin_id.clone(), layer_state_host_json(layer)))
        .collect();
    let polling_intervals: serde_json::Map<String, Value> = store
        .data_config
        .polling_intervals
        .iter()
        .map(|(plugin_id, interval)| (plugin_id.clone(), json!(interval)))
        .collect();
    let plugin_settings =
        serde_json::to_value(&store.data_config.plugin_settings).unwrap_or(Value::Null);
    let entities = serde_json::to_value(&store.entities_by_plugin).unwrap_or(Value::Null);
    let filters = serde_json::to_value(&store.filters).unwrap_or(Value::Null);
    let timeline_availability =
        serde_json::to_value(&store.timeline_availability).unwrap_or(Value::Null);
    let favorites: Vec<Value> = store
        .favorites
        .iter()
        .map(|favorite| {
            json!({
                "id": favorite.id,
                "pluginId": favorite.plugin_id,
                "label": favorite.label,
                "pluginName": favorite.plugin_name,
                "icon": favorite.icon,
                "lastSeen": favorite.last_seen,
            })
        })
        .collect();
    let floating_streams: Vec<Value> = store
        .floating_streams
        .iter()
        .map(|stream| {
            json!({
                "id": stream.id,
                "streamUrl": stream.stream_url,
                "isIframe": stream.is_iframe,
                "label": stream.label,
                "position": { "x": stream.position.x, "y": stream.position.y },
                "size": { "width": stream.size.width, "height": stream.size.height },
            })
        })
        .collect();
    let seeder_health: serde_json::Map<String, Value> = store
        .seeder_health
        .iter()
        .map(|(plugin_id, health)| {
            (
                plugin_id.clone(),
                json!({
                    "pluginId": health.plugin_id,
                    "lastRun": health.last_run,
                    "lastError": health.last_error,
                    "failureCount": health.failure_count,
                    "intervalMs": health.interval_ms,
                    "cron": health.cron,
                    "expectedMaxAgeMs": health.expected_max_age_ms,
                    "stale": health.stale,
                }),
            )
        })
        .collect();
    json!({
        "entitiesByPlugin": entities,
        "layers": layers,
        "currentTime": store.current_time.timestamp_millis(),
        "timeWindow": time_window_value(store.time_window),
        "timeRange": {
            "start": store.time_range.start.timestamp_millis(),
            "end": store.time_range.end.timestamp_millis(),
        },
        "isPlaying": store.is_playing,
        "playbackSpeed": store.playback_speed,
        "isPlaybackMode": store.is_playback_mode,
        "playbackTime": store.playback_time,
        "timelineAvailability": timeline_availability,
        "theme": store.theme.as_str(),
        "leftSidebarOpen": store.left_sidebar_open,
        "rightSidebarOpen": store.right_sidebar_open,
        "configPanelOpen": store.config_panel_open,
        "filterPanelOpen": store.filter_panel_open,
        "selectedEntity": serde_json::to_value(&store.selected_entity).unwrap_or(Value::Null),
        "hoveredEntity": serde_json::to_value(&store.hovered_entity).unwrap_or(Value::Null),
        "lockedEntityId": store.locked_entity_id,
        "floatingStreams": floating_streams,
        "activeConfigTab": match store.active_config_tab {
            state::ConfigTab::Intel => "intel",
            state::ConfigTab::Filters => "filters",
            state::ConfigTab::Cache => "cache",
            state::ConfigTab::Overlay => "overlay",
            state::ConfigTab::ApiKeys => "apikeys",
            state::ConfigTab::Alerts => "alerts",
        },
        "highlightLayerId": store.highlight_layer_id,
        "activeBottomPanel": store.active_bottom_panel,
        "bottomPanelHeight": store.bottom_panel_height,
        "errorToastMessage": store.error_toast_message,
        "filters": filters,
        "dataConfig": {
            "pollingIntervals": polling_intervals,
            "cacheEnabled": store.data_config.cache_enabled,
            "cacheMaxAge": store.data_config.cache_max_age,
            "maxConcurrentRequests": store.data_config.max_concurrent_requests,
            "retryAttempts": store.data_config.retry_attempts,
            "pluginSettings": plugin_settings,
            "licenseKey": store.data_config.license_key,
            "activeTier": store.data_config.active_tier,
        },
        "mapConfig": {
            "showFps": store.map_config.show_fps,
            "resolutionScale": store.map_config.resolution_scale,
            "antiAliasing": store.map_config.anti_aliasing,
            "maxScreenSpaceError": store.map_config.max_screen_space_error,
            "shadowsEnabled": store.map_config.shadows_enabled,
            "enableLighting": store.map_config.enable_lighting,
            "baseLayerId": store.map_config.base_layer_id,
            "fallbackLayerId": store.map_config.fallback_layer_id,
            "sceneMode": store.map_config.scene_mode,
            "showOsmBuildings": store.map_config.show_osm_buildings,
            "weatherOverlay": store.map_config.weather_overlay,
        },
        "favorites": favorites,
        "alertUnreadCount": store.alert_unread_count,
        "seederHealth": seeder_health,
    })
}

#[wasm_bindgen(js_name = hostStateJson)]
pub fn host_state_json() -> JsValue {
    let value = APP_STATE.with(|slot| {
        slot.borrow()
            .as_ref()
            .map(|state| host_state_value(&state.borrow().store))
            .unwrap_or(Value::Null)
    });
    value
        .serialize(&serde_wasm_bindgen::Serializer::json_compatible())
        .unwrap_or(JsValue::NULL)
}

#[wasm_bindgen(js_name = layerEntitiesJson)]
pub fn layer_entities_json(plugin_id: &str) -> JsValue {
    let rows = APP_STATE.with(|slot| {
        slot.borrow()
            .as_ref()
            .map(|state| {
                state
                    .borrow()
                    .store
                    .entities_by_plugin
                    .get(plugin_id)
                    .cloned()
                    .unwrap_or_default()
            })
            .unwrap_or_default()
    });
    rows.serialize(&serde_wasm_bindgen::Serializer::json_compatible())
        .unwrap_or(JsValue::NULL)
}

#[wasm_bindgen(js_name = resolveEngineUrl)]
pub fn resolve_engine_url_export(plugin_id: String) -> String {
    APP_STATE.with(|slot| {
        slot.borrow()
            .as_ref()
            .and_then(|state| resolve_dynamic_stream_url(&state.borrow(), &plugin_id))
            .unwrap_or_else(default_engine_url)
    })
}

#[wasm_bindgen(js_name = layerEnabled)]
pub fn layer_enabled(plugin_id: String) -> bool {
    APP_STATE.with(|slot| {
        slot.borrow().as_ref().is_some_and(|state| {
            state
                .borrow()
                .store
                .layers
                .get(&plugin_id)
                .is_some_and(|layer| layer.enabled)
        })
    })
}

#[wasm_bindgen(js_name = isPlaybackMode)]
pub fn is_playback_mode() -> bool {
    APP_STATE.with(|slot| {
        slot.borrow()
            .as_ref()
            .is_some_and(|state| state.borrow().store.is_playback_mode)
    })
}

#[wasm_bindgen(js_name = updatePluginSettings)]
pub fn update_plugin_settings(plugin_id: String, settings: JsValue) {
    let Ok(settings) = serde_wasm_bindgen::from_value::<serde_json::Map<String, Value>>(settings)
    else {
        return;
    };
    APP_STATE.with(|slot| {
        let Some(state) = slot.borrow().as_ref().cloned() else {
            return;
        };
        state
            .borrow_mut()
            .store
            .update_plugin_settings(&plugin_id, settings);
        sync(&state);
    });
}

#[wasm_bindgen(js_name = setPollingInterval)]
pub fn set_polling_interval(plugin_id: String, interval_ms: f64) {
    if !interval_ms.is_finite() || interval_ms <= 0.0 {
        return;
    }
    let interval_ms = interval_ms as u64;
    APP_STATE.with(|slot| {
        let Some(state) = slot.borrow().as_ref().cloned() else {
            return;
        };
        state
            .borrow_mut()
            .store
            .set_polling_interval(&plugin_id, interval_ms);
        if state.borrow().dynamic_plugins.contains_key(&plugin_id) {
            begin_dynamic_plugin_fetch(state.clone(), plugin_id.clone(), interval_ms as u32);
        }
        sync(&state);
    });
}

#[wasm_bindgen(js_name = pluginSettingsJson)]
pub fn plugin_settings_json(plugin_id: String) -> String {
    APP_STATE.with(|slot| {
        slot.borrow()
            .as_ref()
            .and_then(|state| {
                state
                    .borrow()
                    .store
                    .data_config
                    .plugin_settings
                    .get(&plugin_id)
                    .cloned()
            })
            .map(|settings| Value::Object(settings).to_string())
            .unwrap_or_else(|| "null".into())
    })
}

#[wasm_bindgen(js_name = currentTimeMillis)]
pub fn current_time_millis() -> f64 {
    APP_STATE.with(|slot| {
        slot.borrow()
            .as_ref()
            .map(|state| state.borrow().store.current_time.timestamp_millis() as f64)
            .unwrap_or_else(|| js_sys::Date::now())
    })
}

#[wasm_bindgen(js_name = selectEntity)]
pub fn select_entity(key: String) {
    APP_STATE.with(|slot| {
        let Some(state) = slot.borrow().as_ref().cloned() else {
            return;
        };
        if key.is_empty() {
            state.borrow_mut().store.set_selected_entity(None);
        } else {
            let selected = {
                let borrowed = state.borrow();
                borrowed
                    .entities()
                    .into_iter()
                    .find(|entity| FrontendState::key(entity) == key)
            };
            state.borrow_mut().store.set_selected_entity(selected);
        }
        sync(&state);
        let selected = state.borrow().store.selected_entity.clone();
        let selected_key = selected
            .as_ref()
            .map(FrontendState::key)
            .unwrap_or_default();
        let hovered_key = state
            .borrow()
            .store
            .hovered_entity
            .as_ref()
            .map(|entity| FrontendState::key(entity))
            .unwrap_or_default();
        set_highlight(&selected_key, &hovered_key);
        if let Some(entity) = selected {
            let entity_js = entity_to_js(&entity);
            let behavior = if state
                .borrow()
                .dynamic_plugins
                .contains_key(&entity.plugin_id)
            {
                plugin_selection_behavior(&entity.plugin_id, entity_to_js(&entity))
            } else {
                JsValue::NULL
            };
            render_selection_trail(entity_js, behavior, &selected_key);
        } else {
            render_selection_trail(JsValue::NULL, JsValue::NULL, "");
        }
    });
}

#[wasm_bindgen(js_name = agentAction)]
pub fn agent_action(action: JsValue) {
    let Ok(action) = serde_wasm_bindgen::from_value::<Value>(action) else {
        return;
    };
    APP_STATE.with(|slot| {
        let Some(state) = slot.borrow().clone() else { return };
        match action.get("action").and_then(Value::as_str).unwrap_or_default() {
            "fly_to" => apply_globe_command(state, &json!({"type":"pan","lat":action.get("lat"),"lon":action.get("lon"),"alt":action.get("alt"),"heading":action.get("heading")})),
            "face_towards" => apply_globe_command(state, &json!({"type":"pan","lat":action.get("lat"),"lon":action.get("lon"),"alt":action.get("alt")})),
            "layer_toggle" => apply_globe_command(state, &json!({"type":"toggleLayer","layerId":action.get("pluginId"),"enabled":action.get("enabled")})),
            "highlight_layer" => apply_globe_command(state, &json!({"type":"toggleLayer","layerId":action.get("pluginId"),"enabled":true})),
            "select_entity" => {
                if let (Some(plugin),Some(entity))=(action.get("pluginId").and_then(Value::as_str),action.get("entityId").and_then(Value::as_str)) { select_entity(format!("{plugin}/{entity}")); }
            }
            _ => {}
        }
    });
}

#[wasm_bindgen(start)]
pub fn start() {
    if render_auth_route_page() {
        return;
    }
    init_globe();
    let state = Rc::new(RefCell::new(FrontendState::default()));
    if is_mobile_viewport() {
        state.borrow_mut().camera_stats_collapsed = true;
    }
    load_persisted_map_config(&mut state.borrow_mut());
    APP_STATE.with(|slot| *slot.borrow_mut() = Some(state.clone()));
    start_local_engine_manifest_discovery(state.clone());
    wire_imagery_panel(&state);
    wire_favorites(&state);
    wire_geojson_import(&state);
    wire_layer_search(&state);
    wire_plugin_management(&state);
    wire_data_config_panel(&state);
    wire_feedback(&state);
    wire_unverified_dialog(&state);
    wire_reload_toast(&state);
    wire_floating_stream_refresh();
    wire_panel_toggles(&state);
    wire_sidebar_resizer(
        "leftPanelResizeHandle",
        "leftPanel",
        "--left-sidebar-width",
        "left",
        280.0,
        260.0,
        800.0,
    );
    wire_sidebar_resizer(
        "rightPanelResizeHandle",
        "configPanel",
        "--right-sidebar-width",
        "right",
        320.0,
        260.0,
        800.0,
    );
    wire_service_keys(&state);
    wire_personal_api_keys(&state);
    wire_floating_streams(&state);
    set_config_tab("intel");
    let plugins_state = state.clone();
    spawn_local(async move { refresh_plugin_management(plugins_state).await });
    render_geojson_import(&state.borrow());
    let favorites_state = state.clone();
    spawn_local(async move { refresh_favorites(favorites_state).await });
    refresh_map_config_ui(&state.borrow());
    let initial_map_config = state.borrow().store.map_config.clone();
    apply_current_map_config(&initial_map_config);
    let refresh_state = state.clone();
    spawn_local(async move { refresh_layers(refresh_state).await });
    let marketplace_state = state.clone();
    spawn_local(async move { sync_marketplace_plugins(marketplace_state).await });
    wire_marketplace_focus_sync(&state);
    let alert_state = state.clone();
    let health_state = state.clone();
    spawn_local(async move { refresh_seeder_health(health_state).await });
    spawn_local(async move { refresh_alert_rules(alert_state).await });
    schedule_alert_rules_refresh(state.clone());
    if let Some(button) = document().get_element_by_id("refreshButton") {
        let click_state = state.clone();
        let onclick = Closure::<dyn FnMut()>::new(move || {
            let refresh_state = click_state.clone();
            spawn_local(async move { refresh_layers(refresh_state).await });
        });
        button.set_attribute("onclick", "").ok();
        let _ = button.dyn_ref::<web_sys::HtmlElement>().map(|element| {
            element.set_onclick(Some(onclick.as_ref().unchecked_ref()));
        });
        onclick.forget();
    }
    if let Some(list) = document().get_element_by_id("layerList") {
        let click_state = state.clone();
        let onclick =
            Closure::<dyn FnMut(web_sys::MouseEvent)>::new(move |event: web_sys::MouseEvent| {
                let Some(target) = event.target() else {
                    return;
                };
                let Ok(element) = target.dyn_into::<web_sys::Element>() else {
                    return;
                };
                if let Ok(Some(button)) = element.closest(".layer-toggle") {
                    let Ok(Some(section)) = button.closest("[data-plugin-id]") else {
                        return;
                    };
                    let Some(plugin_id) = section.get_attribute("data-plugin-id") else {
                        return;
                    };
                    let enabled = click_state
                        .borrow()
                        .store
                        .layers
                        .get(&plugin_id)
                        .is_some_and(|layer| layer.enabled);
                    {
                        let mut borrowed = click_state.borrow_mut();
                        borrowed.store.set_layer_active(&plugin_id, !enabled);
                        if !enabled {
                            borrowed.store.highlight_layer_id = Some(plugin_id.clone());
                            borrowed.store.set_selected_entity(None);
                            borrowed.store.config_panel_open = true;
                            let requires_configuration = borrowed
                                .store
                                .data_config
                                .plugin_settings
                                .get(&plugin_id)
                                .map(|settings| {
                                    serde_json::to_string(settings).unwrap_or_else(|_| "{}".into())
                                })
                                .map(|settings| {
                                    plugin_requires_configuration(&plugin_id, &settings)
                                })
                                .unwrap_or_else(|| plugin_requires_configuration(&plugin_id, "{}"));
                            if requires_configuration {
                                borrowed.store.active_config_tab = state::ConfigTab::Overlay;
                                borrowed.active_config_tab = "overlay".into();
                            } else {
                                borrowed.store.active_config_tab = state::ConfigTab::Intel;
                                borrowed.active_config_tab = "intel".into();
                            }
                        }
                    }
                    sync_dynamic_plugin_stream(&click_state, &plugin_id);
                    if !enabled {
                        trigger_dynamic_plugin_fetch(click_state.clone(), plugin_id.clone());
                        subscribe_main_stream_layer(&plugin_id);
                    } else {
                        unsubscribe_main_stream_layer(&plugin_id);
                    }
                    sync(&click_state);
                    return;
                }
                let Ok(Some(section)) = element.closest("[data-plugin-id]") else {
                    return;
                };
                let Some(plugin_id) = section.get_attribute("data-plugin-id") else {
                    return;
                };
                {
                    let mut borrowed = click_state.borrow_mut();
                    let selected =
                        borrowed.store.highlight_layer_id.as_deref() == Some(plugin_id.as_str());
                    borrowed.store.highlight_layer_id = (!selected).then(|| plugin_id.clone());
                    if !selected {
                        borrowed.store.set_selected_entity(None);
                        borrowed.store.config_panel_open = true;
                        borrowed.store.active_config_tab = state::ConfigTab::Intel;
                        borrowed.active_config_tab = "intel".into();
                    }
                }
                sync(&click_state);
            });
        if let Some(element) = list.dyn_ref::<web_sys::HtmlElement>() {
            element.set_onclick(Some(onclick.as_ref().unchecked_ref()));
        }
        onclick.forget();
    }

    if let Some(button) = document().get_element_by_id("sourceActivateButton") {
        let activate_state = state.clone();
        let onclick = Closure::<dyn FnMut()>::new(move || {
            let Some(select) = document().get_element_by_id("sourceCatalogSelect") else {
                return;
            };
            let Some(select) = select.dyn_ref::<web_sys::HtmlSelectElement>() else {
                return;
            };
            let source_id = select.value();
            if source_id.is_empty() {
                return;
            }
            let activation_state = activate_state.clone();
            spawn_local(async move {
                match post_json(
                    &format!("/api/data-sources/{source_id}/activate"),
                    json!({}),
                )
                .await
                {
                    Ok(_) => {
                        {
                            let mut borrowed = activation_state.borrow_mut();
                            borrowed.store.init_layer(&source_id, true);
                            borrowed.store.set_layer_active(&source_id, true);
                            if let Some(manifest) =
                                borrowed.catalog_manifests.get(&source_id).cloned()
                            {
                                borrowed
                                    .layer_names
                                    .insert(source_id.clone(), manifest.name.clone());
                                if let Some(rendering) = manifest.rendering.clone() {
                                    borrowed
                                        .layer_renderings
                                        .insert(source_id.clone(), rendering);
                                }
                            }
                        }
                        subscribe_main_stream_layer(&source_id);
                        sync(&activation_state);
                        refresh_layers(activation_state).await;
                    }
                    Err(err) => warn(&format!("source activation failed: {err}")),
                }
            });
        });
        if let Some(element) = button.dyn_ref::<web_sys::HtmlElement>() {
            element.set_onclick(Some(onclick.as_ref().unchecked_ref()));
        }
        onclick.forget();
    }
    wire_filters(&state);
    wire_alerts(&state);
    spawn_local(refresh_ai_intelligence_panel());
    schedule_ai_intelligence_refresh();
    let session_id = globe_session_id();
    GLOBE_SESSION_ID.with(|slot| *slot.borrow_mut() = Some(session_id.clone()));
    let push_state = state.clone();
    let push_session = session_id.clone();
    spawn_local(async move { push_globe_state(push_state, push_session).await });
    schedule_globe_state_sync(state.clone(), session_id.clone());
    connect_command_stream(state.clone(), session_id.clone());
    schedule_mcp_relay(session_id.clone());
    wire_auth(&state, &session_id);
    wire_sign_out(&state);
    wire_keys_modal();
    if let Some(storage) =
        web_sys::window().and_then(|window| window.local_storage().ok().flatten())
    {
        if let Ok(Some(saved)) = storage.get_item("wwv-theme") {
            if let Some(theme) = state::Theme::parse(&saved) {
                apply_theme(&state, theme);
            }
        } else {
            apply_theme(&state, state::Theme::Black);
        }
    }
    state.borrow_mut().search_history = read_search_history();
    wire_region_presets();
    wire_mobile_hud(&state);
    wire_horizontal_wheel_scroll(".region-presets");
    wire_horizontal_wheel_scroll(".config-tabs");
    wire_theme(&state);
    wire_search(&state);
    wire_camera_stats(&state);
    render_camera_stats(&state.borrow());
    if let Some(button) = document().get_element_by_id("errorToastDismiss") {
        let dismiss_state = state.clone();
        let onclick = Closure::<dyn FnMut()>::new(move || {
            dismiss_state.borrow_mut().store.error_toast_message = None;
            render_error_toast(&dismiss_state.borrow());
        });
        if let Some(element) = button.dyn_ref::<web_sys::HtmlElement>() {
            element.set_onclick(Some(onclick.as_ref().unchecked_ref()));
        }
        onclick.forget();
    }
    wire_bottom_panel(&state);
    wire_timeline(&state);
    wire_header_time_window(&state);
    render_timeline(&state.borrow());
    schedule_timeline_tick(state.clone());
    wire_main_stream_lifecycle(&state);
    connect(state);
}

#[cfg(test)]
mod tests {
    use super::{
        command_reconnect_delay_ms, normalize_ws_stream_url, DynamicPluginMeta, FrontendState,
    };
    use chrono::Utc;
    use wwv_core::GeoEntity;

    #[test]
    fn disable_default_rendering_suppresses_core_entity_stream() {
        let mut state = FrontendState::default();
        state.store.init_layer("custom-globe", true);
        state.store.entities_by_plugin.insert(
            "custom-globe".into(),
            vec![GeoEntity::new(
                "entity-1",
                "custom-globe",
                10.0,
                20.0,
                Utc::now(),
            )],
        );
        assert_eq!(state.entities().len(), 1);
        state.dynamic_plugins.insert(
            "custom-globe".into(),
            DynamicPluginMeta {
                disable_default_rendering: true,
                ..DynamicPluginMeta::default()
            },
        );
        assert!(state.entities().is_empty());
    }

    #[test]
    fn command_reconnect_backoff_matches_upstream_bounds() {
        assert_eq!(command_reconnect_delay_ms(0), 1_000);
        assert_eq!(command_reconnect_delay_ms(1), 2_000);
        assert_eq!(command_reconnect_delay_ms(4), 16_000);
        assert_eq!(command_reconnect_delay_ms(5), 30_000);
        assert_eq!(command_reconnect_delay_ms(10), 30_000);
    }

    #[test]
    fn test_normalize_ws_stream_url() {
        assert_eq!(
            normalize_ws_stream_url("https://engine.example.com/"),
            "wss://engine.example.com/stream"
        );
        assert_eq!(
            normalize_ws_stream_url("http://localhost:5000/stream"),
            "ws://localhost:5000/stream"
        );
        assert_eq!(
            normalize_ws_stream_url("wss://engine.example.com/stream"),
            "wss://engine.example.com/stream"
        );
    }
}
