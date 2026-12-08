use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SeederHealth {
    pub plugin_id: String,
    pub last_run: Option<i64>,
    pub last_error: Option<String>,
    /// Machine-readable class of `last_error` (rate-limited, forbidden,
    /// not-found, timeout, malformed-payload, ...) so health surfaces can
    /// aggregate by cause instead of parsing free text.
    pub error_kind: Option<String>,
    pub failure_count: u64,
    pub interval_ms: Option<u64>,
    pub cron: Option<String>,
    pub expected_max_age_ms: Option<u64>,
    pub stale: bool,
}

impl SeederHealth {
    pub fn new(plugin_id: impl Into<String>) -> Self {
        Self {
            plugin_id: plugin_id.into(),
            last_run: None,
            last_error: None,
            error_kind: None,
            failure_count: 0,
            interval_ms: None,
            cron: None,
            expected_max_age_ms: None,
            stale: false,
        }
    }

    pub fn normalized(plugin_id: impl Into<String>, patch: &serde_json::Value) -> Self {
        let plugin_id = plugin_id.into();
        let mut health = Self::new(plugin_id);
        if let Some(value) = patch.get("lastRun").and_then(serde_json::Value::as_i64) {
            health.last_run = Some(value);
        }
        if let Some(value) = patch.get("lastError") {
            health.last_error = value.as_str().map(str::to_owned);
        }
        if let Some(value) = patch
            .get("failureCount")
            .and_then(serde_json::Value::as_u64)
        {
            health.failure_count = value;
        }
        if let Some(value) = patch.get("intervalMs").and_then(serde_json::Value::as_u64) {
            health.interval_ms = Some(value);
        }
        if let Some(value) = patch.get("cron").and_then(serde_json::Value::as_str) {
            health.cron = Some(value.to_owned());
        }
        if let Some(value) = patch
            .get("expectedMaxAgeMs")
            .and_then(serde_json::Value::as_u64)
        {
            health.expected_max_age_ms = Some(value);
        }
        health.stale = patch
            .get("stale")
            .and_then(serde_json::Value::as_bool)
            .unwrap_or(false);
        health
    }

    pub fn merge_patch(&mut self, patch: &serde_json::Value) {
        let merged = serde_json::to_value(&self).ok().and_then(|mut current| {
            if let (Some(current), Some(patch)) = (current.as_object_mut(), patch.as_object()) {
                for (key, value) in patch {
                    current.insert(key.clone(), value.clone());
                }
            }
            Some(current)
        });
        if let Some(merged) = merged {
            let normalized = Self::normalized(self.plugin_id.clone(), &merged);
            *self = normalized;
        }
    }
}
