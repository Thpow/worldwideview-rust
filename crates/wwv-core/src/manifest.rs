use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::BTreeMap;

/// Plugin format wire value. Unknown values are preserved so validation can
/// report them instead of losing the untrusted input during deserialization.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PluginFormat {
    Declarative,
    Static,
    Bundle,
    Other(String),
}

impl PluginFormat {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Declarative => "declarative",
            Self::Static => "static",
            Self::Bundle => "bundle",
            Self::Other(value) => value,
        }
    }
}

impl Serialize for PluginFormat {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for PluginFormat {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "declarative" => Self::Declarative,
            "static" => Self::Static,
            "bundle" => Self::Bundle,
            _ => Self::Other(value),
        })
    }
}

/// Plugin type wire value, preserving unknown values for validation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PluginType {
    DataLayer,
    Extension,
    Other(String),
}

impl PluginType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::DataLayer => "data-layer",
            Self::Extension => "extension",
            Self::Other(value) => value,
        }
    }
}

impl Serialize for PluginType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for PluginType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "data-layer" => Self::DataLayer,
            "extension" => Self::Extension,
            _ => Self::Other(value),
        })
    }
}

/// Trust tier wire value, preserving unknown values for validation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TrustTier {
    BuiltIn,
    Verified,
    Unverified,
    Other(String),
}

impl TrustTier {
    pub fn as_str(&self) -> &str {
        match self {
            Self::BuiltIn => "built-in",
            Self::Verified => "verified",
            Self::Unverified => "unverified",
            Self::Other(value) => value,
        }
    }
}

impl Serialize for TrustTier {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for TrustTier {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "built-in" => Self::BuiltIn,
            "verified" => Self::Verified,
            "unverified" => Self::Unverified,
            _ => Self::Other(value),
        })
    }
}

/// Upstream categories are a fixed list plus arbitrary custom strings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PluginCategory {
    Aviation,
    Maritime,
    Military,
    Conflict,
    NaturalDisaster,
    Infrastructure,
    Space,
    Cyber,
    Economic,
    Intelligence,
    Custom,
    Other(String),
}

impl PluginCategory {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Aviation => "aviation",
            Self::Maritime => "maritime",
            Self::Military => "military",
            Self::Conflict => "conflict",
            Self::NaturalDisaster => "natural-disaster",
            Self::Infrastructure => "infrastructure",
            Self::Space => "space",
            Self::Cyber => "cyber",
            Self::Economic => "economic",
            Self::Intelligence => "intelligence",
            Self::Custom => "custom",
            Self::Other(value) => value,
        }
    }
}

impl Serialize for PluginCategory {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for PluginCategory {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "aviation" => Self::Aviation,
            "maritime" => Self::Maritime,
            "military" => Self::Military,
            "conflict" => Self::Conflict,
            "natural-disaster" => Self::NaturalDisaster,
            "infrastructure" => Self::Infrastructure,
            "space" => Self::Space,
            "cyber" => Self::Cyber,
            "economic" => Self::Economic,
            "intelligence" => Self::Intelligence,
            "custom" => Self::Custom,
            _ => Self::Other(value),
        })
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DataSourceAuth {
    /// `"header"` or `"query"`, matching the upstream wire contract.
    #[serde(rename = "type")]
    pub auth_type: String,
    pub key: String,
    #[serde(rename = "envVar")]
    pub env_var: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DataSourceConfig {
    pub url: String,
    #[serde(default = "default_method")]
    pub method: String,
    /// Polling interval in milliseconds. This is not seconds: upstream
    /// `DeclarativePlugin.getPollingInterval()` returns this value directly.
    #[serde(rename = "pollInterval", default = "default_poll_interval")]
    pub poll_interval_ms: u64,
    #[serde(default = "default_format")]
    pub format: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auth: Option<DataSourceAuth>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub headers: Option<BTreeMap<String, String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body: Option<Map<String, Value>>,
    #[serde(rename = "arrayPath", default, skip_serializing_if = "Option::is_none")]
    pub array_path: Option<String>,
    #[serde(rename = "streamUrl", default, skip_serializing_if = "Option::is_none")]
    pub stream_url: Option<String>,
}

fn default_method() -> String {
    "GET".into()
}
fn default_poll_interval() -> u64 {
    30_000
}
fn default_format() -> String {
    "json".into()
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FieldMapping {
    pub id: String,
    pub latitude: String,
    pub longitude: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub altitude: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub heading: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speed: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timestamp: Option<String>,
    #[serde(default)]
    pub properties: BTreeMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RenderingConfig {
    #[serde(rename = "entityType")]
    pub entity_type: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    #[serde(rename = "iconColor", default, skip_serializing_if = "Option::is_none")]
    pub icon_color: Option<String>,
    #[serde(rename = "iconScale", default, skip_serializing_if = "Option::is_none")]
    pub icon_scale: Option<f64>,
    #[serde(rename = "sizeField", default, skip_serializing_if = "Option::is_none")]
    pub size_field: Option<String>,
    #[serde(
        rename = "labelField",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub label_field: Option<String>,
    #[serde(rename = "modelUrl", default, skip_serializing_if = "Option::is_none")]
    pub model_url: Option<String>,
    #[serde(
        rename = "minZoomLevel",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub min_zoom_level: Option<u32>,
    #[serde(rename = "clusterEnabled", default)]
    pub cluster_enabled: bool,
    #[serde(
        rename = "clusterDistance",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub cluster_distance: Option<u32>,
    #[serde(
        rename = "maxEntities",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub max_entities: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct McpToolDeclaration {
    pub name: String,
    pub description: String,
    #[serde(rename = "inputSchema")]
    pub input_schema: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LocalDataSourceDeclaration {
    pub name: String,
    #[serde(rename = "type")]
    pub source_type: String,
    pub path: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PluginCompatibility {
    pub worldwideview: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PluginRequirements {
    #[serde(rename = "envVars", default)]
    pub env_vars: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PluginManifest {
    pub id: String,
    pub name: String,
    pub version: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(rename = "type")]
    pub plugin_type: PluginType,
    pub format: PluginFormat,
    pub trust: TrustTier,
    #[serde(default)]
    pub capabilities: Vec<String>,
    pub category: PluginCategory,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub compatibility: Option<PluginCompatibility>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub requires: Option<PluginRequirements>,
    #[serde(
        rename = "dataSource",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub data_source: Option<DataSourceConfig>,
    #[serde(
        rename = "fieldMapping",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub field_mapping: Option<FieldMapping>,
    #[serde(rename = "dataFile", default, skip_serializing_if = "Option::is_none")]
    pub data_file: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rendering: Option<RenderingConfig>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entry: Option<String>,
    #[serde(default)]
    pub assets: Vec<String>,
    #[serde(default)]
    pub extends: Vec<String>,
    #[serde(rename = "mcpTools", default)]
    pub mcp_tools: Vec<McpToolDeclaration>,
    #[serde(rename = "mcpCapabilities", default)]
    pub mcp_capabilities: Vec<String>,
    #[serde(rename = "localData", default)]
    pub local_data: Vec<LocalDataSourceDeclaration>,
    /// Optional WorldWideView source-package metadata. Generated catalogs use
    /// this open-ended object for provenance, licensing, update strategy, and
    /// agent-facing correlation hints without weakening the upstream wire contract.
    #[serde(
        rename = "x-wwv-source",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub source_metadata: Option<Map<String, Value>>,
}

impl PluginManifest {
    pub fn validate(&self) -> Result<(), ManifestValidationError> {
        if self.id.trim().is_empty()
            || !self
                .id
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
        {
            return Err(ManifestValidationError::InvalidId);
        }
        if self.name.trim().is_empty() {
            return Err(ManifestValidationError::MissingName);
        }
        if self.version.trim().is_empty() {
            return Err(ManifestValidationError::MissingVersion);
        }
        if self.capabilities.is_empty() {
            return Err(ManifestValidationError::CapabilitiesEmpty);
        }
        if matches!(self.format, PluginFormat::Bundle)
            && self.entry.as_deref().unwrap_or_default().is_empty()
        {
            return Err(ManifestValidationError::BundleMissingEntry);
        }
        if let Some(entry) = self
            .entry
            .as_deref()
            .map(str::trim)
            .filter(|e| !e.is_empty())
        {
            if !entry_url_allowed(entry) {
                return Err(ManifestValidationError::EntryUrlNotAllowed(
                    entry.to_owned(),
                ));
            }
        }
        if matches!(self.plugin_type, PluginType::Extension) && self.extends.is_empty() {
            return Err(ManifestValidationError::ExtensionMissingExtends);
        }
        for source in &self.local_data {
            if source.name.trim().is_empty() {
                return Err(ManifestValidationError::LocalDataMissingName);
            }
            if !matches!(source.source_type.as_str(), "geojson" | "route") {
                return Err(ManifestValidationError::LocalDataInvalidType(
                    source.source_type.clone(),
                ));
            }
            if !source.path.starts_with('/') {
                return Err(ManifestValidationError::LocalDataPathNotAbsolute(
                    source.path.clone(),
                ));
            }
            if source.path.contains("..") {
                return Err(ManifestValidationError::LocalDataPathTraversal(
                    source.path.clone(),
                ));
            }
        }
        for tool in &self.mcp_tools {
            if tool.name.is_empty()
                || !tool
                    .name
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
            {
                return Err(ManifestValidationError::InvalidMcpToolName(
                    tool.name.clone(),
                ));
            }
        }
        Ok(())
    }
}

/// Entry-URL allowlist check, mirroring upstream `validateManifest.ts`.
///
/// A relative entry starts with `./` or `/` — but NOT `//host` or `/\\host`,
/// which resolve to an external origin when dynamically imported. Absolute
/// URLs delegate to the shared parsed-hostname allowlist in
/// [`crate::validation::entry_host_allowed`].
fn entry_url_allowed(entry: &str) -> bool {
    if entry.starts_with("./") {
        return true;
    }
    if let Some(rest) = entry.strip_prefix('/') {
        return !rest.starts_with('/') && !rest.starts_with('\\');
    }
    crate::validation::entry_host_allowed(entry)
}

#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum ManifestValidationError {
    #[error("plugin id is empty or contains unsupported characters")]
    InvalidId,
    #[error("plugin name is missing")]
    MissingName,
    #[error("plugin version is missing")]
    MissingVersion,
    #[error("capabilities must be a non-empty array")]
    CapabilitiesEmpty,
    #[error("bundle plugins must declare an entry")]
    BundleMissingEntry,
    #[error("entry URL must be a relative path, CDN, localhost, or worldwideview.dev domain: {0}")]
    EntryUrlNotAllowed(String),
    #[error("extension plugins require a non-empty extends array")]
    ExtensionMissingExtends,
    #[error("local data name must be a non-empty string")]
    LocalDataMissingName,
    #[error("local data type is invalid; must be one of: geojson, route: {0}")]
    LocalDataInvalidType(String),
    #[error("local data path must be server-relative and start with '/': {0}")]
    LocalDataPathNotAbsolute(String),
    #[error("local data path must not contain '..': {0}")]
    LocalDataPathTraversal(String),
    #[error("invalid MCP tool name: {0}")]
    InvalidMcpToolName(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    fn manifest() -> PluginManifest {
        PluginManifest {
            id: "earthquakes".into(),
            name: "Earthquakes".into(),
            version: "0.1.0".into(),
            description: None,
            plugin_type: PluginType::DataLayer,
            format: PluginFormat::Declarative,
            trust: TrustTier::BuiltIn,
            capabilities: vec!["data:own".into()],
            category: PluginCategory::NaturalDisaster,
            icon: None,
            compatibility: None,
            requires: None,
            data_source: None,
            field_mapping: None,
            data_file: None,
            rendering: None,
            entry: None,
            assets: vec![],
            extends: vec![],
            mcp_tools: vec![],
            mcp_capabilities: vec![],
            local_data: vec![],
            source_metadata: None,
        }
    }

    #[test]
    fn valid_manifest_passes() {
        manifest().validate().unwrap();
    }

    #[test]
    fn bundle_requires_entry() {
        let mut m = manifest();
        m.format = PluginFormat::Bundle;
        assert_eq!(
            m.validate(),
            Err(ManifestValidationError::BundleMissingEntry)
        );
    }

    // Mirrors upstream validateManifest.test.ts: capabilities must be a
    // non-empty array.
    #[test]
    fn capabilities_must_be_non_empty() {
        let mut m = manifest();
        m.capabilities.clear();
        assert_eq!(
            m.validate(),
            Err(ManifestValidationError::CapabilitiesEmpty)
        );
    }

    // Mirrors upstream validateManifest.test.ts: extension plugins require a
    // non-empty extends array.
    #[test]
    fn extension_requires_extends() {
        let mut m = manifest();
        m.plugin_type = PluginType::Extension;
        assert_eq!(
            m.validate(),
            Err(ManifestValidationError::ExtensionMissingExtends)
        );
        m.extends = vec!["base-plugin".into()];
        assert!(m.validate().is_ok());
    }

    // Mirrors upstream validateManifest.test.ts entry-URL allowlist cases:
    // relative paths and allowlisted hosts pass; substring-bypass and
    // protocol tricks are rejected.
    #[test]
    fn entry_url_allowlist_matches_upstream() {
        let mut m = manifest();
        m.format = PluginFormat::Bundle;
        for ok in [
            "./dist/main.mjs",
            "/plugins/x/main.mjs",
            "https://unpkg.com/pkg@1/main.mjs",
            "https://cdn.jsdelivr.net/npm/pkg",
            "https://worldwideview.dev/x.mjs",
            "https://plugins.worldwideview.dev/x.mjs",
            "http://localhost:3000/x.mjs",
            "http://127.0.0.1/x.mjs",
            "http://[::1]/x.mjs",
        ] {
            m.entry = Some(ok.into());
            assert!(m.validate().is_ok(), "{ok} should be allowed");
        }
        for bad in [
            "https://evil.com/x.mjs",
            "http://worldwideview.dev/x.mjs", // http non-localhost rejected
            "https://unpkg.com.evil.com/x.mjs",
            "https://sub.worldwideview.dev.evil.com/x.mjs",
            "//evil.com/x.mjs",
            "/\\evil.com/x.mjs",
            "javascript:alert(1)",
            "data:text/html,x",
            "ftp://unpkg.com/x.mjs",
            "not-a-url",
        ] {
            m.entry = Some(bad.into());
            assert_eq!(
                m.validate(),
                Err(ManifestValidationError::EntryUrlNotAllowed(bad.into())),
                "{bad} should be rejected"
            );
        }
    }

    #[test]
    fn local_data_rejects_upstream_invalid_entries() {
        let mut m = manifest();
        m.local_data.push(LocalDataSourceDeclaration {
            name: "local".into(),
            source_type: "geojson".into(),
            path: "/../secret.geojson".into(),
        });
        assert_eq!(
            m.validate(),
            Err(ManifestValidationError::LocalDataPathTraversal(
                "/../secret.geojson".into()
            ))
        );
        m.local_data[0].path = "/ok.geojson".into();
        m.local_data[0].source_type = "json".into();
        assert_eq!(
            m.validate(),
            Err(ManifestValidationError::LocalDataInvalidType("json".into()))
        );
        m.local_data[0].source_type = "geojson".into();
        m.local_data[0].name.clear();
        assert_eq!(
            m.validate(),
            Err(ManifestValidationError::LocalDataMissingName)
        );
    }
}

/// Direct translation of upstream `parseWwvManifest` safe-hydration semantics.
///
/// The input remains untrusted JSON so missing or incorrectly typed required
/// fields are preserved for [`crate::validate_manifest_value`] to report. Only
/// fields copied by the upstream parser are retained; modern WWV manifests are
/// forced to `format: "bundle"` and `trust: "unverified"` just as upstream does.
pub fn parse_wwv_manifest_value(
    raw_manifest: &serde_json::Value,
) -> Result<serde_json::Value, String> {
    let Some(raw) = raw_manifest.as_object() else {
        return Err("Manifest must be a JSON object".into());
    };
    let mut manifest = serde_json::Map::new();
    for key in [
        "id",
        "name",
        "version",
        "description",
        "icon",
        "compatibility",
        "entry",
        "assets",
        "extends",
    ] {
        if let Some(value) = raw.get(key) {
            manifest.insert(key.into(), value.clone());
        }
    }
    manifest.insert(
        "type".into(),
        raw.get("type")
            .cloned()
            .unwrap_or_else(|| "data-layer".into()),
    );
    manifest.insert("format".into(), "bundle".into());
    manifest.insert("trust".into(), "unverified".into());
    manifest.insert(
        "capabilities".into(),
        raw.get("capabilities")
            .cloned()
            .unwrap_or_else(|| serde_json::json!([])),
    );
    manifest.insert(
        "category".into(),
        raw.get("category")
            .cloned()
            .unwrap_or_else(|| "custom".into()),
    );
    Ok(serde_json::Value::Object(manifest))
}
