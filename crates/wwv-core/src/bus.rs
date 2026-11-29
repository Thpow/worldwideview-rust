use crate::{GeoEntity, SeederHealth};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::sync::broadcast;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "kebab-case")]
pub enum LayerEvent {
    Snapshot {
        layer_id: String,
        entities: Vec<GeoEntity>,
        #[serde(with = "crate::serde_millis::datetime")]
        emitted_at: DateTime<Utc>,
    },
    Upsert {
        entity: Box<GeoEntity>,
        #[serde(with = "crate::serde_millis::datetime")]
        emitted_at: DateTime<Utc>,
    },
    Remove {
        layer_id: String,
        entity_id: String,
        #[serde(with = "crate::serde_millis::datetime")]
        emitted_at: DateTime<Utc>,
    },
    Error {
        layer_id: String,
        message: String,
        #[serde(with = "crate::serde_millis::datetime")]
        emitted_at: DateTime<Utc>,
    },
    GlobeCommand {
        command: Value,
        #[serde(with = "crate::serde_millis::datetime")]
        emitted_at: DateTime<Utc>,
    },
    SeederHealth {
        layer_id: String,
        health: Box<SeederHealth>,
        #[serde(with = "crate::serde_millis::datetime")]
        emitted_at: DateTime<Utc>,
    },
}

impl LayerEvent {
    pub fn snapshot(layer_id: impl Into<String>, entities: Vec<GeoEntity>) -> Self {
        Self::Snapshot {
            layer_id: layer_id.into(),
            entities,
            emitted_at: Utc::now(),
        }
    }

    pub fn upsert(entity: GeoEntity) -> Self {
        Self::Upsert {
            entity: Box::new(entity),
            emitted_at: Utc::now(),
        }
    }

    pub fn globe_command(command: Value) -> Self {
        Self::GlobeCommand {
            command,
            emitted_at: Utc::now(),
        }
    }

    pub fn seeder_health(layer_id: impl Into<String>, health: SeederHealth) -> Self {
        Self::SeederHealth {
            layer_id: layer_id.into(),
            health: Box::new(health),
            emitted_at: Utc::now(),
        }
    }

    pub fn error(layer_id: impl Into<String>, message: impl Into<String>) -> Self {
        Self::Error {
            layer_id: layer_id.into(),
            message: message.into(),
            emitted_at: Utc::now(),
        }
    }
}

#[derive(Clone)]
pub struct DataBus {
    sender: broadcast::Sender<LayerEvent>,
}

impl DataBus {
    pub fn new(capacity: usize) -> Self {
        let (sender, _) = broadcast::channel(capacity.max(1));
        Self { sender }
    }

    pub fn publish(&self, event: LayerEvent) {
        let _ = self.sender.send(event);
    }

    pub fn subscribe(&self) -> broadcast::Receiver<LayerEvent> {
        self.sender.subscribe()
    }
}

impl Default for DataBus {
    fn default() -> Self {
        Self::new(1024)
    }
}
