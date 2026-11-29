//! Rust translation of upstream `packages/wwv-cli/src/utils/config.ts`.
//! Persists CLI defaults in `~/.wwvrc` as JSON.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct WwvConfig {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub org: Option<String>,
}

fn config_path() -> PathBuf {
    dirs::home_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join(".wwvrc")
}

pub fn get_config() -> WwvConfig {
    let path = config_path();
    if !path.exists() {
        return WwvConfig::default();
    }
    match std::fs::read_to_string(&path) {
        Ok(raw) => serde_json::from_str(&raw).unwrap_or_default(),
        Err(_) => WwvConfig::default(),
    }
}

pub fn save_config(config: WwvConfig) -> std::io::Result<()> {
    let current = get_config();
    let next = WwvConfig {
        org: config.org.or(current.org),
    };
    std::fs::write(config_path(), serde_json::to_string_pretty(&next).unwrap())
}
