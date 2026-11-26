use crate::EntitySource;
use std::sync::Arc;
use std::time::Duration;
use tokio::task::JoinHandle;
use tracing::{error, info};
use wwv_core::{DataBus, EntityStore, LayerEvent};

pub struct SourceRegistration {
    pub source: Arc<dyn EntitySource>,
    pub interval: Duration,
}

impl SourceRegistration {
    pub fn new(source: impl EntitySource + 'static, interval: Duration) -> Self {
        Self {
            source: Arc::new(source),
            interval,
        }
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
        self.registrations
            .into_iter()
            .map(|registration| {
                let store = store.clone();
                let bus = bus.clone();
                tokio::spawn(async move {
                    let layer_id = registration.source.layer_id().to_owned();
                    let mut interval = tokio::time::interval(registration.interval);
                    loop {
                        interval.tick().await;
                        match registration.source.fetch_entities().await {
                            Ok(entities) => {
                                let count = entities.len();
                                store.replace_layer(&layer_id, entities.clone());
                                bus.publish(LayerEvent::snapshot(layer_id.clone(), entities));
                                info!(layer = %layer_id, count, "ingested entity snapshot");
                            }
                            Err(err) => {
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
