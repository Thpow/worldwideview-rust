use crate::GeoPosition;
use serde::{Deserialize, Serialize};

const EARTH_RADIUS_METERS: f64 = 6_371_008.8;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct BoundingBox {
    pub min_latitude: f64,
    pub min_longitude: f64,
    pub max_latitude: f64,
    pub max_longitude: f64,
}

impl BoundingBox {
    pub fn contains(&self, position: &GeoPosition) -> bool {
        let lat_ok =
            position.latitude >= self.min_latitude && position.latitude <= self.max_latitude;
        let lon_ok = if self.min_longitude <= self.max_longitude {
            position.longitude >= self.min_longitude && position.longitude <= self.max_longitude
        } else {
            position.longitude >= self.min_longitude || position.longitude <= self.max_longitude
        };
        lat_ok && lon_ok
    }
}

pub fn haversine_meters(a: &GeoPosition, b: &GeoPosition) -> f64 {
    let lat1 = a.latitude.to_radians();
    let lat2 = b.latitude.to_radians();
    let dlat = lat2 - lat1;
    let dlon = (b.longitude - a.longitude).to_radians();
    let h = (dlat / 2.0).sin().powi(2) + lat1.cos() * lat2.cos() * (dlon / 2.0).sin().powi(2);
    2.0 * EARTH_RADIUS_METERS * h.sqrt().asin()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn antimeridian_boxes_match() {
        let bbox = BoundingBox {
            min_latitude: -10.0,
            min_longitude: 170.0,
            max_latitude: 10.0,
            max_longitude: -170.0,
        };
        assert!(bbox.contains(&GeoPosition::new(0.0, 179.0).unwrap()));
        assert!(bbox.contains(&GeoPosition::new(0.0, -179.0).unwrap()));
        assert!(!bbox.contains(&GeoPosition::new(0.0, 0.0).unwrap()));
    }

    #[test]
    fn equatorial_degree_is_approximately_111km() {
        let a = GeoPosition::new(0.0, 0.0).unwrap();
        let b = GeoPosition::new(0.0, 1.0).unwrap();
        let distance = haversine_meters(&a, &b);
        assert!((distance - 111_195.0).abs() < 500.0);
    }
}
