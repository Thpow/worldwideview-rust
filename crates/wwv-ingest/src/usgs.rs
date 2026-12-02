use crate::{EntitySource, IngestError};
use async_trait::async_trait;
use chrono::DateTime;
use serde_json::Value;
use wwv_core::{
    DataSourceConfig, GeoEntity, PluginCategory, PluginFormat, PluginManifest, PluginType,
    RenderingConfig, TrustTier,
};

pub const DEFAULT_USGS_URL: &str =
    "https://earthquake.usgs.gov/earthquakes/feed/v1.0/summary/all_day.geojson";

pub struct UsgsEarthquakeSource {
    client: reqwest::Client,
    url: String,
    manifest: PluginManifest,
}

impl UsgsEarthquakeSource {
    pub fn new(url: impl Into<String>) -> Self {
        Self {
            client: reqwest::Client::new(),
            url: url.into(),
            manifest: PluginManifest {
                id: "earthquakes".into(),
                name: "Earthquakes".into(),
                version: "0.1.0".into(),
                description: Some("USGS real-time earthquake feed".into()),
                plugin_type: PluginType::DataLayer,
                format: PluginFormat::Declarative,
                trust: TrustTier::BuiltIn,
                capabilities: vec!["data:own".into(), "network:fetch".into()],
                category: PluginCategory::NaturalDisaster,
                icon: None,
                compatibility: None,
                requires: None,
                data_source: Some(DataSourceConfig {
                    url: DEFAULT_USGS_URL.into(),
                    method: "GET".into(),
                    poll_interval_ms: 60_000,
                    format: "geojson".into(),
                    headers: None,
                    auth: None,
                    body: None,
                    array_path: Some("features".into()),
                    stream_url: None,
                }),
                field_mapping: None,
                data_file: None,
                rendering: Some(RenderingConfig {
                    entity_type: "point".into(),
                    color: Some("#f59e0b".into()),
                    icon: None,
                    icon_color: None,
                    icon_scale: None,
                    size_field: None,
                    label_field: None,
                    model_url: None,
                    min_zoom_level: None,
                    cluster_enabled: true,
                    cluster_distance: Some(48),
                    max_entities: Some(5_000),
                }),
                entry: None,
                assets: vec![],
                extends: vec![],
                mcp_tools: vec![],
                mcp_capabilities: vec!["point-layer".into(), "natural-disaster".into()],
                local_data: vec![],
                source_metadata: None,
            },
        }
    }

    pub fn parse_geojson(payload: &Value) -> Result<Vec<GeoEntity>, IngestError> {
        let features = payload
            .get("features")
            .and_then(Value::as_array)
            .ok_or_else(|| IngestError::Malformed("missing GeoJSON features array".into()))?;

        let mut entities = Vec::with_capacity(features.len());
        for feature in features {
            let coordinates = feature
                .pointer("/geometry/coordinates")
                .and_then(Value::as_array)
                .ok_or_else(|| {
                    IngestError::Malformed("earthquake feature missing coordinates".into())
                })?;
            let longitude = coordinates
                .first()
                .and_then(Value::as_f64)
                .ok_or_else(|| IngestError::Malformed("earthquake longitude missing".into()))?;
            let latitude = coordinates
                .get(1)
                .and_then(Value::as_f64)
                .ok_or_else(|| IngestError::Malformed("earthquake latitude missing".into()))?;
            let depth_meters = coordinates.get(2).and_then(Value::as_f64).unwrap_or(0.0) * 1_000.0;
            let properties = feature.get("properties").cloned().unwrap_or(Value::Null);
            let millis = properties
                .get("time")
                .and_then(Value::as_i64)
                .ok_or_else(|| IngestError::Malformed("earthquake timestamp missing".into()))?;
            let timestamp = DateTime::from_timestamp_millis(millis).ok_or_else(|| {
                IngestError::Malformed("earthquake timestamp out of range".into())
            })?;
            let id = feature
                .get("id")
                .and_then(Value::as_str)
                .unwrap_or("unknown")
                .to_owned();
            let place = properties
                .get("place")
                .and_then(Value::as_str)
                .unwrap_or("Earthquake");
            let magnitude = properties.get("mag").and_then(Value::as_f64);

            if !(-90.0..=90.0).contains(&latitude) || !(-180.0..=180.0).contains(&longitude) {
                return Err(IngestError::Malformed(
                    "earthquake coordinates out of range".into(),
                ));
            }
            let mut entity = GeoEntity::new(id, "earthquakes", latitude, longitude, timestamp);
            entity.altitude = Some(depth_meters);
            entity.label = Some(place.to_owned());
            if let Value::Object(map) = properties {
                entity.properties = map;
            }
            if let Some(magnitude) = magnitude {
                entity
                    .properties
                    .insert("magnitude".into(), Value::from(magnitude));
            }
            entities.push(entity);
        }
        Ok(entities)
    }
}

#[async_trait]
impl EntitySource for UsgsEarthquakeSource {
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
        Self::parse_geojson(&payload)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parses_usgs_feature() {
        let payload = json!({
            "type": "FeatureCollection",
            "features": [{
                "id": "us7000test",
                "properties": {"mag": 4.2, "place": "10km N of Testville", "time": 1_700_000_000_000_i64},
                "geometry": {"type": "Point", "coordinates": [-78.6, 35.7, 9.5]}
            }]
        });
        let entities = UsgsEarthquakeSource::parse_geojson(&payload).unwrap();
        assert_eq!(entities.len(), 1);
        assert_eq!(entities[0].id, "us7000test");
        assert_eq!(entities[0].plugin_id, "earthquakes");
        assert_eq!(entities[0].altitude, Some(9_500.0));
    }
}
