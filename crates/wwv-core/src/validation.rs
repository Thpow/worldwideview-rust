//! Direct Rust translation of upstream `validateManifest.ts`.
//!
//! This validator intentionally operates on JSON values rather than the typed
//! Rust manifest struct. Like the TypeScript validator, it must report malformed
//! fields instead of failing deserialization before validation can run.

use serde_json::Value;
use std::collections::BTreeSet;
use url::Url;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidationResult {
    pub valid: bool,
    pub errors: Vec<String>,
}

const VALID_TYPES: [&str; 2] = ["data-layer", "extension"];
const VALID_TRUSTS: [&str; 3] = ["built-in", "verified", "unverified"];
const VALID_LOCAL_DATA_TYPES: [&str; 2] = ["geojson", "route"];

fn non_empty_string(value: Option<&Value>) -> bool {
    value
        .and_then(Value::as_str)
        .is_some_and(|s| !s.trim().is_empty())
}

fn string_value<'a>(object: &'a Value, key: &str) -> Option<&'a str> {
    object.get(key).and_then(Value::as_str)
}

fn configured_entry_hosts() -> BTreeSet<String> {
    [
        "NEXT_PUBLIC_MARKETPLACE_URL",
        "NEXT_PUBLIC_WWV_MARKETPLACE_URL",
        "MARKETPLACE_URL",
    ]
    .into_iter()
    .filter_map(|name| std::env::var(name).ok())
    .filter_map(|raw| Url::parse(&raw).ok())
    .filter_map(|url| url.host_str().map(str::to_owned))
    .collect()
}

fn is_safe_tool_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
}

pub(crate) fn entry_host_allowed(entry: &str) -> bool {
    let Ok(url) = Url::parse(entry) else {
        return false;
    };
    let Some(host) = url.host_str() else {
        return false;
    };
    let is_secure = url.scheme() == "https";
    let is_localhost = (url.scheme() == "http" || is_secure)
        && matches!(host, "localhost" | "127.0.0.1" | "[::1]" | "::1");
    let iswwv = is_secure && (host == "worldwideview.dev" || host.ends_with(".worldwideview.dev"));
    let iscdn = is_secure && matches!(host, "cdn.jsdelivr.net" | "unpkg.com");
    let is_configured = configured_entry_hosts().contains(host);
    is_localhost || iswwv || iscdn || is_configured
}

/// Validate a potentially partial plugin manifest using upstream structural
/// and security semantics, including the entry URL allowlist that prevents
/// remotely imported bundle RCE.
pub fn validate_manifest_value(manifest: &Value) -> ValidationResult {
    let mut errors = Vec::new();
    if !manifest.is_object() {
        errors.push("manifest must be an object".into());
        return ValidationResult {
            valid: false,
            errors,
        };
    }

    // Upstream defaults a missing type to data-layer for backward compatibility.
    let plugin_type = string_value(manifest, "type").unwrap_or("data-layer");
    if !VALID_TYPES.contains(&plugin_type) {
        errors.push(format!(
            "Invalid type \"{}\". Must be: {}",
            plugin_type,
            VALID_TYPES.join(", ")
        ));
    }

    if !non_empty_string(manifest.get("id")) {
        errors.push("Missing required field: id".into());
    }
    if !non_empty_string(manifest.get("name")) {
        errors.push("Missing required field: name".into());
    }
    if !non_empty_string(manifest.get("version")) {
        errors.push("Missing required field: version".into());
    }

    let trust = string_value(manifest, "trust").unwrap_or("");
    if !VALID_TRUSTS.contains(&trust) {
        errors.push(format!(
            "Invalid trust \"{}\". Must be: {}",
            trust,
            VALID_TRUSTS.join(", ")
        ));
    }

    if !manifest
        .get("capabilities")
        .and_then(Value::as_array)
        .is_some_and(|capabilities| !capabilities.is_empty())
    {
        errors.push("capabilities must be a non-empty array".into());
    }

    match manifest.get("entry").and_then(Value::as_str) {
        None => errors.push("Missing required field: entry".into()),
        Some(raw) if raw.trim().is_empty() => {
            errors.push("Missing required field: entry".into());
        }
        Some(raw) => {
            let entry = raw.trim();
            let bytes = entry.as_bytes();
            let is_relative = entry.starts_with("./")
                || (entry.starts_with('/')
                    && bytes.get(1) != Some(&b'/')
                    && bytes.get(1) != Some(&b'\\'));
            if !is_relative && !entry_host_allowed(entry) {
                errors.push(
                    "entry URL must be a relative path, CDN, localhost, or worldwideview.dev domain"  // lint-url: allow
                        .into(),
                );
            }
        }
    }

    if plugin_type == "extension"
        && !manifest
            .get("extends")
            .and_then(Value::as_array)
            .is_some_and(|extends| !extends.is_empty())
    {
        errors.push("Extension plugins require a non-empty extends array".into());
    }

    if let Some(capabilities) = manifest.get("mcpCapabilities") {
        match capabilities.as_array() {
            None => errors.push("mcpCapabilities must be a string array when present".into()),
            Some(items) if !items.iter().all(Value::is_string) => {
                errors.push("mcpCapabilities must contain only strings".into());
            }
            _ => {}
        }
    }

    if let Some(tools) = manifest.get("mcpTools") {
        match tools.as_array() {
            None => errors.push("mcpTools must be an array when present".into()),
            Some(items) => {
                for (idx, tool) in items.iter().enumerate() {
                    let prefix = format!("mcpTools[{idx}]");
                    match tool.get("name").and_then(Value::as_str) {
                        Some(name) if !name.trim().is_empty() => {
                            if !is_safe_tool_name(name) {
                                errors.push(format!(
                                    "{prefix}: mcpTools tool name \"{name}\" contains invalid identifier characters; only [a-zA-Z0-9_-] are allowed"
                                ));
                            }
                        }
                        _ => errors.push(format!(
                            "{prefix}: mcpTools entry missing required field: name"
                        )),
                    }
                    if !non_empty_string(tool.get("description")) {
                        errors.push(format!(
                            "{prefix}: mcpTools entry missing required field: description"
                        ));
                    }
                    if !tool.get("inputSchema").is_some_and(Value::is_object) {
                        errors.push(format!(
                            "{prefix}: mcpTools entry missing required field: inputSchema"
                        ));
                    }
                }
            }
        }
    }

    if let Some(local_data) = manifest.get("localData") {
        match local_data.as_array() {
            None => errors.push("localData must be an array when present".into()),
            Some(items) => {
                for (idx, entry) in items.iter().enumerate() {
                    let prefix = format!("localData[{idx}]");
                    if !non_empty_string(entry.get("name")) {
                        errors.push(format!("{prefix}: name must be a non-empty string"));
                    }
                    let source_type = entry.get("type").and_then(Value::as_str).unwrap_or("");
                    if !VALID_LOCAL_DATA_TYPES.contains(&source_type) {
                        errors.push(format!(
                            "{prefix}: type \"{source_type}\" is invalid; must be one of: {}",
                            VALID_LOCAL_DATA_TYPES.join(", ")
                        ));
                    }
                    match entry.get("path").and_then(Value::as_str) {
                        Some(path) if path.starts_with('/') => {
                            if path.contains("..") {
                                errors.push(format!(
                                    "{prefix}: path must not contain \"..\" (traversal rejected)"
                                ));
                            }
                        }
                        _ => errors.push(format!(
                            "{prefix}: path must be a string starting with \"/\""
                        )),
                    }
                }
            }
        }
    }

    ValidationResult {
        valid: errors.is_empty(),
        errors,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn base() -> Value {
        json!({
            "id": "test.plugin",
            "name": "Test Plugin",
            "version": "1.0.0",
            "type": "data-layer",
            "format": "bundle",
            "trust": "verified",
            "capabilities": ["data:own"],
            "category": "custom",
            "entry": "./dist/plugin.mjs"
        })
    }

    #[test]
    fn valid_manifest_passes() {
        assert!(validate_manifest_value(&base()).valid);
    }

    #[test]
    fn missing_type_defaults_to_data_layer() {
        let mut manifest = base();
        manifest.as_object_mut().unwrap().remove("type");
        assert!(validate_manifest_value(&manifest).valid);
    }

    #[test]
    fn rejects_external_entry_host_and_host_suffix_bypass() {
        for host in [
            "hacker.com",
            "unpkg.com.evil.com",
            "sub.worldwideview.dev.evil.com",
        ] {
            let mut manifest = base();
            manifest["entry"] = json!(format!("https://{host}/plugin.mjs"));
            let result = validate_manifest_value(&manifest);
            assert!(!result.valid, "{host} must be rejected");
            assert!(result.errors.iter().any(|e| e.contains("entry URL")));
        }
    }

    #[test]
    fn accepts_cdn_localhost_and_worldwideview_hosts() {
        for entry in [
            "https://unpkg.com/plugin.mjs",
            "https://cdn.jsdelivr.net/plugin.mjs",
            "https://marketplace.worldwideview.dev/plugin.mjs",
            "http://localhost:3000/plugin.mjs",
        ] {
            let mut manifest = base();
            manifest["entry"] = json!(entry);
            assert!(validate_manifest_value(&manifest).valid, "{entry}");
        }
    }

    #[test]
    fn rejects_protocol_relative_and_backslash_relative_entries() {
        for entry in ["//unpkg.com/plugin.mjs", "/\\localhost/plugin.mjs"] {
            let mut manifest = base();
            manifest["entry"] = json!(entry);
            assert!(!validate_manifest_value(&manifest).valid, "{entry}");
        }
    }

    #[test]
    fn extension_requires_extends() {
        let mut manifest = base();
        manifest["type"] = json!("extension");
        let result = validate_manifest_value(&manifest);
        assert!(result
            .errors
            .iter()
            .any(|e| e == "Extension plugins require a non-empty extends array"));
    }

    #[test]
    fn validates_mcp_tools_and_capabilities() {
        let mut manifest = base();
        manifest["mcpCapabilities"] = json!(["point-layer", 3]);
        manifest["mcpTools"] =
            json!([{ "name": "bad name!", "description": "", "inputSchema": null }]);
        let result = validate_manifest_value(&manifest);
        assert!(result.errors.iter().any(|e| e.contains("only strings")));
        assert!(result
            .errors
            .iter()
            .any(|e| e.contains("invalid identifier")));
        assert!(result.errors.iter().any(|e| e.contains("description")));
        assert!(result.errors.iter().any(|e| e.contains("inputSchema")));
    }

    #[test]
    fn validates_local_data_shape_and_traversal() {
        let mut manifest = base();
        manifest["localData"] = json!([{ "name": "", "type": "bad", "path": "../secret.geojson" }]);
        let result = validate_manifest_value(&manifest);
        assert!(result
            .errors
            .iter()
            .any(|e| e.contains("localData[0]: name")));
        assert!(result
            .errors
            .iter()
            .any(|e| e.contains("localData[0]: type")));
        assert!(result
            .errors
            .iter()
            .any(|e| e.contains("localData[0]: path")));
    }
}
