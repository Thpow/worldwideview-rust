use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PluginFormat {
    Declarative,
    Static,
    Bundle,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PluginType {
    DataLayer,
    Extension,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum TrustTier {
    BuiltIn,
    Verified,
    Unverified,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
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
        if matches!(self.format, PluginFormat::Bundle)
            && self.entry.as_deref().unwrap_or_default().is_empty()
        {
            return Err(ManifestValidationError::BundleMissingEntry);
        }
        for source in &self.local_data {
            if !source.path.starts_with('/') {
                return Err(ManifestValidationError::LocalDataPathNotAbsolute(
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

#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum ManifestValidationError {
    #[error("plugin id is empty or contains unsupported characters")]
    InvalidId,
    #[error("plugin name is missing")]
    MissingName,
    #[error("plugin version is missing")]
    MissingVersion,
    #[error("bundle plugins must declare an entry")]
    BundleMissingEntry,
    #[error("local data path must be server-relative and start with '/': {0}")]
    LocalDataPathNotAbsolute(String),
    #[error("invalid MCP tool name: {0}")]
    InvalidMcpToolName(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    fn manifest() -> PluginManifest {
        PluginManifest {
            id: "core.earthquakes".into(),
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
}
