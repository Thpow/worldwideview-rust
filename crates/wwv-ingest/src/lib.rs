pub mod iss;
pub mod scheduler;
pub mod usgs;

use async_trait::async_trait;
use wwv_core::{GeoEntity, PluginManifest};

pub use iss::IssPositionSource;
pub use scheduler::{IngestScheduler, SourceRegistration};
pub use usgs::UsgsEarthquakeSource;

#[derive(Debug, thiserror::Error)]
pub enum IngestError {
    #[error("HTTP request failed: {0}")]
    Http(#[from] reqwest::Error),
    #[error("source payload malformed: {0}")]
    Malformed(String),
}

#[async_trait]
pub trait EntitySource: Send + Sync {
    fn manifest(&self) -> &PluginManifest;
    async fn fetch_entities(&self) -> Result<Vec<GeoEntity>, IngestError>;

    fn layer_id(&self) -> &str {
        &self.manifest().id
    }
}
