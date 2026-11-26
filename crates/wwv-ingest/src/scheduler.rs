use crate::EntitySource;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Semaphore;
use tokio::task::JoinHandle;
use tracing::{error, info};
use wwv_core::{DataBus, EntityStore, LayerEvent, SeederHealth};

pub struct SourceRegistration {
    pub source: Arc<dyn EntitySource>,
    pub interval: Duration,
    /// Disabled registrations still contribute manifests/catalog metadata but are
    /// not polled when the scheduler starts. This lets large source catalogs be
    /// discoverable without imposing hundreds of upstream requests by default.
    pub enabled: bool,
}

impl SourceRegistration {
    pub fn new(source: impl EntitySource + 'static, interval: Duration) -> Self {
        Self {
            source: Arc::new(source),
            interval,
            enabled: true,
        }
    }

    pub fn with_enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
}

#[derive(Default)]
pub struct IngestScheduler {
    registrations: Vec<SourceRegistration>,
}

impl IngestScheduler {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&mut self, registration: SourceRegistration) {
        self.registrations.push(registration);
    }

    pub fn manifests(&self) -> Vec<wwv_core::PluginManifest> {
        self.registrations
            .iter()
            .map(|registration| registration.source.manifest().clone())
            .collect()
    }

    pub fn start(self, store: EntityStore, bus: DataBus) -> Vec<JoinHandle<()>> {
        let concurrency = std::env::var("WWV_INGEST_CONCURRENCY")
            .ok()
            .and_then(|value| value.parse::<usize>().ok())
            .filter(|value| *value > 0)
            .unwrap_or(8);
        let fetch_permits = Arc::new(Semaphore::new(concurrency));
        self.registrations
            .into_iter()
            .filter(|registration| registration.enabled)
            .map(|registration| {
                let store = store.clone();
                let bus = bus.clone();
                let fetch_permits = fetch_permits.clone();
                tokio::spawn(async move {
                    let layer_id = registration.source.layer_id().to_owned();
                    let mut hasher = DefaultHasher::new();
                    layer_id.hash(&mut hasher);
                    let interval_ms =
                        registration.interval.as_millis().min(u64::MAX as u128) as u64;
                    let stagger_ms = (hasher.finish() % 30_000).min(interval_ms / 10);
                    if stagger_ms > 0 {
                        tokio::time::sleep(Duration::from_millis(stagger_ms)).await;
                    }
                    let expected_max_age_ms = interval_ms.saturating_mul(2).saturating_add(1_000);
                    let mut health = SeederHealth {
                        interval_ms: Some(interval_ms),
                        expected_max_age_ms: Some(expected_max_age_ms),
                        ..SeederHealth::new(layer_id.clone())
                    };
                    let mut interval = tokio::time::interval(registration.interval);
                    loop {
                        interval.tick().await;
                        let permit = fetch_permits.clone().acquire_owned().await;
                        let result = registration.source.fetch_entities().await;
                        drop(permit);
                        match result {
                            Ok(entities) => {
                                let count = entities.len();
                                health.last_run = Some(chrono::Utc::now().timestamp_millis());
                                health.last_error = None;
                                health.stale = false;
                                bus.publish(LayerEvent::seeder_health(
                                    layer_id.clone(),
                                    health.clone(),
                                ));
                                store.replace_layer(&layer_id, entities.clone());
                                bus.publish(LayerEvent::snapshot(layer_id.clone(), entities));
                                info!(layer = %layer_id, count, "ingested entity snapshot");
                            }
                            Err(err) => {
                                health.failure_count = health.failure_count.saturating_add(1);
                                health.last_error = Some(err.to_string());
                                health.stale = health.last_run.is_none_or(|last_run| {
                                    chrono::Utc::now().timestamp_millis() - last_run
                                        > expected_max_age_ms as i64
                                });
                                bus.publish(LayerEvent::seeder_health(
                                    layer_id.clone(),
                                    health.clone(),
                                ));
                                error!(layer = %layer_id, error = %err, "source ingestion failed");
                                bus.publish(LayerEvent::error(layer_id.clone(), err.to_string()));
                            }
                        }
                    }
                })
            })
            .collect()
    }
}
