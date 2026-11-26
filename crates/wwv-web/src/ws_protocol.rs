//! Direct Rust translation of upstream engine-websocket protocol helpers.

use serde_json::Value;

pub const RECONNECT_BASE_MS: u64 = 5_000;
pub const RECONNECT_MAX_MS: u64 = 60_000;
pub const RECONNECT_JITTER_MS: u64 = 4_000;
pub const STABLE_CONNECTION_MS: u64 = 5_000;
pub const CLEANUP_GRACE_MS: u64 = 30_000;
pub const AUTH_TIMEOUT_MS: u64 = 3_000;

/// Upstream engine identifiers normalize underscores to kebab-case.
pub fn normalize_plugin_id(id: &str) -> String {
    id.replace('_', "-")
}

/// Exponential reconnect backoff before jitter: 5s, 10s, 20s, 40s, capped at 60s.
pub fn reconnect_delay_base_ms(attempts: u32) -> u64 {
    let shift = attempts.min(31);
    (RECONNECT_BASE_MS.saturating_mul(1u64 << shift)).min(RECONNECT_MAX_MS)
}

/// Apply the upstream ± jitter contract using a caller-provided random fraction in `[0,1)`.
pub fn reconnect_delay_ms(attempts: u32, random_fraction: f64) -> u64 {
    reconnect_delay_base_ms(attempts)
        + (random_fraction.clamp(0.0, 1.0) * RECONNECT_JITTER_MS as f64) as u64
}

/// Extract SnapshotEnvelope `fetchedAt` only when payload is an object and the
/// field is a string; arrays and absent/malformed values yield no freshness marker.
pub fn extract_envelope_fetched_at(payload: &Value) -> Option<String> {
    if payload.is_array() {
        return None;
    }
    payload
        .get("fetchedAt")
        .and_then(Value::as_str)
        .map(str::to_owned)
}

/// Whether a data frame can be handled without a plugin-specific mapper.
/// Arrays are valid entity streams; object envelopes require plugin mapping.
pub fn can_handle_without_mapper(payload: &Value) -> bool {
    payload.is_array()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_plugin_ids() {
        assert_eq!(normalize_plugin_id("my_plugin"), "my-plugin");
    }

    #[test]
    fn backoff_matches_upstream_sequence_and_cap() {
        assert_eq!(reconnect_delay_base_ms(0), 5_000);
        assert_eq!(reconnect_delay_base_ms(1), 10_000);
        assert_eq!(reconnect_delay_base_ms(2), 20_000);
        assert_eq!(reconnect_delay_base_ms(3), 40_000);
        assert_eq!(reconnect_delay_base_ms(4), 60_000);
        assert_eq!(reconnect_delay_base_ms(9), 60_000);
        assert_eq!(reconnect_delay_ms(0, 0.5), 7_000);
    }

    #[test]
    fn envelope_freshness_extraction_is_defensive() {
        assert_eq!(
            extract_envelope_fetched_at(&serde_json::json!({"fetchedAt":"2026-01-01T00:00:00Z"})),
            Some("2026-01-01T00:00:00Z".into())
        );
        assert_eq!(extract_envelope_fetched_at(&serde_json::json!([])), None);
        assert_eq!(
            extract_envelope_fetched_at(&serde_json::json!({"fetchedAt":4})),
            None
        );
    }
}
