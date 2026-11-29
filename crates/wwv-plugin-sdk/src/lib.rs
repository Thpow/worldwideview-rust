#![forbid(unsafe_code)]

//! Rust contract for WorldWideView-compatible plugins.
//!
//! The SDK intentionally separates declarative data plugins from executable
//! plugins. Declarative plugins can run with no custom code; executable plugins
//! implement [`DataPlugin`] and are hosted behind capability checks.

pub mod auth;
pub mod declarative;
pub mod loaders;
pub mod types;
pub mod world;

use async_trait::async_trait;
use wwv_core::GeoEntity;

pub use auth::*;
pub use declarative::DeclarativePlugin;
pub use types::*;
pub use world::*;
pub use wwv_core::{
    DataSourceAuth, DataSourceConfig, FieldMapping, LocalDataSourceDeclaration, McpToolDeclaration,
    PluginCategory, PluginCompatibility, PluginFormat, PluginManifest, PluginRequirements,
    PluginType, RenderingConfig, TrustTier,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PluginPermission {
    OwnData,
    ReadLayer(String),
    DetailPanel,
    Sidebar,
    Toolbar,
    Settings,
    GlobeOverlay,
    GlobeCamera,
    StorageRead,
    StorageWrite,
    NetworkFetch,
}

impl PluginPermission {
    pub fn as_capability(&self) -> String {
        match self {
            Self::OwnData => "data:own".into(),
            Self::ReadLayer(layer) => format!("data:read:{layer}"),
            Self::DetailPanel => "ui:detail-panel".into(),
            Self::Sidebar => "ui:sidebar".into(),
            Self::Toolbar => "ui:toolbar".into(),
            Self::Settings => "ui:settings".into(),
            Self::GlobeOverlay => "globe:overlay".into(),
            Self::GlobeCamera => "globe:camera".into(),
            Self::StorageRead => "storage:read".into(),
            Self::StorageWrite => "storage:write".into(),
            Self::NetworkFetch => "network:fetch".into(),
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum PluginError {
    #[error("manifest validation failed: {0}")]
    InvalidManifest(String),
    #[error("plugin fetch failed: {0}")]
    Fetch(String),
    #[error("plugin is missing required capability `{0}`")]
    MissingCapability(String),
}

#[async_trait]
pub trait DataPlugin: Send + Sync {
    fn manifest(&self) -> &PluginManifest;

    async fn fetch_entities(&self) -> Result<Vec<GeoEntity>, PluginError>;

    fn validate(&self) -> Result<(), PluginError> {
        self.manifest()
            .validate()
            .map_err(|err| PluginError::InvalidManifest(err.to_string()))
    }

    fn require_capability(&self, permission: PluginPermission) -> Result<(), PluginError> {
        let capability = permission.as_capability();
        if self
            .manifest()
            .capabilities
            .iter()
            .any(|granted| granted == &capability)
        {
            Ok(())
        } else {
            Err(PluginError::MissingCapability(capability))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wwv_core::{PluginFormat, PluginType, TrustTier};

    struct EmptyPlugin(PluginManifest);

    #[async_trait]
    impl DataPlugin for EmptyPlugin {
        fn manifest(&self) -> &PluginManifest {
            &self.0
        }

        async fn fetch_entities(&self) -> Result<Vec<GeoEntity>, PluginError> {
            Ok(vec![])
        }
    }

    #[test]
    fn capability_round_trip() {
        assert_eq!(
            PluginPermission::ReadLayer("aviation".into()).as_capability(),
            "data:read:aviation"
        );
    }

    #[test]
    fn missing_capability_is_detected() {
        let plugin = EmptyPlugin(PluginManifest {
            id: "test".into(),
            name: "Test".into(),
            version: "0.1.0".into(),
            description: None,
            plugin_type: PluginType::DataLayer,
            format: PluginFormat::Declarative,
            trust: TrustTier::Unverified,
            capabilities: vec![],
            category: wwv_core::PluginCategory::Custom,
            icon: None,
            compatibility: None,
            requires: None,
            data_source: None,
            field_mapping: None,
            data_file: None,
            rendering: None,
            entry: None,
            assets: vec![],
            extends: vec![],
            mcp_tools: vec![],
            mcp_capabilities: vec![],
            local_data: vec![],
            source_metadata: None,
        });
        assert!(plugin
            .require_capability(PluginPermission::NetworkFetch)
            .is_err());
    }
}
