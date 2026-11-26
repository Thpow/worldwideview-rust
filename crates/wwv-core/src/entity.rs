use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

pub type Properties = Map<String, Value>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum EntityKind {
    Aircraft,
    Vessel,
    Satellite,
    Earthquake,
    Weather,
    Incident,
    Infrastructure,
    Camera,
    Person,
    Unknown,
}

impl Default for EntityKind {
    fn default() -> Self {
        Self::Unknown
    }
}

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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GeoEntity {
    pub id: String,
    #[serde(rename = "layerId")]
    pub layer_id: String,
    pub position: GeoPosition,
    #[serde(default)]
    pub kind: EntityKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub heading_degrees: Option<f64>,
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
        layer_id: impl Into<String>,
        position: GeoPosition,
        timestamp: DateTime<Utc>,
    ) -> Self {
        Self {
            id: id.into(),
            layer_id: layer_id.into(),
            position,
            kind: EntityKind::Unknown,
            heading_degrees: None,
            speed: None,
            timestamp,
            label: None,
            properties: Properties::new(),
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
}
