use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

pub type Properties = Map<String, Value>;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct GeoPosition {
    pub latitude: f64,
    pub longitude: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub altitude_meters: Option<f64>,
}

impl GeoPosition {
    pub fn new(latitude: f64, longitude: f64) -> Result<Self, PositionError> {
        if !(-90.0..=90.0).contains(&latitude) {
            return Err(PositionError::InvalidLatitude(latitude));
        }
        if !(-180.0..=180.0).contains(&longitude) {
            return Err(PositionError::InvalidLongitude(longitude));
        }
        Ok(Self {
            latitude,
            longitude,
            altitude_meters: None,
        })
    }

    pub fn with_altitude(mut self, altitude_meters: f64) -> Self {
        self.altitude_meters = Some(altitude_meters);
        self
    }
}

#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum PositionError {
    #[error("latitude {0} is outside [-90, 90]")]
    InvalidLatitude(f64),
    #[error("longitude {0} is outside [-180, 180]")]
    InvalidLongitude(f64),
}

/// Direct Rust translation of the upstream `GeoEntity` wire/data contract.
///
/// The upstream TypeScript shape intentionally uses flat WGS84 fields and
/// `pluginId`; do not replace these with a nested position or layer-centric
/// identifier when serializing entities.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GeoEntity {
    pub id: String,
    #[serde(rename = "pluginId")]
    pub plugin_id: String,
    pub latitude: f64,
    pub longitude: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub altitude: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub heading: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speed: Option<f64>,
    pub timestamp: DateTime<Utc>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[serde(default)]
    pub properties: Properties,
}

impl GeoEntity {
    pub fn new(
        id: impl Into<String>,
        plugin_id: impl Into<String>,
        latitude: f64,
        longitude: f64,
        timestamp: DateTime<Utc>,
    ) -> Self {
        Self {
            id: id.into(),
            plugin_id: plugin_id.into(),
            latitude,
            longitude,
            altitude: None,
            heading: None,
            speed: None,
            timestamp,
            label: None,
            properties: Properties::new(),
        }
    }

    pub fn position(&self) -> GeoPosition {
        GeoPosition {
            latitude: self.latitude,
            longitude: self.longitude,
            altitude_meters: self.altitude,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_position_bounds() {
        assert!(GeoPosition::new(0.0, 0.0).is_ok());
        assert!(GeoPosition::new(91.0, 0.0).is_err());
        assert!(GeoPosition::new(0.0, 181.0).is_err());
    }

    #[test]
    fn entity_serializes_with_upstream_field_names() {
        let entity = GeoEntity::new("id", "plugin", 1.0, 2.0, Utc::now());
        let json = serde_json::to_value(entity).unwrap();
        assert_eq!(json["pluginId"], "plugin");
        assert!(json.get("layerId").is_none());
        assert!(json.get("position").is_none());
    }
}

/// Runtime deployment edition wire value shared by auth, plugins, and server
/// configuration.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Edition {
    Local,
    Cloud,
    Demo,
}

impl Edition {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Local => "local",
            Self::Cloud => "cloud",
            Self::Demo => "demo",
        }
    }
}
