//! Rust translation of the upstream `WorldPlugin` lifecycle and host context.

use crate::types::{
    AlertFieldDefinition, CesiumEntityOptions, FilterDefinition, LayerConfig, LegendItem,
    SelectionBehavior, ServerPluginConfig, StreamPayload, TimeRange,
};
use crate::PluginError;
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::sync::Arc;
use wwv_core::GeoEntity;

pub type DataUpdateCallback = Arc<dyn Fn(Vec<GeoEntity>) + Send + Sync>;
pub type ErrorCallback = Arc<dyn Fn(PluginError) + Send + Sync>;
pub type EngineUrlCallback = Arc<dyn Fn() -> String + Send + Sync>;
pub type SettingsCallback = Arc<dyn Fn(&str) -> Option<Value> + Send + Sync>;
pub type PlaybackModeCallback = Arc<dyn Fn() -> bool + Send + Sync>;
pub type CurrentTimeCallback = Arc<dyn Fn() -> DateTime<Utc> + Send + Sync>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Edition {
    Local,
    Cloud,
    Demo,
}

/// Host-provided plugin execution context. Function-valued upstream context
/// properties are represented as sharable callbacks; the wire-visible data and
/// semantics are unchanged.
#[derive(Clone)]
pub struct PluginContext {
    pub api_base_url: String,
    pub get_engine_url: EngineUrlCallback,
    pub env: BTreeMap<String, String>,
    pub edition: Edition,
    pub time_range: TimeRange,
    pub on_data_update: DataUpdateCallback,
    pub on_error: ErrorCallback,
    pub get_plugin_settings: SettingsCallback,
    pub is_playback_mode: PlaybackModeCallback,
    pub get_current_time: CurrentTimeCallback,
}

impl PluginContext {
    pub fn local_test(time_range: TimeRange) -> Self {
        Self {
            api_base_url: "http://localhost:5000".into(),
            get_engine_url: Arc::new(|| "http://localhost:5000".into()),
            env: BTreeMap::new(),
            edition: Edition::Local,
            time_range,
            on_data_update: Arc::new(|_| {}),
            on_error: Arc::new(|_| {}),
            get_plugin_settings: Arc::new(|_| None),
            is_playback_mode: Arc::new(|| false),
            get_current_time: Arc::new(Utc::now),
        }
    }
}

/// Core lifecycle interface every plugin implements. React-specific component
/// hooks from the browser SDK are intentionally outside this Rust trait until
/// the frontend itself is translated; data, rendering, filtering, alerting,
/// streaming, and MCP execution contracts are represented here.
#[async_trait]
pub trait WorldPlugin: Send + Sync {
    fn id(&self) -> &str;
    fn name(&self) -> &str;
    fn description(&self) -> &str;
    fn category(&self) -> &str;
    fn version(&self) -> &str;

    async fn initialize(&mut self, _ctx: PluginContext) -> Result<(), PluginError> {
        Ok(())
    }

    fn destroy(&mut self) {}

    async fn fetch(&self, time_range: &TimeRange) -> Result<Vec<GeoEntity>, PluginError>;

    fn get_polling_interval(&self) -> u64;
    fn get_layer_config(&self) -> LayerConfig;
    fn render_entity(&self, entity: &GeoEntity) -> CesiumEntityOptions;

    fn get_selection_behavior(&self, _entity: &GeoEntity) -> Option<SelectionBehavior> {
        None
    }

    fn get_server_config(&self) -> Option<ServerPluginConfig> {
        None
    }

    fn get_filter_definitions(&self) -> Vec<FilterDefinition> {
        vec![]
    }

    fn get_alert_definitions(&self) -> Vec<AlertFieldDefinition> {
        vec![]
    }

    fn get_legend(&self) -> Vec<LegendItem> {
        vec![]
    }

    fn requires_configuration(&self, _settings: Option<&Value>) -> bool {
        false
    }

    fn map_websocket_payload(
        &self,
        _payload: &StreamPayload,
        _existing_entities: Option<&[GeoEntity]>,
    ) -> Option<Vec<GeoEntity>> {
        None
    }

    async fn execute_mcp_tool(&self, tool_name: &str, _args: Value) -> Result<Value, PluginError> {
        Err(PluginError::Fetch(format!(
            "plugin does not implement MCP tool `{tool_name}`"
        )))
    }
}
