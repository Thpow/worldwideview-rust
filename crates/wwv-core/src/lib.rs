pub mod bus;
pub mod entity;
pub mod manifest;
pub mod spatial;
pub mod store;

pub use bus::{DataBus, LayerEvent};
pub use entity::{EntityKind, GeoEntity, GeoPosition};
pub use manifest::{
    DataSourceConfig, FieldMapping, LocalDataSourceDeclaration, McpToolDeclaration, PluginCategory,
    PluginFormat, PluginManifest, PluginType, RenderingConfig, TrustTier,
};
pub use spatial::{haversine_meters, BoundingBox};
pub use store::{EntityStore, EntitySummary};
