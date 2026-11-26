//! Direct Rust translations of the upstream plugin SDK data contracts.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use wwv_core::GeoEntity;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TimeRange {
    pub start: DateTime<Utc>,
    pub end: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TimeWindow {
    #[serde(rename = "1h")]
    OneHour,
    #[serde(rename = "6h")]
    SixHours,
    #[serde(rename = "24h")]
    TwentyFourHours,
    #[serde(rename = "48h")]
    FortyEightHours,
    #[serde(rename = "7d")]
    SevenDays,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SnapshotEnvelope<T = Value> {
    pub source: String,
    #[serde(rename = "fetchedAt")]
    pub fetched_at: DateTime<Utc>,
    pub items: T,
    #[serde(rename = "totalCount")]
    pub total_count: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum StreamPayload {
    Entities(Vec<GeoEntity>),
    Snapshot(SnapshotEnvelope<Value>),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WsStreamPayload {
    #[serde(rename = "type")]
    pub payload_type: String,
    #[serde(rename = "pluginId", default, skip_serializing_if = "Option::is_none")]
    pub plugin_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub payload: Option<StreamPayload>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LayerConfig {
    pub color: String,
    #[serde(rename = "iconUrl", default, skip_serializing_if = "Option::is_none")]
    pub icon_url: Option<String>,
    #[serde(rename = "clusterEnabled")]
    pub cluster_enabled: bool,
    #[serde(rename = "clusterDistance")]
    pub cluster_distance: u32,
    #[serde(
        rename = "minZoomLevel",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub min_zoom_level: Option<u32>,
    #[serde(
        rename = "maxEntities",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub max_entities: Option<u32>,
    #[serde(
        rename = "disableDefaultRendering",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub disable_default_rendering: Option<bool>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct DistanceDisplayCondition {
    pub near: f64,
    pub far: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TrailOptions {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    #[serde(
        rename = "dashPattern",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub dash_pattern: Option<String>,
    #[serde(
        rename = "opacityFade",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub opacity_fade: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CesiumEntityOptions {
    #[serde(rename = "type")]
    pub entity_type: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<f64>,
    #[serde(rename = "iconUrl", default, skip_serializing_if = "Option::is_none")]
    pub icon_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rotation: Option<f64>,
    #[serde(
        rename = "outlineColor",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub outline_color: Option<String>,
    #[serde(
        rename = "outlineWidth",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub outline_width: Option<f64>,
    #[serde(rename = "labelText", default, skip_serializing_if = "Option::is_none")]
    pub label_text: Option<String>,
    #[serde(rename = "labelFont", default, skip_serializing_if = "Option::is_none")]
    pub label_font: Option<String>,
    #[serde(
        rename = "distanceDisplayCondition",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub distance_display_condition: Option<DistanceDisplayCondition>,
    #[serde(
        rename = "disableDepthTestDistance",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub disable_depth_test_distance: Option<f64>,
    #[serde(rename = "iconColor", default, skip_serializing_if = "Option::is_none")]
    pub icon_color: Option<String>,
    #[serde(rename = "iconScale", default, skip_serializing_if = "Option::is_none")]
    pub icon_scale: Option<f64>,
    #[serde(rename = "depthBias", default, skip_serializing_if = "Option::is_none")]
    pub depth_bias: Option<f64>,
    #[serde(rename = "modelUrl", default, skip_serializing_if = "Option::is_none")]
    pub model_url: Option<String>,
    #[serde(
        rename = "modelScale",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub model_scale: Option<f64>,
    #[serde(
        rename = "modelMinPixelSize",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub model_min_pixel_size: Option<f64>,
    #[serde(
        rename = "modelHeadingOffset",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub model_heading_offset: Option<f64>,
    #[serde(
        rename = "trailOptions",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub trail_options: Option<TrailOptions>,
    #[serde(
        rename = "disableManualHorizonCulling",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub disable_manual_horizon_culling: Option<bool>,
    #[serde(
        rename = "disableClustering",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub disable_clustering: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SelectionBehavior {
    #[serde(rename = "showTrail", default, skip_serializing_if = "Option::is_none")]
    pub show_trail: Option<bool>,
    #[serde(
        rename = "trailDurationSec",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub trail_duration_sec: Option<f64>,
    #[serde(
        rename = "trailStepSec",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub trail_step_sec: Option<f64>,
    #[serde(
        rename = "trailColor",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub trail_color: Option<String>,
    #[serde(
        rename = "flyToOffsetMultiplier",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub fly_to_offset_multiplier: Option<f64>,
    #[serde(
        rename = "flyToBaseDistance",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub fly_to_base_distance: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ServerPluginConfig {
    #[serde(rename = "apiBasePath")]
    pub api_base_path: String,
    #[serde(rename = "pollingIntervalMs")]
    pub polling_interval_ms: u64,
    #[serde(
        rename = "requiresAuth",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub requires_auth: Option<bool>,
    #[serde(
        rename = "historyEnabled",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub history_enabled: Option<bool>,
    #[serde(
        rename = "availabilityEnabled",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub availability_enabled: Option<bool>,
    #[serde(rename = "streamUrl", default, skip_serializing_if = "Option::is_none")]
    pub stream_url: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FilterSelectOption {
    pub value: String,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FilterRangeConfig {
    pub min: f64,
    pub max: f64,
    pub step: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FilterDefinition {
    pub id: String,
    pub label: String,
    #[serde(rename = "type")]
    pub filter_type: String,
    #[serde(rename = "propertyKey")]
    pub property_key: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub options: Option<Vec<FilterSelectOption>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub range: Option<FilterRangeConfig>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum FilterValue {
    Text { value: String },
    Select { values: Vec<String> },
    Range { min: f64, max: f64 },
    Boolean { value: bool },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AlertFieldType {
    Number,
    String,
    Boolean,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AlertOperator {
    Gt,
    Lt,
    Gte,
    Lte,
    Eq,
    Neq,
    Contains,
    Exists,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AlertFieldDefinition {
    pub key: String,
    pub label: String,
    #[serde(rename = "type")]
    pub field_type: AlertFieldType,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub operators: Option<Vec<AlertOperator>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AlertCondition {
    pub field: String,
    pub op: AlertOperator,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AlertRuleSnapshot {
    pub id: String,
    pub name: String,
    #[serde(rename = "pluginId")]
    pub plugin_id: String,
    pub condition: AlertCondition,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LegendItem {
    pub label: String,
    pub color: String,
    #[serde(rename = "filterId", default, skip_serializing_if = "Option::is_none")]
    pub filter_id: Option<String>,
    #[serde(
        rename = "filterValue",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub filter_value: Option<String>,
}

pub type PluginEnvironment = BTreeMap<String, String>;

/// Return a tagged datetime property, matching upstream `dtProp`.
pub fn dt_prop(iso: Option<&str>) -> Option<String> {
    iso.filter(|value| !value.is_empty())
        .map(|value| format!("datetime:{value}"))
}

/// Return a tagged URL property, matching upstream `urlProp`.
pub fn url_prop(href: Option<&str>) -> Option<String> {
    href.filter(|value| !value.is_empty())
        .map(|value| format!("url:{value}"))
}

/// Return a tagged image property, matching upstream `imageProp`.
pub fn image_prop(src: Option<&str>) -> Option<String> {
    src.filter(|value| !value.is_empty())
        .map(|value| format!("image:{value}"))
}

/// Return a tagged video property, matching upstream `videoProp`.
pub fn video_prop(href: Option<&str>) -> Option<String> {
    href.filter(|value| !value.is_empty())
        .map(|value| format!("video:{value}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tagged_property_helpers_match_upstream() {
        assert_eq!(
            dt_prop(Some("2026-06-01T05:00:00Z")).as_deref(),
            Some("datetime:2026-06-01T05:00:00Z")
        );
        assert_eq!(
            url_prop(Some("https://example.com")).as_deref(),
            Some("url:https://example.com")
        );
        assert_eq!(image_prop(None), None);
        assert_eq!(video_prop(Some("")).as_deref(), None);
    }

    #[test]
    fn filter_value_uses_upstream_tagged_shape() {
        let value = FilterValue::Range { min: 1.0, max: 5.0 };
        assert_eq!(
            serde_json::to_value(value).unwrap(),
            serde_json::json!({"type":"range","min":1.0,"max":5.0})
        );
    }
}
