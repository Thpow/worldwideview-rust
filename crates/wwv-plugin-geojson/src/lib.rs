#![forbid(unsafe_code)]

//! Direct Rust translation of the upstream built-in GeoJSON importer plugin.

use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use unicode_normalization::UnicodeNormalization;
use wwv_core::GeoEntity;
#[cfg(feature = "plugin-sdk")]
use wwv_plugin_sdk::{CesiumEntityOptions, LayerConfig, TimeRange};

pub const LAYER_COLORS: [&str; 8] = [
    "#00e5ff", "#ff6d00", "#76ff03", "#d500f9", "#ffea00", "#ff1744", "#00bfa5", "#651fff",
];

pub fn pick_layer_color(index: usize) -> &'static str {
    LAYER_COLORS[index % LAYER_COLORS.len()]
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum GeoJsonGeometry {
    Point {
        coordinates: Vec<f64>,
    },
    LineString {
        coordinates: Vec<Vec<f64>>,
    },
    Polygon {
        coordinates: Vec<Vec<Vec<f64>>>,
    },
    MultiPoint {
        coordinates: Vec<Vec<f64>>,
    },
    MultiLineString {
        coordinates: Vec<Vec<Vec<f64>>>,
    },
    MultiPolygon {
        coordinates: Vec<Vec<Vec<Vec<f64>>>>,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GeoJsonFeatureId {
    String(String),
    Number(f64),
}

impl GeoJsonFeatureId {
    fn as_lossy_string(&self) -> String {
        match self {
            Self::String(value) => value.clone(),
            Self::Number(value) => {
                if value.fract() == 0.0 {
                    format!("{}", *value as i64)
                } else {
                    value.to_string()
                }
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GeoJsonFeature {
    #[serde(rename = "type")]
    pub feature_type: String,
    pub geometry: GeoJsonGeometry,
    #[serde(default)]
    pub properties: Map<String, Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<GeoJsonFeatureId>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GeoJsonFeatureCollection {
    #[serde(rename = "type")]
    pub collection_type: String,
    pub features: Vec<GeoJsonFeature>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ImportedLayer {
    pub id: String,
    pub name: String,
    pub description: String,
    pub color: String,
    pub visible: bool,
    #[serde(rename = "featureCollection")]
    pub feature_collection: GeoJsonFeatureCollection,
}

#[derive(Debug, Clone, PartialEq)]
struct RepresentativePoint {
    lat: f64,
    lon: f64,
    alt: Option<f64>,
}

fn first_coordinates(coordinates: &[Vec<f64>]) -> (f64, f64) {
    let first = coordinates.first();
    (
        first.and_then(|point| point.get(1)).copied().unwrap_or(0.0),
        first
            .and_then(|point| point.first())
            .copied()
            .unwrap_or(0.0),
    )
}

fn representative_point(geometry: &GeoJsonGeometry) -> RepresentativePoint {
    match geometry {
        GeoJsonGeometry::Point { coordinates } => RepresentativePoint {
            lat: coordinates.get(1).copied().unwrap_or(0.0),
            lon: coordinates.first().copied().unwrap_or(0.0),
            alt: coordinates.get(2).copied(),
        },
        GeoJsonGeometry::MultiPoint { coordinates }
        | GeoJsonGeometry::LineString { coordinates } => {
            let (lat, lon) = first_coordinates(coordinates);
            RepresentativePoint {
                lat,
                lon,
                alt: None,
            }
        }
        GeoJsonGeometry::Polygon { coordinates }
        | GeoJsonGeometry::MultiLineString { coordinates } => {
            let (lat, lon) = coordinates
                .first()
                .map(|ring| first_coordinates(ring))
                .unwrap_or((0.0, 0.0));
            RepresentativePoint {
                lat,
                lon,
                alt: None,
            }
        }
        GeoJsonGeometry::MultiPolygon { coordinates } => {
            let (lat, lon) = coordinates
                .first()
                .and_then(|polygon| polygon.first())
                .map(|ring| first_coordinates(ring))
                .unwrap_or((0.0, 0.0));
            RepresentativePoint {
                lat,
                lon,
                alt: None,
            }
        }
    }
}

fn transliterate(text: &str) -> String {
    let decomposed = text
        .nfd()
        .filter(|c| !('\u{0300}'..='\u{036f}').contains(c))
        .collect::<String>();
    decomposed
        .chars()
        .map(|c| {
            if c.is_ascii() {
                return c.to_string();
            }
            match c {
                'Đ' => "D".into(),
                'đ' => "d".into(),
                'Ø' => "O".into(),
                'ø' => "o".into(),
                'Ł' => "L".into(),
                'ł' => "l".into(),
                'Ð' => "D".into(),
                'ð' => "d".into(),
                'Þ' => "Th".into(),
                'þ' => "th".into(),
                'ß' => "ss".into(),
                'Æ' => "AE".into(),
                'æ' => "ae".into(),
                'Œ' => "OE".into(),
                'œ' => "oe".into(),
                _ => c.to_string(),
            }
        })
        .collect()
}

fn geometry_type(geometry: &GeoJsonGeometry) -> &'static str {
    match geometry {
        GeoJsonGeometry::Point { .. } => "Point",
        GeoJsonGeometry::LineString { .. } => "LineString",
        GeoJsonGeometry::Polygon { .. } => "Polygon",
        GeoJsonGeometry::MultiPoint { .. } => "MultiPoint",
        GeoJsonGeometry::MultiLineString { .. } => "MultiLineString",
        GeoJsonGeometry::MultiPolygon { .. } => "MultiPolygon",
    }
}

/// Direct translation of upstream `featuresToEntities`.
pub fn features_to_entities(features: &[GeoJsonFeature], layer_id: &str) -> Vec<GeoEntity> {
    features
        .iter()
        .enumerate()
        .map(|(index, feature)| {
            let point = representative_point(&feature.geometry);
            let feature_id = feature
                .id
                .as_ref()
                .map(GeoJsonFeatureId::as_lossy_string)
                .unwrap_or_else(|| index.to_string());
            let mut entity = GeoEntity::new(
                format!("{layer_id}-{feature_id}"),
                "geojson-importer",
                point.lat,
                point.lon,
                Utc::now(),
            );
            entity.altitude = point.alt;
            entity.label = feature
                .properties
                .get("name")
                .and_then(Value::as_str)
                .map(transliterate);
            entity.properties = feature.properties.clone();
            entity
                .properties
                .insert("_layerId".into(), Value::from(layer_id));
            entity.properties.insert(
                "_geometryType".into(),
                Value::from(geometry_type(&feature.geometry)),
            );
            entity
        })
        .collect()
}

#[derive(Debug, Clone, PartialEq)]
pub struct NormalizeResult {
    pub collection: GeoJsonFeatureCollection,
    pub skipped_count: usize,
    pub geometry_types: Vec<String>,
}

fn valid_coordinate(pair: &[f64]) -> bool {
    pair.len() >= 2 && (-180.0..=180.0).contains(&pair[0]) && (-90.0..=90.0).contains(&pair[1])
}

fn valid_geometry(geometry: &GeoJsonGeometry) -> bool {
    match geometry {
        GeoJsonGeometry::Point { coordinates } => valid_coordinate(coordinates),
        GeoJsonGeometry::LineString { coordinates }
        | GeoJsonGeometry::MultiPoint { coordinates } => {
            coordinates.iter().all(|pair| valid_coordinate(pair))
        }
        GeoJsonGeometry::Polygon { coordinates }
        | GeoJsonGeometry::MultiLineString { coordinates } => coordinates
            .iter()
            .all(|ring| ring.iter().all(|pair| valid_coordinate(pair))),
        GeoJsonGeometry::MultiPolygon { coordinates } => coordinates.iter().all(|polygon| {
            polygon
                .iter()
                .all(|ring| ring.iter().all(|pair| valid_coordinate(pair)))
        }),
    }
}

fn numeric(value: &Value) -> Option<f64> {
    value.as_f64().or_else(|| {
        value
            .as_str()
            .filter(|raw| !raw.trim().is_empty())
            .and_then(|raw| raw.parse::<f64>().ok())
    })
}

fn field_score(key: &str, patterns: &[&str]) -> Option<usize> {
    let lower = key.to_lowercase();
    if let Some(index) = patterns.iter().position(|pattern| *pattern == lower) {
        return Some(index);
    }
    patterns
        .iter()
        .enumerate()
        .find(|(_, pattern)| lower.contains(**pattern))
        .map(|(index, _)| patterns.len() + index)
}

fn best_field(row: &Map<String, Value>, patterns: &[&str]) -> Option<String> {
    row.iter()
        .filter(|(_, value)| numeric(value).is_some())
        .filter_map(|(key, _)| field_score(key, patterns).map(|score| (score, key.clone())))
        .min_by_key(|(score, _)| *score)
        .map(|(_, key)| key)
}

fn convert_rows(rows: &[Value]) -> Result<GeoJsonFeatureCollection, String> {
    if rows.is_empty() {
        return Err("Input must be a non-empty array of objects.".into());
    }
    let Some(first) = rows.first().and_then(Value::as_object) else {
        return Err("Input must be a non-empty array of objects.".into());
    };
    let lat_key = best_field(
        first,
        &[
            "latitude",
            "lat",
            "loclat",
            "coord_lat",
            "geo_lat",
            "location_lat",
            "point_lat",
            "pos_lat",
            "y",
        ],
    );
    let lon_key = best_field(
        first,
        &[
            "longitude",
            "lng",
            "lon",
            "long",
            "loclon",
            "coord_lon",
            "coord_lng",
            "geo_lon",
            "geo_lng",
            "location_lon",
            "location_lng",
            "point_lon",
            "pos_lon",
            "x",
        ],
    );
    let (Some(lat_key), Some(lon_key)) = (lat_key, lon_key) else {
        return Err("Could not auto-detect latitude/longitude fields.".into());
    };
    let alt_key = best_field(
        first,
        &[
            "altitude",
            "alt",
            "elevation",
            "height",
            "altitude_ft",
            "altitude_m",
            "elev",
            "geo_altitude",
        ],
    );
    let mut features = Vec::new();
    for row_value in rows {
        let Some(row) = row_value.as_object() else {
            continue;
        };
        let (Some(lat), Some(lon)) = (
            row.get(&lat_key).and_then(numeric),
            row.get(&lon_key).and_then(numeric),
        ) else {
            continue;
        };
        let altitude = alt_key
            .as_ref()
            .and_then(|key| row.get(key))
            .and_then(numeric);
        let coordinates = if let Some(altitude) = altitude {
            vec![lon, lat, altitude]
        } else {
            vec![lon, lat]
        };
        let mut properties = Map::new();
        for (key, value) in row {
            if key != &lat_key && key != &lon_key && Some(key) != alt_key.as_ref() {
                properties.insert(key.clone(), value.clone());
            }
        }
        features.push(GeoJsonFeature {
            feature_type: "Feature".into(),
            geometry: GeoJsonGeometry::Point { coordinates },
            properties,
            id: None,
        });
    }
    Ok(GeoJsonFeatureCollection {
        collection_type: "FeatureCollection".into(),
        features,
    })
}

/// Direct Rust translation of upstream `normalizeToGeoJson` for textual input.
pub fn normalize_to_geojson(input: &str) -> Result<NormalizeResult, String> {
    if input.trim().is_empty() {
        return Err("Input is empty or undefined.".into());
    }
    let parsed: Value =
        serde_json::from_str(input.trim()).map_err(|_| "Input is not valid JSON.".to_owned())?;
    let raw = if let Some(rows) = parsed.as_array() {
        convert_rows(rows)?
    } else if parsed.get("type").and_then(Value::as_str) == Some("FeatureCollection") {
        serde_json::from_value::<GeoJsonFeatureCollection>(parsed)
            .map_err(|_| "Unrecognized FeatureCollection format.".to_owned())?
    } else if parsed.get("type").and_then(Value::as_str) == Some("Feature") {
        let feature = serde_json::from_value::<GeoJsonFeature>(parsed)
            .map_err(|_| "Unrecognized Feature format.".to_owned())?;
        GeoJsonFeatureCollection {
            collection_type: "FeatureCollection".into(),
            features: vec![feature],
        }
    } else {
        let geometry = serde_json::from_value::<GeoJsonGeometry>(parsed).map_err(|_| {
            "Unrecognized format. Expected GeoJSON or an array of objects with lat/lon fields."
                .to_owned()
        })?;
        GeoJsonFeatureCollection {
            collection_type: "FeatureCollection".into(),
            features: vec![GeoJsonFeature {
                feature_type: "Feature".into(),
                geometry,
                properties: Map::new(),
                id: None,
            }],
        }
    };
    let mut valid = Vec::new();
    let mut skipped_count = 0;
    let mut geometry_types = Vec::new();
    for (index, mut feature) in raw.features.into_iter().enumerate() {
        if valid_geometry(&feature.geometry) {
            if feature.id.is_none() {
                feature.id = Some(GeoJsonFeatureId::String(format!("import-{index}")));
            }
            let kind = geometry_type(&feature.geometry).to_owned();
            if !geometry_types.contains(&kind) {
                geometry_types.push(kind);
            }
            valid.push(feature);
        } else {
            skipped_count += 1;
        }
    }
    if valid.is_empty() {
        return Err("No features with valid geometry found.".into());
    }
    Ok(NormalizeResult {
        collection: GeoJsonFeatureCollection {
            collection_type: "FeatureCollection".into(),
            features: valid,
        },
        skipped_count,
        geometry_types,
    })
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ImportedPluginConfig {
    pub id: String,
    pub name: String,
    pub description: String,
    pub color: String,
    #[serde(rename = "featureCollection")]
    pub feature_collection: GeoJsonFeatureCollection,
}

#[cfg(feature = "plugin-sdk")]
#[derive(Debug, Clone)]
pub struct GeoJsonImporterPlugin {
    pub id: String,
    pub name: String,
    pub description: String,
    pub category: String,
    pub version: String,
    color: String,
    entities: Vec<GeoEntity>,
}

#[cfg(feature = "plugin-sdk")]
impl GeoJsonImporterPlugin {
    /// Direct translation of upstream `createGeoJsonPlugin`.
    pub fn new(config: ImportedPluginConfig) -> Self {
        Self {
            id: config.id.clone(),
            name: config.name,
            description: config.description,
            category: "custom".into(),
            version: "1.0.0".into(),
            color: config.color,
            entities: features_to_entities(&config.feature_collection.features, &config.id),
        }
    }

    pub async fn fetch(&self, _time_range: &TimeRange) -> Vec<GeoEntity> {
        self.entities.clone()
    }

    pub fn get_polling_interval(&self) -> u64 {
        9_999_999
    }

    pub fn get_layer_config(&self) -> LayerConfig {
        LayerConfig {
            color: self.color.clone(),
            icon_url: None,
            cluster_enabled: true,
            cluster_distance: 40,
            min_zoom_level: None,
            max_entities: None,
            disable_default_rendering: None,
        }
    }

    pub fn render_entity(&self) -> CesiumEntityOptions {
        CesiumEntityOptions {
            entity_type: "point".into(),
            color: Some(self.color.clone()),
            size: Some(8.0),
            icon_url: None,
            rotation: None,
            outline_color: Some("#ffffff".into()),
            outline_width: Some(1.0),
            label_text: None,
            label_font: None,
            distance_display_condition: None,
            disable_depth_test_distance: None,
            icon_color: None,
            icon_scale: None,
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
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn feature_collection() -> GeoJsonFeatureCollection {
        serde_json::from_value(json!({
            "type":"FeatureCollection",
            "features":[
                {"type":"Feature","id":"a","geometry":{"type":"Point","coordinates":[174.7,-36.8,10.0]},"properties":{"name":"Škoda Café"}},
                {"type":"Feature","geometry":{"type":"LineString","coordinates":[[1.0,2.0],[3.0,4.0]]},"properties":{}},
                {"type":"Feature","geometry":{"type":"MultiPolygon","coordinates":[[[[5.0,6.0],[7.0,8.0]]]]},"properties":{}}
            ]
        })).unwrap()
    }

    #[test]
    fn transliterates_using_upstream_rules() {
        assert_eq!(transliterate("Škoda Café"), "Skoda Cafe");
        assert_eq!(transliterate("Øresund Łódź"), "Oresund Lodz");
    }

    #[test]
    fn converts_features_with_upstream_shape() {
        let entities = features_to_entities(&feature_collection().features, "layer1");
        assert_eq!(entities.len(), 3);
        assert_eq!(entities[0].id, "layer1-a");
        assert_eq!(entities[0].plugin_id, "geojson-importer");
        assert_eq!(entities[0].latitude, -36.8);
        assert_eq!(entities[0].longitude, 174.7);
        assert_eq!(entities[0].altitude, Some(10.0));
        assert_eq!(entities[0].label.as_deref(), Some("Skoda Cafe"));
        assert_eq!(entities[0].properties["_layerId"], json!("layer1"));
        assert_eq!(entities[1].id, "layer1-1");
        assert_eq!(entities[1].latitude, 2.0);
        assert_eq!(entities[2].latitude, 6.0);
    }

    #[test]
    fn plugin_contract_matches_upstream() {
        let plugin = GeoJsonImporterPlugin::new(ImportedPluginConfig {
            id: "geojson-test".into(),
            name: "Test import".into(),
            description: "desc".into(),
            color: pick_layer_color(1).into(),
            feature_collection: feature_collection(),
        });
        assert_eq!(plugin.get_polling_interval(), 9_999_999);
        assert_eq!(plugin.get_layer_config().color, "#ff6d00");
        assert_eq!(plugin.render_entity().size, Some(8.0));
    }
}

#[cfg(feature = "plugin-sdk")]
#[async_trait::async_trait]
impl wwv_plugin_sdk::WorldPlugin for GeoJsonImporterPlugin {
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
        &self.category
    }
    fn version(&self) -> &str {
        &self.version
    }

    async fn fetch(
        &self,
        time_range: &wwv_plugin_sdk::TimeRange,
    ) -> Result<Vec<GeoEntity>, wwv_plugin_sdk::PluginError> {
        Ok(GeoJsonImporterPlugin::fetch(self, time_range).await)
    }

    fn get_polling_interval(&self) -> u64 {
        GeoJsonImporterPlugin::get_polling_interval(self)
    }

    fn get_layer_config(&self) -> wwv_plugin_sdk::LayerConfig {
        GeoJsonImporterPlugin::get_layer_config(self)
    }

    fn render_entity(&self, _entity: &GeoEntity) -> wwv_plugin_sdk::CesiumEntityOptions {
        GeoJsonImporterPlugin::render_entity(self)
    }
}
