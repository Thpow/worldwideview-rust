//! Direct Rust translation of the upstream Zustand state-slice semantics.
//!
//! Zustand exposes mutator functions over one combined store. Rust represents
//! the same combined state as `AppStore` and the same mutators as methods.

use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::BTreeMap;
use wwv_core::GeoEntity;

use wwv_core::filters::FilterValue;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeWindow {
    OneHour,
    SixHours,
    TwentyFourHours,
    FortyEightHours,
    SevenDays,
}

impl TimeWindow {
    pub fn duration(self) -> Duration {
        match self {
            Self::OneHour => Duration::hours(1),
            Self::SixHours => Duration::hours(6),
            Self::TwentyFourHours => Duration::hours(24),
            Self::FortyEightHours => Duration::hours(48),
            Self::SevenDays => Duration::days(7),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct TimeRange {
    pub start: DateTime<Utc>,
    pub end: DateTime<Utc>,
}

pub fn time_range_for(window: TimeWindow, now: DateTime<Utc>) -> TimeRange {
    TimeRange {
        start: now - window.duration(),
        end: now,
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LayerState {
    pub enabled: bool,
    pub entity_count: usize,
    pub loading: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fetched_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub budget_cap: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rendered_count: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub budget_exceeded: Option<bool>,
}

impl Default for LayerState {
    fn default() -> Self {
        Self {
            enabled: false,
            entity_count: 0,
            loading: false,
            fetched_at: None,
            budget_cap: None,
            rendered_count: None,
            budget_exceeded: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Theme {
    Dark,
    Light,
    Legacy,
    Black,
    Tactical,
}

impl Theme {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Dark => "dark",
            Self::Light => "light",
            Self::Legacy => "legacy",
            Self::Black => "black",
            Self::Tactical => "tactical",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "dark" => Some(Self::Dark),
            "light" => Some(Self::Light),
            "legacy" => Some(Self::Legacy),
            "black" => Some(Self::Black),
            "tactical" => Some(Self::Tactical),
            _ => None,
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Dark => Self::Tactical,
            Self::Tactical => Self::Black,
            Self::Black => Self::Light,
            Self::Light => Self::Legacy,
            Self::Legacy => Self::Dark,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigTab {
    Intel,
    Filters,
    Cache,
    Overlay,
    ApiKeys,
    Alerts,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MobilePanel {
    Left,
    Right,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FloatingStream {
    pub id: String,
    pub stream_url: String,
    pub is_iframe: bool,
    pub label: String,
    pub position: ScreenPosition,
    pub size: StreamSize,
    pub is_minimized: Option<bool>,
    pub stream_type: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScreenPosition {
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StreamSize {
    pub width: f64,
    pub height: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ExperimentalFeatures {
    pub predictive_loading: bool,
    pub realtime_streaming: bool,
    pub clustering_enabled: bool,
    pub show_timeline_highlight: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DataConfig {
    pub polling_intervals: BTreeMap<String, u64>,
    pub cache_enabled: bool,
    pub cache_max_age: u64,
    pub max_concurrent_requests: u32,
    pub retry_attempts: u32,
    pub experimental_features: ExperimentalFeatures,
    pub plugin_settings: BTreeMap<String, Map<String, Value>>,
    pub license_key: Option<String>,
    pub active_tier: String,
}

impl Default for DataConfig {
    fn default() -> Self {
        Self {
            polling_intervals: BTreeMap::new(),
            cache_enabled: true,
            cache_max_age: 3_600_000,
            max_concurrent_requests: 5,
            retry_attempts: 3,
            experimental_features: ExperimentalFeatures {
                predictive_loading: false,
                realtime_streaming: false,
                clustering_enabled: true,
                show_timeline_highlight: true,
            },
            plugin_settings: BTreeMap::new(),
            license_key: None,
            active_tier: "free".into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MapConfig {
    pub show_fps: bool,
    pub resolution_scale: f64,
    pub anti_aliasing: String,
    pub max_screen_space_error: u32,
    pub shadows_enabled: bool,
    pub enable_lighting: bool,
    pub base_layer_id: String,
    pub fallback_layer_id: Option<String>,
    pub scene_mode: u8,
    pub show_osm_buildings: bool,
    pub weather_overlay: Option<String>,
}

impl Default for MapConfig {
    fn default() -> Self {
        Self {
            show_fps: false,
            resolution_scale: 1.0,
            anti_aliasing: "fxaa".into(),
            max_screen_space_error: 32,
            shadows_enabled: false,
            enable_lighting: false,
            base_layer_id: resolve_default_base_layer_id(None, None),
            fallback_layer_id: None,
            scene_mode: 3,
            show_osm_buildings: true,
            weather_overlay: None,
        }
    }
}

pub fn resolve_default_base_layer_id(stored: Option<&str>, env_key: Option<&str>) -> String {
    if let Some(stored) = stored {
        return stored.to_owned();
    }
    if env_key.is_some_and(|key| key.len() >= 20) {
        "google-3d".into()
    } else {
        "bing-aerial".into()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct FavoriteItem {
    pub id: String,
    pub plugin_id: String,
    pub label: String,
    pub plugin_name: String,
    pub icon: Option<String>,
    pub last_seen: i64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SeederHealth {
    pub plugin_id: String,
    pub last_run: Option<i64>,
    pub last_error: Option<String>,
    pub failure_count: u64,
    pub interval_ms: Option<u64>,
    pub cron: Option<String>,
    pub expected_max_age_ms: Option<u64>,
    pub stale: bool,
}

impl SeederHealth {
    pub fn normalize(plugin_id: &str, raw: &Value) -> Self {
        Self {
            plugin_id: plugin_id.to_owned(),
            last_run: raw.get("lastRun").and_then(Value::as_i64),
            last_error: raw
                .get("lastError")
                .and_then(Value::as_str)
                .map(str::to_owned),
            failure_count: raw.get("failureCount").and_then(Value::as_u64).unwrap_or(0),
            interval_ms: raw.get("intervalMs").and_then(Value::as_u64),
            cron: raw.get("cron").and_then(Value::as_str).map(str::to_owned),
            expected_max_age_ms: raw.get("expectedMaxAgeMs").and_then(Value::as_u64),
            stale: raw.get("stale").and_then(Value::as_bool).unwrap_or(false),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct AlertToastItem {
    pub id: String,
    pub rule_name: String,
    pub plugin_id: String,
    pub entity_label: String,
    pub fired_at: i64,
}

#[derive(Debug, Clone)]
pub struct AppStore {
    // globe slice
    pub camera_lat: f64,
    pub camera_lon: f64,
    pub camera_alt: f64,
    pub camera_heading: f64,
    pub camera_pitch: f64,
    pub camera_roll: f64,
    pub is_animating: bool,
    pub fps: f64,
    // layers slice
    pub layers: BTreeMap<String, LayerState>,
    // timeline slice
    pub current_time: DateTime<Utc>,
    pub time_window: TimeWindow,
    pub time_range: TimeRange,
    pub is_playing: bool,
    pub playback_speed: f64,
    pub is_playback_mode: bool,
    pub playback_time: i64,
    pub timeline_availability: BTreeMap<String, Vec<(i64, i64)>>,
    // ui slice
    pub theme: Theme,
    pub left_sidebar_open: bool,
    pub right_sidebar_open: bool,
    pub config_panel_open: bool,
    pub filter_panel_open: bool,
    pub selected_entity: Option<GeoEntity>,
    pub hovered_entity: Option<GeoEntity>,
    pub hovered_screen_position: Option<ScreenPosition>,
    pub locked_entity_id: Option<String>,
    pub floating_streams: Vec<FloatingStream>,
    pub active_config_tab: ConfigTab,
    pub highlight_layer_id: Option<String>,
    pub open_mobile_panel: Option<MobilePanel>,
    pub mobile_right_panel_glow: bool,
    pub feedback_dialog_open: bool,
    pub active_bottom_panel: Option<String>,
    pub bottom_panel_height: u32,
    pub error_toast_message: Option<String>,
    // filter/data/config/favorites/alert-health slices
    pub filters: BTreeMap<String, BTreeMap<String, FilterValue>>,
    pub entities_by_plugin: BTreeMap<String, Vec<GeoEntity>>,
    pub data_config: DataConfig,
    pub map_config: MapConfig,
    pub favorites: Vec<FavoriteItem>,
    pub alert_unread_count: usize,
    pub alert_toasts: Vec<AlertToastItem>,
    pub seeder_health: BTreeMap<String, SeederHealth>,
}

impl Default for AppStore {
    fn default() -> Self {
        let now = Utc::now();
        Self {
            camera_lat: 20.0,
            camera_lon: 0.0,
            camera_alt: 20_000_000.0,
            camera_heading: 0.0,
            camera_pitch: -90.0,
            camera_roll: 0.0,
            is_animating: false,
            fps: 0.0,
            layers: BTreeMap::new(),
            current_time: now,
            time_window: TimeWindow::TwentyFourHours,
            time_range: time_range_for(TimeWindow::TwentyFourHours, now),
            is_playing: false,
            playback_speed: 1.0,
            is_playback_mode: false,
            playback_time: now.timestamp_millis(),
            timeline_availability: BTreeMap::new(),
            theme: Theme::Black,
            left_sidebar_open: true,
            right_sidebar_open: false,
            config_panel_open: true,
            filter_panel_open: false,
            selected_entity: None,
            hovered_entity: None,
            hovered_screen_position: None,
            locked_entity_id: None,
            floating_streams: vec![],
            active_config_tab: ConfigTab::Filters,
            highlight_layer_id: None,
            open_mobile_panel: None,
            mobile_right_panel_glow: false,
            feedback_dialog_open: false,
            active_bottom_panel: None,
            bottom_panel_height: 220,
            error_toast_message: None,
            filters: BTreeMap::new(),
            entities_by_plugin: BTreeMap::new(),
            data_config: DataConfig::default(),
            map_config: MapConfig::default(),
            favorites: vec![],
            alert_unread_count: 0,
            alert_toasts: vec![],
            seeder_health: BTreeMap::new(),
        }
    }
}

impl AppStore {
    pub fn set_fps(&mut self, fps: u32) {
        self.fps = f64::from(fps);
    }

    pub fn set_camera_position(
        &mut self,
        lat: f64,
        lon: f64,
        alt: f64,
        heading: f64,
        pitch: f64,
        roll: f64,
    ) {
        self.camera_lat = lat;
        self.camera_lon = lon;
        self.camera_alt = alt;
        self.camera_heading = heading;
        self.camera_pitch = pitch;
        self.camera_roll = roll;
    }

    pub fn init_layer(&mut self, plugin_id: &str, default_enabled: bool) {
        self.layers
            .entry(plugin_id.to_owned())
            .or_insert_with(|| LayerState {
                enabled: default_enabled,
                ..LayerState::default()
            });
    }

    pub fn toggle_layer(&mut self, plugin_id: &str) {
        let layer = self.layers.entry(plugin_id.to_owned()).or_default();
        layer.enabled = !layer.enabled;
    }

    pub fn set_entity_count(&mut self, plugin_id: &str, count: usize) {
        self.layers
            .entry(plugin_id.to_owned())
            .or_default()
            .entity_count = count;
    }

    pub fn set_layer_loading(&mut self, plugin_id: &str, loading: bool) {
        self.layers.entry(plugin_id.to_owned()).or_default().loading = loading;
    }

    pub fn set_layer_fetched_at(&mut self, plugin_id: &str, fetched_at: Option<String>) {
        self.layers
            .entry(plugin_id.to_owned())
            .or_default()
            .fetched_at = fetched_at;
    }

    pub fn set_layer_enabled(&mut self, plugin_id: &str, enabled: bool) {
        self.layers.entry(plugin_id.to_owned()).or_default().enabled = enabled;
    }

    /// Shared upstream layer activation semantics: disabling a layer stops its
    /// lifecycle, clears its entities, and clears hover/selection for that layer.
    pub fn set_layer_active(&mut self, plugin_id: &str, enabled: bool) {
        self.set_layer_enabled(plugin_id, enabled);
        if !enabled {
            self.clear_entities(plugin_id);
            self.set_entity_count(plugin_id, 0);
            if self
                .hovered_entity
                .as_ref()
                .is_some_and(|entity| entity.plugin_id == plugin_id)
            {
                self.hovered_entity = None;
                self.hovered_screen_position = None;
            }
            if self
                .selected_entity
                .as_ref()
                .is_some_and(|entity| entity.plugin_id == plugin_id)
            {
                self.set_selected_entity(None);
            }
        }
    }

    pub fn remove_layer(&mut self, plugin_id: &str) {
        self.layers.remove(plugin_id);
    }

    pub fn set_time_window(&mut self, window: TimeWindow) {
        self.time_window = window;
        self.time_range = time_range_for(window, Utc::now());
    }

    pub fn set_timeline_availability(&mut self, plugin_id: &str, availability: Vec<(i64, i64)>) {
        self.timeline_availability
            .insert(plugin_id.to_owned(), availability);
    }

    pub fn set_filter(&mut self, plugin_id: &str, filter_id: &str, value: FilterValue) {
        self.filters
            .entry(plugin_id.to_owned())
            .or_default()
            .insert(filter_id.to_owned(), value);
    }

    pub fn clear_filters(&mut self, plugin_id: &str) {
        self.filters.remove(plugin_id);
    }

    pub fn clear_all_filters(&mut self) {
        self.filters.clear();
    }

    pub fn set_active_bottom_panel(&mut self, panel: Option<String>) {
        self.active_bottom_panel = panel;
    }

    pub fn set_bottom_panel_height(&mut self, height: u32) {
        self.bottom_panel_height = height;
    }

    pub fn set_entities(&mut self, plugin_id: &str, entities: Vec<GeoEntity>) {
        if self
            .selected_entity
            .as_ref()
            .is_some_and(|selected| selected.plugin_id == plugin_id)
        {
            let selected_id = self
                .selected_entity
                .as_ref()
                .map(|entity| entity.id.clone());
            if let Some(fresh) = entities
                .iter()
                .find(|entity| Some(&entity.id) == selected_id.as_ref())
            {
                self.selected_entity = Some(fresh.clone());
            }
        }
        self.entities_by_plugin
            .insert(plugin_id.to_owned(), entities);
    }

    pub fn clear_entities(&mut self, plugin_id: &str) {
        self.entities_by_plugin.remove(plugin_id);
    }

    pub fn get_all_entities(&self) -> Vec<GeoEntity> {
        self.entities_by_plugin
            .values()
            .flatten()
            .cloned()
            .collect()
    }

    pub fn set_polling_interval(&mut self, plugin_id: &str, interval_ms: u64) {
        self.data_config
            .polling_intervals
            .insert(plugin_id.to_owned(), interval_ms);
    }

    pub fn update_plugin_settings(&mut self, plugin_id: &str, settings: Map<String, Value>) {
        self.data_config
            .plugin_settings
            .entry(plugin_id.to_owned())
            .or_default()
            .extend(settings);
    }

    pub fn toggle_theme(&mut self) {
        self.theme = self.theme.next();
    }

    pub fn set_theme(&mut self, theme: Theme) {
        self.theme = theme;
    }

    pub fn set_selected_entity(&mut self, entity: Option<GeoEntity>) {
        let selected = entity.is_some();
        self.selected_entity = entity;
        if selected {
            self.right_sidebar_open = true;
            self.config_panel_open = true;
            self.mobile_right_panel_glow = true;
            self.active_config_tab = ConfigTab::Intel;
        } else {
            self.open_mobile_panel = None;
        }
    }

    pub fn add_floating_stream(&mut self, mut stream: FloatingStream) {
        if self
            .floating_streams
            .iter()
            .any(|existing| existing.id == stream.id)
        {
            return;
        }
        let offset = 100.0 + self.floating_streams.len() as f64 * 20.0;
        stream.position = ScreenPosition {
            x: offset,
            y: offset,
        };
        stream.size = StreamSize {
            width: 400.0,
            height: 260.0,
        };
        self.floating_streams.push(stream);
    }

    pub fn remove_floating_stream(&mut self, id: &str) {
        self.floating_streams.retain(|stream| stream.id != id);
    }

    pub fn update_floating_stream(
        &mut self,
        id: &str,
        position: Option<ScreenPosition>,
        size: Option<StreamSize>,
    ) {
        if let Some(stream) = self
            .floating_streams
            .iter_mut()
            .find(|stream| stream.id == id)
        {
            if let Some(position) = position {
                stream.position = position;
            }
            if let Some(size) = size {
                stream.size = size;
            }
        }
    }

    pub fn toggle_left_sidebar(&mut self) {
        self.left_sidebar_open = !self.left_sidebar_open;
    }

    pub fn toggle_config_panel(&mut self) {
        self.config_panel_open = !self.config_panel_open;
    }

    pub fn set_open_mobile_panel(&mut self, panel: Option<MobilePanel>) {
        self.open_mobile_panel = if self.open_mobile_panel == panel {
            None
        } else {
            panel
        };
        if panel == Some(MobilePanel::Right) {
            self.mobile_right_panel_glow = false;
        }
    }

    pub fn add_favorite(
        &mut self,
        entity: &GeoEntity,
        plugin_name: &str,
        icon: Option<String>,
        now_ms: i64,
    ) -> bool {
        if self
            .favorites
            .iter()
            .any(|favorite| favorite.id == entity.id)
        {
            return false;
        }
        self.favorites.push(FavoriteItem {
            id: entity.id.clone(),
            plugin_id: entity.plugin_id.clone(),
            label: entity.label.clone().unwrap_or_else(|| entity.id.clone()),
            plugin_name: plugin_name.to_owned(),
            icon,
            last_seen: now_ms,
        });
        true
    }

    pub fn remove_favorite(&mut self, id: &str) {
        self.favorites.retain(|favorite| favorite.id != id);
    }

    pub fn update_seeder_health(&mut self, plugin_id: &str, patch: Value) {
        let mut merged = self
            .seeder_health
            .get(plugin_id)
            .map(|health| {
                serde_json::json!({
                    "lastRun": health.last_run,
                    "lastError": health.last_error,
                    "failureCount": health.failure_count,
                    "intervalMs": health.interval_ms,
                    "cron": health.cron,
                    "expectedMaxAgeMs": health.expected_max_age_ms,
                    "stale": health.stale,
                })
            })
            .unwrap_or_else(|| serde_json::json!({}));
        if let (Some(base), Some(update)) = (merged.as_object_mut(), patch.as_object()) {
            for (key, value) in update {
                base.insert(key.clone(), value.clone());
            }
        }
        self.seeder_health.insert(
            plugin_id.to_owned(),
            SeederHealth::normalize(plugin_id, &merged),
        );
    }

    pub fn handle_alert_fired(
        &mut self,
        rule_name: &str,
        plugin_id: &str,
        entity: &GeoEntity,
        sequence: u64,
        now_ms: i64,
    ) {
        let label = entity
            .label
            .clone()
            .or_else(|| {
                entity
                    .properties
                    .get("place")
                    .and_then(Value::as_str)
                    .map(str::to_owned)
            })
            .filter(|label| !label.is_empty())
            .unwrap_or_else(|| entity.id.clone());
        self.alert_toasts.push(AlertToastItem {
            id: format!("alert-toast-{sequence}-{now_ms}"),
            rule_name: rule_name.to_owned(),
            plugin_id: plugin_id.to_owned(),
            entity_label: label,
            fired_at: now_ms,
        });
        if self.alert_toasts.len() > 4 {
            let excess = self.alert_toasts.len() - 4;
            self.alert_toasts.drain(0..excess);
        }
        self.alert_unread_count += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn entity(id: &str, plugin_id: &str) -> GeoEntity {
        GeoEntity::new(
            id,
            plugin_id,
            1.0,
            2.0,
            Utc.timestamp_opt(1_700_000_000, 0).unwrap(),
        )
    }

    #[test]
    fn default_base_layer_matches_upstream_rule() {
        assert_eq!(
            resolve_default_base_layer_id(Some("custom"), None),
            "custom"
        );
        assert_eq!(
            resolve_default_base_layer_id(None, Some("12345678901234567890")),
            "google-3d"
        );
        assert_eq!(resolve_default_base_layer_id(None, None), "bing-aerial");
    }

    #[test]
    fn layer_initialization_and_toggle_match_upstream() {
        let mut store = AppStore::default();
        store.init_layer("p2", true);
        assert!(store.layers["p2"].enabled);
        store.toggle_layer("p2");
        assert!(!store.layers["p2"].enabled);
    }

    #[test]
    fn entities_refresh_selected_entity() {
        let mut store = AppStore::default();
        store.set_selected_entity(Some(entity("1", "p1")));
        let mut fresh = entity("1", "p1");
        fresh.label = Some("New Name".into());
        store.set_entities("p1", vec![fresh]);
        assert_eq!(
            store.selected_entity.unwrap().label.as_deref(),
            Some("New Name")
        );
    }

    #[test]
    fn theme_cycle_and_mobile_panel_match_upstream() {
        let mut store = AppStore::default();
        assert_eq!(store.theme, Theme::Black);
        store.toggle_theme();
        assert_eq!(store.theme, Theme::Light);
        store.set_open_mobile_panel(Some(MobilePanel::Right));
        assert_eq!(store.open_mobile_panel, Some(MobilePanel::Right));
        store.set_open_mobile_panel(Some(MobilePanel::Right));
        assert_eq!(store.open_mobile_panel, None);
    }

    #[test]
    fn filters_and_health_normalization_match_upstream() {
        let mut store = AppStore::default();
        store.set_filter("p1", "f1", FilterValue::Boolean { value: true });
        assert!(store.filters["p1"].contains_key("f1"));
        store.clear_filters("p1");
        assert!(!store.filters.contains_key("p1"));
        store.update_seeder_health(
            "p1",
            serde_json::json!({"failureCount": 2, "stale": true, "ignored": 1}),
        );
        let health = &store.seeder_health["p1"];
        assert_eq!(health.failure_count, 2);
        assert!(health.stale);
    }
}
