//! Direct Rust translation of upstream `DeclarativePlugin.ts`.
//!
//! The upstream runtime treats declarative plugins as a legacy fallback for
//! simple data layers; this implementation preserves that behavior and its
//! defaults rather than redesigning the plugin model.

use crate::loaders::{map_geojson_to_entities, map_json_to_entities};
use crate::types::{CesiumEntityOptions, LayerConfig, TimeRange};
use crate::world::{PluginContext, WorldPlugin};
use reqwest::header::{HeaderMap, HeaderName, HeaderValue};
use reqwest::Method;
use serde_json::Value;
use wwv_core::{GeoEntity, PluginCategory, PluginManifest};

#[derive(Clone)]
pub struct DeclarativePlugin {
    manifest: PluginManifest,
    client: reqwest::Client,
    context: Option<PluginContext>,
    pub id: String,
    pub name: String,
    pub description: String,
    pub icon: String,
    pub category: PluginCategory,
    pub version: String,
}

impl DeclarativePlugin {
    pub fn new(manifest: PluginManifest) -> Self {
        Self {
            id: manifest.id.clone(),
            name: manifest.name.clone(),
            description: manifest.description.clone().unwrap_or_default(),
            icon: manifest.icon.clone().unwrap_or_else(|| "📦".into()),
            category: manifest.category.clone(),
            version: manifest.version.clone(),
            manifest,
            client: reqwest::Client::new(),
            context: None,
        }
    }

    pub fn manifest(&self) -> &PluginManifest {
        &self.manifest
    }

    /// Fetch fresh data. As in upstream, all network/HTTP/parse failures are
    /// swallowed and represented as an empty entity batch.
    pub async fn fetch(&self, _time_range: &TimeRange) -> Vec<GeoEntity> {
        self.fetch_result().await.unwrap_or_default()
    }

    pub async fn fetch_result(&self) -> Result<Vec<GeoEntity>, PluginError> {
        let Some(data_source) = &self.manifest.data_source else {
            return Ok(vec![]);
        };
        let url = self.build_url(&data_source.url);
        let method = Method::from_bytes(data_source.method.as_bytes())
            .map_err(|err| PluginError::Fetch(err.to_string()))?;
        let mut request = self
            .client
            .request(method, url)
            .headers(self.build_headers());
        if let Some(body) = &data_source.body {
            request = request.json(body);
        }
        let data: Value = request
            .send()
            .await
            .and_then(reqwest::Response::error_for_status)
            .map_err(|err| PluginError::Fetch(err.to_string()))?
            .json()
            .await
            .map_err(|err| PluginError::Fetch(err.to_string()))?;
        Ok(self.parse_response(&data))
    }

    /// Polling interval in milliseconds; upstream default is 30 seconds.
    pub fn get_polling_interval(&self) -> u64 {
        self.manifest
            .data_source
            .as_ref()
            .map(|source| source.poll_interval_ms)
            .unwrap_or(30_000)
    }

    pub fn get_layer_config(&self) -> LayerConfig {
        let rendering = self.manifest.rendering.as_ref();
        LayerConfig {
            color: rendering
                .and_then(|r| r.color.clone())
                .unwrap_or_else(|| "#3b82f6".into()),
            icon_url: rendering.and_then(|r| r.icon.clone()),
            cluster_enabled: rendering.map(|r| r.cluster_enabled).unwrap_or(true),
            cluster_distance: rendering.and_then(|r| r.cluster_distance).unwrap_or(40),
            min_zoom_level: None,
            max_entities: rendering.and_then(|r| r.max_entities),
            disable_default_rendering: None,
        }
    }

    pub fn render_entity(&self, entity: &GeoEntity) -> CesiumEntityOptions {
        let rendering = self.manifest.rendering.as_ref();
        let entity_type = if rendering.is_some_and(|r| r.entity_type == "billboard") {
            "billboard"
        } else {
            "point"
        };
        CesiumEntityOptions {
            entity_type: entity_type.into(),
            color: rendering
                .and_then(|r| r.color.clone())
                .or_else(|| Some("#3b82f6".into())),
            size: if rendering.and_then(|r| r.max_entities).is_some() {
                None
            } else {
                Some(6.0)
            },
            icon_url: rendering.and_then(|r| r.icon.clone()),
            rotation: None,
            outline_color: None,
            outline_width: None,
            label_text: entity.label.clone(),
            label_font: None,
            distance_display_condition: None,
            disable_depth_test_distance: None,
            icon_color: rendering.and_then(|r| r.icon_color.clone()),
            icon_scale: rendering.and_then(|r| r.icon_scale),
            depth_bias: None,
            model_url: None,
            model_scale: None,
            model_min_pixel_size: None,
            model_heading_offset: None,
            trail_options: None,
            disable_manual_horizon_culling: None,
            disable_clustering: None,
        }
    }

    fn build_url(&self, base: &str) -> String {
        let Some(data_source) = &self.manifest.data_source else {
            return base.to_owned();
        };
        let Some(auth) = &data_source.auth else {
            return base.to_owned();
        };
        if auth.auth_type != "query" {
            return base.to_owned();
        }
        let Ok(value) = std::env::var(&auth.env_var) else {
            return base.to_owned();
        };
        if value.is_empty() {
            return base.to_owned();
        }
        let separator = if base.contains('?') { '&' } else { '?' };
        format!(
            "{base}{separator}{}={}",
            auth.key,
            urlencoding::encode(&value)
        )
    }

    fn build_headers(&self) -> HeaderMap {
        let mut headers = HeaderMap::new();
        if let Some(data_source) = &self.manifest.data_source {
            if let Some(configured) = &data_source.headers {
                for (key, value) in configured {
                    if let (Ok(name), Ok(value)) = (
                        HeaderName::from_bytes(key.as_bytes()),
                        HeaderValue::from_str(value),
                    ) {
                        headers.insert(name, value);
                    }
                }
            }
            if let Some(auth) = &data_source.auth {
                if auth.auth_type == "header" {
                    if let Ok(value) = std::env::var(&auth.env_var) {
                        if let (Ok(name), Ok(value)) = (
                            HeaderName::from_bytes(auth.key.as_bytes()),
                            HeaderValue::from_str(&value),
                        ) {
                            headers.insert(name, value);
                        }
                    }
                }
            }
        }
        headers
    }

    fn parse_response(&self, data: &Value) -> Vec<GeoEntity> {
        let Some(mapping) = &self.manifest.field_mapping else {
            return vec![];
        };
        let format = self
            .manifest
            .data_source
            .as_ref()
            .map(|source| source.format.as_str())
            .unwrap_or("json");
        if format == "geojson" {
            map_geojson_to_entities(data, mapping, &self.id)
        } else {
            map_json_to_entities(
                data,
                mapping,
                &self.id,
                self.manifest
                    .data_source
                    .as_ref()
                    .and_then(|source| source.array_path.as_deref()),
            )
        }
    }
}

use crate::PluginError;

#[async_trait::async_trait]
impl WorldPlugin for DeclarativePlugin {
    fn id(&self) -> &str {
        &self.id
    }

    fn name(&self) -> &str {
        &self.name
    }

    fn description(&self) -> &str {
        &self.description
    }

    fn category(&self) -> &str {
        self.category.as_str()
    }

    fn version(&self) -> &str {
        &self.version
    }

    async fn initialize(&mut self, ctx: PluginContext) -> Result<(), PluginError> {
        self.context = Some(ctx);
        Ok(())
    }

    fn destroy(&mut self) {
        self.context = None;
    }

    async fn fetch(&self, time_range: &TimeRange) -> Result<Vec<GeoEntity>, PluginError> {
        Ok(DeclarativePlugin::fetch(self, time_range).await)
    }

    fn get_polling_interval(&self) -> u64 {
        DeclarativePlugin::get_polling_interval(self)
    }

    fn get_layer_config(&self) -> LayerConfig {
        DeclarativePlugin::get_layer_config(self)
    }

    fn render_entity(&self, entity: &GeoEntity) -> CesiumEntityOptions {
        DeclarativePlugin::render_entity(self, entity)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;
    use serde_json::json;
    use std::collections::BTreeMap;
    use wwv_core::{
        DataSourceAuth, DataSourceConfig, FieldMapping, PluginFormat, PluginType, RenderingConfig,
        TrustTier,
    };

    fn manifest() -> PluginManifest {
        PluginManifest {
            id: "test-plugin".into(),
            name: "Test Plugin".into(),
            version: "1.0.0".into(),
            description: Some("A test declarative plugin".into()),
            plugin_type: PluginType::DataLayer,
            format: PluginFormat::Declarative,
            trust: TrustTier::BuiltIn,
            capabilities: vec!["data:own".into()],
            category: PluginCategory::Custom,
            icon: Some("🧪".into()),
            compatibility: None,
            requires: None,
            data_source: Some(DataSourceConfig {
                url: "https://api.example.com/data".into(),
                method: "GET".into(),
                poll_interval_ms: 60_000,
                format: "geojson".into(),
                auth: None,
                headers: None,
                body: None,
                array_path: None,
                stream_url: None,
            }),
            field_mapping: Some(FieldMapping {
                id: "id".into(),
                latitude: "lat".into(),
                longitude: "lon".into(),
                altitude: None,
                heading: None,
                speed: None,
                label: Some("title".into()),
                timestamp: None,
                properties: BTreeMap::new(),
            }),
            data_file: None,
            rendering: Some(RenderingConfig {
                entity_type: "point".into(),
                color: Some("#ff0000".into()),
                icon: None,
                icon_color: None,
                icon_scale: None,
                size_field: None,
                label_field: None,
                model_url: None,
                min_zoom_level: None,
                cluster_enabled: true,
                cluster_distance: Some(50),
                max_entities: Some(1000),
            }),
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
    fn constructor_and_defaults_match_upstream() {
        let plugin = DeclarativePlugin::new(manifest());
        assert_eq!(plugin.id, "test-plugin");
        assert_eq!(plugin.description, "A test declarative plugin");
        assert_eq!(plugin.icon, "🧪");
        assert_eq!(plugin.get_polling_interval(), 60_000);
        let layer = plugin.get_layer_config();
        assert_eq!(layer.color, "#ff0000");
        assert!(layer.cluster_enabled);
        assert_eq!(layer.cluster_distance, 50);
        assert_eq!(layer.max_entities, Some(1000));
    }

    #[test]
    fn json_response_mapping_matches_upstream_loader() {
        let mut m = manifest();
        m.data_source.as_mut().unwrap().format = "json".into();
        m.data_source.as_mut().unwrap().array_path = Some("data.results".into());
        let plugin = DeclarativePlugin::new(m);
        let data =
            json!({"data":{"results":[{"id":"s1","lat":-36.8,"lon":174.7,"title":"Ship A"}]}});
        let entities = plugin.parse_response(&data);
        assert_eq!(entities.len(), 1);
        assert_eq!(entities[0].id, "test-plugin-s1");
        assert_eq!(entities[0].label.as_deref(), Some("Ship A"));
    }

    #[test]
    // Mirrors upstream DeclarativePlugin.test.ts getPollingInterval cases.
    #[test]
    fn polling_interval_returns_manifest_and_default() {
        let plugin = DeclarativePlugin::new(manifest());
        assert_eq!(plugin.get_polling_interval(), 60_000);
        let mut no_source = manifest();
        no_source.data_source = None;
        let plugin = DeclarativePlugin::new(no_source);
        assert_eq!(plugin.get_polling_interval(), 30_000);
    }

    // Mirrors upstream getLayerConfig manifest rendering values.
    #[test]
    fn layer_config_returns_manifest_rendering_values() {
        let plugin = DeclarativePlugin::new(manifest());
        let config = plugin.get_layer_config();
        assert_eq!(config.color, "#ff0000");
        assert!(config.cluster_enabled);
        assert_eq!(config.cluster_distance, 50);
        assert_eq!(config.max_entities, Some(1000));
    }

    // Mirrors upstream "fetch returns empty array when no dataSource".
    #[tokio::test]
    async fn fetch_returns_empty_when_no_data_source() {
        let mut no_source = manifest();
        no_source.data_source = None;
        let plugin = DeclarativePlugin::new(no_source);
        let range = TimeRange {
            start: Utc::now(),
            end: Utc::now(),
        };
        assert!(plugin.fetch(&range).await.is_empty());
    }

    // Mirrors upstream "fetch uses query auth if specified" / "does not use
    // query auth if envVar is missing". Unique env var name avoids shared-env
    // races between parallel tests.
    #[test]
    fn build_url_appends_query_auth_and_skips_missing_env() {
        std::env::set_var("WWV_SDK_TEST_QAUTH", "secret123");
        let mut with_auth = manifest();
        with_auth.data_source.as_mut().unwrap().auth = Some(DataSourceAuth {
            auth_type: "query".into(),
            key: "token".into(),
            env_var: "WWV_SDK_TEST_QAUTH".into(),
        });
        let plugin = DeclarativePlugin::new(with_auth);
        assert_eq!(
            plugin.build_url("https://api.example.com/data?type=test"),
            "https://api.example.com/data?type=test&token=secret123"
        );

        let mut missing = manifest();
        missing.data_source.as_mut().unwrap().auth = Some(DataSourceAuth {
            auth_type: "query".into(),
            key: "token".into(),
            env_var: "WWV_SDK_TEST_MISSING".into(),
        });
        let plugin = DeclarativePlugin::new(missing);
        assert_eq!(
            plugin.build_url("https://api.example.com/data"),
            "https://api.example.com/data"
        );
        std::env::remove_var("WWV_SDK_TEST_QAUTH");
    }

    // Mirrors upstream "fetch uses header auth if specified" plus configured
    // static headers.
    #[test]
    fn build_headers_applies_configured_and_env_auth() {
        std::env::set_var("WWV_SDK_TEST_HAUTH", "bearer 123");
        let mut with_auth = manifest();
        let source = with_auth.data_source.as_mut().unwrap();
        source.auth = Some(DataSourceAuth {
            auth_type: "header".into(),
            key: "Authorization".into(),
            env_var: "WWV_SDK_TEST_HAUTH".into(),
        });
        source.headers = Some(BTreeMap::from([("X-Static".to_owned(), "yes".to_owned())]));
        let plugin = DeclarativePlugin::new(with_auth);
        let headers = plugin.build_headers();
        assert_eq!(headers.get("authorization").unwrap(), "bearer 123");
        assert_eq!(headers.get("x-static").unwrap(), "yes");
        std::env::remove_var("WWV_SDK_TEST_HAUTH");
    }

    // Mirrors upstream "destroy clears context".
    #[test]
    fn destroy_clears_context() {
        let mut plugin = DeclarativePlugin::new(manifest());
        let range = TimeRange {
            start: Utc::now(),
            end: Utc::now(),
        };
        plugin.context = Some(PluginContext::local_test(range));
        assert!(plugin.context.is_some());
        plugin.destroy();
        assert!(plugin.context.is_none());
    }

    // Mirrors upstream "fetch returns empty if mapping is missing".
    #[test]
    fn parse_response_returns_empty_when_mapping_missing() {
        let mut no_mapping = manifest();
        no_mapping.field_mapping = None;
        let plugin = DeclarativePlugin::new(no_mapping);
        assert!(plugin.parse_response(&json!({"features":[]})).is_empty());
    }

    fn render_entity_matches_upstream_defaults() {
        let plugin = DeclarativePlugin::new(manifest());
        let entity = GeoEntity::new("e", "test-plugin", 1.0, 2.0, chrono::Utc::now());
        let rendered = plugin.render_entity(&entity);
        assert_eq!(rendered.entity_type, "point");
        assert_eq!(rendered.color.as_deref(), Some("#ff0000"));
        assert_eq!(rendered.size, None);
    }
}
