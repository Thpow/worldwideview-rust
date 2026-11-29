#![forbid(unsafe_code)]

#[cfg(not(target_arch = "wasm32"))]
pub mod bus;
pub mod entity;
pub mod filters;
pub mod globe_command;
pub mod health;
pub mod manifest;
pub mod spatial;
pub mod store;
pub mod time;
pub mod validation;

#[cfg(not(target_arch = "wasm32"))]
pub use bus::{DataBus, LayerEvent};
pub use entity::{Edition, GeoEntity, GeoPosition};
pub use health::SeederHealth;
pub use manifest::{
    parse_wwv_manifest_value, DataSourceAuth, DataSourceConfig, FieldMapping,
    LocalDataSourceDeclaration, McpToolDeclaration, PluginCategory, PluginCompatibility,
    PluginFormat, PluginManifest, PluginRequirements, PluginType, RenderingConfig, TrustTier,
};
pub use spatial::{haversine_meters, BoundingBox};
pub use store::{EntityStore, EntitySummary};
pub use time::{format_js_timestamp, serde_millis};
pub use validation::{validate_manifest_value, ValidationResult};
