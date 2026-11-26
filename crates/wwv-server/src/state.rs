use chrono::Utc;
use serde_json::Value;
use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use std::time::Instant;
use wwv_core::{DataBus, EntityStore, PluginManifest};
use wwv_persistence::{ApiKeySigner, Database};

#[derive(Clone)]
pub struct GlobeSessionState {
    pub snapshot: Value,
    pub last_seen_ms: i64,
}

pub struct QueuedGlobeCommand {
    pub command: Value,
    pub queued_at_ms: i64,
}

#[derive(Clone)]
pub struct AppState {
    pub store: EntityStore,
    pub bus: DataBus,
    pub manifests: Arc<Vec<PluginManifest>>,
    pub commands: Arc<RwLock<Vec<Value>>>,
    pub globe_states: Arc<RwLock<HashMap<(String, String), GlobeSessionState>>>,
    pub command_queues: Arc<RwLock<HashMap<(String, String), Vec<QueuedGlobeCommand>>>>,
    pub started_at: Instant,
    pub http_client: reqwest::Client,
    pub database: Option<Database>,
    pub api_key_signer: Option<ApiKeySigner>,
    pub secure_cookies: bool,
    pub demo_mode: bool,
}

impl AppState {
    pub fn new(manifests: Vec<PluginManifest>) -> Self {
        Self {
            store: EntityStore::default(),
            bus: DataBus::default(),
            manifests: Arc::new(manifests),
            commands: Arc::new(RwLock::new(vec![])),
            globe_states: Arc::new(RwLock::new(HashMap::new())),
            command_queues: Arc::new(RwLock::new(HashMap::new())),
            started_at: Instant::now(),
            http_client: reqwest::Client::new(),
            database: None,
            api_key_signer: None,
            secure_cookies: false,
            demo_mode: false,
        }
    }

    pub fn with_auth(
        mut self,
        database: Database,
        signer: ApiKeySigner,
        secure_cookies: bool,
    ) -> Self {
        self.database = Some(database);
        self.api_key_signer = Some(signer);
        self.secure_cookies = secure_cookies;
        self
    }

    pub fn write_globe_state(&self, user_id: &str, session_id: &str, snapshot: Value) {
        self.globe_states
            .write()
            .expect("globe state poisoned")
            .insert(
                (user_id.into(), session_id.into()),
                GlobeSessionState {
                    snapshot,
                    last_seen_ms: Utc::now().timestamp_millis(),
                },
            );
    }

    pub fn active_sessions(&self, user_id: &str) -> Vec<(String, i64)> {
        let now = Utc::now().timestamp_millis();
        self.globe_states
            .read()
            .expect("globe state poisoned")
            .iter()
            .filter(|((owner, _), state)| owner == user_id && now - state.last_seen_ms < 45_000)
            .map(|((_, session), state)| (session.clone(), state.last_seen_ms))
            .collect()
    }

    pub fn resolve_active_session_id(&self, user_id: &str) -> Option<String> {
        let now = Utc::now().timestamp_millis();
        self.globe_states
            .read()
            .expect("globe state poisoned")
            .iter()
            .filter(|((owner, _), state)| owner == user_id && now - state.last_seen_ms < 45_000)
            .max_by_key(|(_, state)| state.last_seen_ms)
            .map(|((_, session), _)| session.clone())
    }

    pub fn enqueue_globe_command(&self, user_id: &str, session_id: &str, command: Value) {
        let mut queues = self
            .command_queues
            .write()
            .expect("command queues poisoned");
        let queue = queues
            .entry((user_id.into(), session_id.into()))
            .or_default();
        queue.push(QueuedGlobeCommand {
            command,
            queued_at_ms: Utc::now().timestamp_millis(),
        });
        if queue.len() > 256 {
            let excess = queue.len() - 256;
            queue.drain(..excess);
        }
    }

    pub fn drain_globe_commands(&self, user_id: &str, session_id: &str) -> Vec<Value> {
        let now = Utc::now().timestamp_millis();
        self.command_queues
            .write()
            .expect("command queues poisoned")
            .remove(&(user_id.into(), session_id.into()))
            .unwrap_or_default()
            .into_iter()
            .filter(|entry| now - entry.queued_at_ms < 60_000)
            .map(|entry| entry.command)
            .collect()
    }

    pub fn record_command(&self, command: Value) {
        self.bus
            .publish(wwv_core::LayerEvent::globe_command(command.clone()));
        let mut commands = self.commands.write().expect("command log poisoned");
        commands.push(command);
        if commands.len() > 256 {
            let excess = commands.len() - 256;
            commands.drain(..excess);
        }
    }
}
