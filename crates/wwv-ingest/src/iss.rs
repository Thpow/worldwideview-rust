use crate::{EntitySource, IngestError};
use async_trait::async_trait;
use chrono::DateTime;
use serde_json::Value;
use wwv_core::{
    DataSourceConfig, GeoEntity, PluginCategory, PluginFormat, PluginManifest, PluginType,
    RenderingConfig, TrustTier,
};

pub const DEFAULT_ISS_URL: &str = "https://api.wheretheiss.at/v1/satellites/25544";

pub struct IssPositionSource {
    client: reqwest::Client,
    url: String,
    manifest: PluginManifest,
}

impl IssPositionSource {
    pub fn new(url: impl Into<String>) -> Self {
        Self {
            client: reqwest::Client::new(),
            url: url.into(),
            manifest: PluginManifest {
                id: "iss".into(),
                name: "International Space Station".into(),
                version: "0.1.0".into(),
                description: Some("Live ISS position from Where the ISS at".into()),
                plugin_type: PluginType::DataLayer,
                format: PluginFormat::Declarative,
                trust: TrustTier::BuiltIn,
                capabilities: vec!["data:own".into(), "network:fetch".into()],
                category: PluginCategory::Space,
                icon: None,
                compatibility: None,
                requires: None,
                data_source: Some(DataSourceConfig {
                    url: DEFAULT_ISS_URL.into(),
                    method: "GET".into(),
                    poll_interval_ms: 5_000,
                    format: "json".into(),
                    headers: None,
                    auth: None,
                    body: None,
                    array_path: None,
                    stream_url: None,
                }),
                field_mapping: None,
                data_file: None,
                rendering: Some(RenderingConfig {
                    entity_type: "model".into(),
                    color: Some("#22d3ee".into()),
                    icon: None,
                    icon_color: None,
                    icon_scale: None,
                    size_field: None,
                    label_field: None,
                    model_url: None,
                    min_zoom_level: None,
                    cluster_enabled: false,
                    cluster_distance: None,
                    max_entities: Some(1),
                }),
                entry: None,
                assets: vec![],
                extends: vec![],
                mcp_tools: vec![],
                mcp_capabilities: vec!["point-layer".into(), "space".into()],
                local_data: vec![],
                source_metadata: None,
            },
        }
    }

    pub fn parse_payload(payload: &Value) -> Result<Vec<GeoEntity>, IngestError> {
        let latitude = payload
            .get("latitude")
            .and_then(Value::as_f64)
            .ok_or_else(|| IngestError::Malformed("ISS latitude missing".into()))?;
        let longitude = payload
            .get("longitude")
            .and_then(Value::as_f64)
            .ok_or_else(|| IngestError::Malformed("ISS longitude missing".into()))?;
        let unix = payload
            .get("timestamp")
            .and_then(Value::as_i64)
            .ok_or_else(|| IngestError::Malformed("ISS timestamp missing".into()))?;
        let timestamp = DateTime::from_timestamp(unix, 0)
            .ok_or_else(|| IngestError::Malformed("ISS timestamp out of range".into()))?;
        if !(-90.0..=90.0).contains(&latitude) || !(-180.0..=180.0).contains(&longitude) {
            return Err(IngestError::Malformed(
                "ISS coordinates out of range".into(),
            ));
        }
        let altitude_meters = payload
            .get("altitude")
            .and_then(Value::as_f64)
            .map(|kilometers| kilometers * 1_000.0);
        let mut entity = GeoEntity::new("iss", "iss", latitude, longitude, timestamp);
        entity.altitude = altitude_meters;
        entity.speed = payload.get("velocity").and_then(Value::as_f64);
        entity.label = payload
            .get("name")
            .and_then(Value::as_str)
            .map(str::to_owned)
            .or_else(|| Some("International Space Station".into()));
        for key in ["visibility", "footprint", "units"] {
            if let Some(value) = payload.get(key) {
                entity.properties.insert(key.into(), value.clone());
            }
        }
        Ok(vec![entity])
    }
}

#[async_trait]
impl EntitySource for IssPositionSource {
    fn manifest(&self) -> &PluginManifest {
        &self.manifest
    }

    async fn fetch_entities(&self) -> Result<Vec<GeoEntity>, IngestError> {
        let _permit = crate::support::acquire_fetch_permit().await;
        let payload = self
            .client
            .get(&self.url)
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;
        Self::parse_payload(&payload)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parses_wheretheiss_payload() {
        let payload = json!({
            "id": 25544,
            "name": "iss",
            "latitude": 35.7,
            "longitude": -78.6,
            "altitude": 431.6,
            "velocity": 27557.0,
            "visibility": "daylight",
            "footprint": 4500.0,
            "timestamp": 1_700_000_000_i64,
            "units": "kilometers"
        });
        let entities = IssPositionSource::parse_payload(&payload).unwrap();
        assert_eq!(entities.len(), 1);
        assert_eq!(entities[0].id, "iss");
        assert_eq!(entities[0].altitude, Some(431_600.0));
        assert_eq!(entities[0].speed, Some(27_557.0));
    }
}
