use crate::support::builtin_manifest;
use crate::{EntitySource, IngestError};
use async_trait::async_trait;
use chrono::Utc;
use wwv_core::{GeoEntity, PluginCategory, PluginManifest};

/// Deterministic synthetic entity source for load and capacity testing.
/// Not registered by default; `wwv-server` registers it only when the
/// `WWV_LOADTEST_ENTITIES` environment variable is set, so production
/// deployments are unaffected.
pub struct SyntheticLoadSource {
    manifest: PluginManifest,
    entity_count: usize,
}

impl SyntheticLoadSource {
    pub fn new(entity_count: usize) -> Self {
        Self {
            manifest: builtin_manifest(
                "synthetic.load-test",
                "Synthetic Load Test",
                "Deterministic synthetic entities for load and capacity testing",
                PluginCategory::Custom,
                "about:blank",
                3_600_000,
                "synthetic",
                "#64748b",
                entity_count.min(u32::MAX as usize) as u32,
            ),
            entity_count,
        }
    }
}

#[async_trait]
impl EntitySource for SyntheticLoadSource {
    fn manifest(&self) -> &PluginManifest {
        &self.manifest
    }

    async fn fetch_entities(&self) -> Result<Vec<GeoEntity>, IngestError> {
        let now = Utc::now();
        // Fibonacci-style lattice spread across the globe: uniform
        // coverage so region queries, search, and rendering exercise
        // real spatial paths rather than a single collapsed point.
        let entities = (0..self.entity_count)
            .map(|index| {
                let mut entity = GeoEntity::new(
                    format!("synthetic.load-test-{index}"),
                    "synthetic.load-test",
                    (((index * 31) % 180) as f64) - 90.0,
                    (((index * 47) % 360) as f64) - 180.0,
                    now,
                );
                entity.label = Some(format!("Synthetic Entity {index}"));
                entity
            })
            .collect();
        Ok(entities)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn generates_requested_entity_count_with_unique_ids() {
        let source = SyntheticLoadSource::new(1_000);
        let entities = source.fetch_entities().await.unwrap();
        assert_eq!(entities.len(), 1_000);
        let unique: std::collections::HashSet<_> =
            entities.iter().map(|entity| &entity.id).collect();
        assert_eq!(unique.len(), 1_000);
        assert!(entities
            .iter()
            .all(|entity| (-90.0..=90.0).contains(&entity.latitude)
                && (-180.0..=180.0).contains(&entity.longitude)));
        assert_eq!(source.manifest().id, "synthetic.load-test");
    }
}
