use serde::{Deserialize, Serialize};
use std::sync::{Arc, RwLock};
use std::time::Instant;
use wwv_core::{DataBus, EntityStore, GeoPosition, PluginManifest};
use wwv_persistence::{ApiKeySigner, Database};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "kebab-case")]
pub enum GlobeCommand {
    FlyTo {
        position: GeoPosition,
        #[serde(default)]
        height_meters: Option<f64>,
    },
    ToggleLayer {
        layer_id: String,
        enabled: bool,
    },
    SelectEntity {
        layer_id: String,
        entity_id: String,
    },
}

#[derive(Clone)]
pub struct AppState {
    pub store: EntityStore,
    pub bus: DataBus,
    pub manifests: Arc<Vec<PluginManifest>>,
    pub commands: Arc<RwLock<Vec<GlobeCommand>>>,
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

    pub fn record_command(&self, command: GlobeCommand) {
        let mut commands = self.commands.write().expect("command log poisoned");
        commands.push(command);
        if commands.len() > 256 {
            let excess = commands.len() - 256;
            commands.drain(..excess);
        }
    }
}
