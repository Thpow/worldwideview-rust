//! Direct Rust translations of the upstream declarative plugin loaders.

use chrono::{DateTime, Utc};
use serde_json::Value;
use wwv_core::{FieldMapping, GeoEntity};

/// Resolve a dot-path with numeric bracket notation, matching
/// `getNestedValue(obj, "a.b[1].c")` in the upstream TypeScript runtime.
pub fn get_nested_value<'a>(obj: &'a Value, path: &str) -> Option<&'a Value> {
    if obj.is_null() || path.is_empty() {
        return None;
    }

    let mut current = obj;
    for segment in path_segments(path) {
        if segment.chars().all(|c| c.is_ascii_digit()) && !segment.is_empty() {
            let index = segment.parse::<usize>().ok()?;
            match current.as_array().and_then(|items| items.get(index)) {
                Some(next) => current = next,
                None => {
                    current = current.get(&segment)?;
                }
            }
        } else {
            current = current.get(&segment)?;
        }
    }
    Some(current)
}

fn path_segments(path: &str) -> Vec<String> {
    let mut segments = Vec::new();
    for dot_part in path.split('.').filter(|part| !part.is_empty()) {
        let mut rest = dot_part;
        while let Some(open) = rest.find('[') {
            if open > 0 {
                segments.push(rest[..open].to_owned());
            }
            let Some(close_relative) = rest[open..].find(']') else {
                break;
            };
            let close = open + close_relative;
            if close > open + 1 {
                segments.push(rest[open + 1..close].to_owned());
            }
            rest = &rest[close + 1..];
        }
        if !rest.is_empty() {
            segments.push(rest.to_owned());
        }
    }
    segments
}

/// Direct translation of upstream `mapJsonToEntities`.
pub fn map_json_to_entities(
    data: &Value,
    mapping: &FieldMapping,
    plugin_id: &str,
    array_path: Option<&str>,
) -> Vec<GeoEntity> {
    let empty = Vec::new();
    let items = if data.is_array() {
        data.as_array().unwrap()
    } else if let Some(path) = array_path {
        get_nested_value(data, path)
            .and_then(Value::as_array)
            .unwrap_or(&empty)
    } else {
        &empty
    };

    items
        .iter()
        .enumerate()
        .filter_map(|(index, item)| item_to_entity(item, index, mapping, plugin_id))
        .collect()
}

fn item_to_entity(
    item: &Value,
    index: usize,
    mapping: &FieldMapping,
    plugin_id: &str,
) -> Option<GeoEntity> {
    let latitude = as_number_opt(get_nested_value(item, &mapping.latitude))?;
    let longitude = as_number_opt(get_nested_value(item, &mapping.longitude))?;
    let raw_id = get_nested_value(item, &mapping.id).map(value_as_lossy_string);
    let id = format!(
        "{}-{}",
        plugin_id,
        raw_id.unwrap_or_else(|| index.to_string())
    );

    let mut entity = GeoEntity::new(
        id,
        plugin_id,
        latitude,
        longitude,
        mapping
            .timestamp
            .as_deref()
            .and_then(|path| get_nested_value(item, path))
            .map(parse_timestamp)
            .unwrap_or_else(Utc::now),
    );
    entity.altitude = mapping
        .altitude
        .as_deref()
        .and_then(|path| get_nested_value(item, path))
        .and_then(as_number);
    entity.heading = mapping
        .heading
        .as_deref()
        .and_then(|path| get_nested_value(item, path))
        .and_then(as_number);
    entity.speed = mapping
        .speed
        .as_deref()
        .and_then(|path| get_nested_value(item, path))
        .and_then(as_number);
    entity.label = mapping
        .label
        .as_deref()
        .and_then(|path| get_nested_value(item, path))
        .map(value_as_lossy_string);
    entity.properties = extract_properties(item, mapping);
    Some(entity)
}

/// Direct translation of upstream `mapGeoJsonToEntities`.
pub fn map_geojson_to_entities(
    data: &Value,
    mapping: &FieldMapping,
    plugin_id: &str,
) -> Vec<GeoEntity> {
    let Some(features) = data.get("features").and_then(Value::as_array) else {
        return vec![];
    };

    features
        .iter()
        .enumerate()
        .filter_map(|(index, feature)| {
            let coordinates = feature.pointer("/geometry/coordinates")?.as_array()?;
            if coordinates.len() < 2 {
                return None;
            }
            let longitude = coordinates[0].as_f64()?;
            let latitude = coordinates[1].as_f64()?;
            let raw_id = feature.get("id").map(value_as_lossy_string);
            let id = format!(
                "{}-{}",
                plugin_id,
                raw_id.unwrap_or_else(|| index.to_string())
            );
            let mut entity = GeoEntity::new(
                id,
                plugin_id,
                latitude,
                longitude,
                mapping
                    .timestamp
                    .as_deref()
                    .and_then(|path| get_nested_value(feature, path))
                    .map(parse_timestamp)
                    .unwrap_or_else(Utc::now),
            );
            entity.altitude = coordinates.get(2).and_then(Value::as_f64);
            entity.heading = mapping
                .heading
                .as_deref()
                .and_then(|path| get_nested_value(feature, path))
                .and_then(as_number);
            entity.speed = mapping
                .speed
                .as_deref()
                .and_then(|path| get_nested_value(feature, path))
                .and_then(as_number);
            entity.label = mapping
                .label
                .as_deref()
                .and_then(|path| get_nested_value(feature, path))
                .map(value_as_lossy_string);
            entity.properties = extract_properties(feature, mapping);
            Some(entity)
        })
        .collect()
}

fn extract_properties(item: &Value, mapping: &FieldMapping) -> wwv_core::entity::Properties {
    let mut result = wwv_core::entity::Properties::new();
    for (key, path) in &mapping.properties {
        if let Some(value) = get_nested_value(item, path) {
            result.insert(key.clone(), value.clone());
        }
    }
    result
}

fn as_number_opt(value: Option<&Value>) -> Option<f64> {
    value.and_then(as_number)
}

fn as_number(value: &Value) -> Option<f64> {
    let number = match value {
        Value::Number(number) => number.as_f64(),
        Value::String(raw) => raw.parse::<f64>().ok(),
        _ => None,
    }?;
    number.is_finite().then_some(number)
}

fn value_as_lossy_string(value: &Value) -> String {
    match value {
        Value::String(raw) => raw.clone(),
        other => other.to_string(),
    }
}

fn parse_timestamp(value: &Value) -> DateTime<Utc> {
    match value {
        Value::Number(number) => number
            .as_i64()
            .and_then(DateTime::from_timestamp_millis)
            .unwrap_or_else(Utc::now),
        Value::String(raw) => DateTime::parse_from_rfc3339(raw)
            .map(|timestamp| timestamp.with_timezone(&Utc))
            .unwrap_or_else(|_| Utc::now()),
        _ => Utc::now(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::collections::BTreeMap;

    fn mapping() -> FieldMapping {
        FieldMapping {
            id: "id".into(),
            latitude: "lat".into(),
            longitude: "lon".into(),
            altitude: None,
            heading: None,
            speed: None,
            label: None,
            timestamp: None,
            properties: BTreeMap::new(),
        }
    }

    #[test]
    fn nested_values_support_dot_and_bracket_paths() {
        let data = json!({"features":[{"geometry":{"coordinates":[174.7,-36.8,100]}}]});
        assert_eq!(
            get_nested_value(&data, "features[0].geometry.coordinates[1]"),
            Some(&json!(-36.8))
        );
    }

    #[test]
    fn json_mapping_resolves_array_path_and_prefixes_id() {
        let data = json!({"wrapper":{"items":[{"id":1,"lat":10.0,"lon":20.0}]}});
        let entities = map_json_to_entities(&data, &mapping(), "plugin1", Some("wrapper.items"));
        assert_eq!(entities.len(), 1);
        assert_eq!(entities[0].id, "plugin1-1");
        assert_eq!(entities[0].plugin_id, "plugin1");
    }

    #[test]
    fn json_mapping_skips_missing_coordinates() {
        let data = json!([{"id":1,"lat":10.0},{"id":2,"lon":20.0}]);
        assert!(map_json_to_entities(&data, &mapping(), "plugin1", None).is_empty());
    }

    #[test]
    fn geojson_mapping_uses_coordinate_order() {
        let data = json!({"features":[{"id":"a","geometry":{"coordinates":[20.0,10.0,5.0]},"properties":{}}]});
        let entities = map_geojson_to_entities(&data, &mapping(), "plugin1");
        assert_eq!(entities.len(), 1);
        assert_eq!(entities[0].longitude, 20.0);
        assert_eq!(entities[0].latitude, 10.0);
        assert_eq!(entities[0].altitude, Some(5.0));
    }

    // Mirrors upstream src/core/plugins/loaders/getNestedValue.test.ts.
    #[test]
    fn nested_value_resolves_simple_dot_and_top_level_paths() {
        let data = json!({"a":{"b":{"c":42}},"name":"test"});
        assert_eq!(get_nested_value(&data, "a.b.c"), Some(&json!(42)));
        assert_eq!(get_nested_value(&data, "name"), Some(&json!("test")));
        assert_eq!(
            get_nested_value(&json!({"items":[10,20,30]}), "items[1]"),
            Some(&json!(20))
        );
        assert_eq!(
            get_nested_value(&json!({"properties":{"mag":"5.2"}}), "properties.mag"),
            Some(&json!("5.2"))
        );
    }

    #[test]
    fn nested_value_returns_none_for_missing_null_or_empty() {
        assert_eq!(get_nested_value(&json!({"a":1}), "a.b.c"), None);
        assert_eq!(get_nested_value(&json!(null), "a.b"), None);
        assert_eq!(get_nested_value(&json!({"a":1}), ""), None);
    }

    #[test]
    fn nested_value_never_panics_on_arbitrary_paths() {
        // Mini-fuzz mirroring the upstream fast-check property: any object shape
        // and any path string must resolve without panicking.
        let shapes = [
            json!({"a":[1,{"b":null}]}),
            json!([{"x":"y"}]),
            json!("scalar"),
            json!({}),
        ];
        for data in &shapes {
            for path in [
                "a[0].b",
                "[",
                "]",
                "a..b",
                "a[abc]",
                "a[99999]",
                ".",
                "a.b.c.d.e",
                "0",
                "[0]",
                "a[",
                "a]",
            ] {
                let _ = get_nested_value(data, path);
            }
        }
    }

    // Mirrors upstream mapJsonToEntities.test.ts.
    #[test]
    fn json_mapping_returns_empty_for_non_array_path() {
        let data = json!({"wrapper":{"items":"not-an-array"}});
        assert!(
            map_json_to_entities(&data, &mapping(), "plugin1", Some("wrapper.items")).is_empty()
        );
    }

    #[test]
    fn json_mapping_drops_non_finite_and_invalid_fields() {
        let mut edge = mapping();
        edge.speed = Some("speed".into());
        edge.altitude = Some("alt".into());
        edge.timestamp = Some("time".into());
        let data = json!([{
            "id":1,"lat":10.0,"lon":20.0,
            "speed":null,"alt":"Infinity","time":"invalid-date"
        }]);
        let entities = map_json_to_entities(&data, &edge, "plugin1", None);
        assert_eq!(entities.len(), 1);
        assert_eq!(entities[0].speed, None);
        assert_eq!(entities[0].altitude, None);
        // invalid timestamp falls back to a valid Date (upstream: new Date())
        assert!(entities[0].timestamp.timestamp_millis() > 0);
    }

    #[test]
    fn json_mapping_skips_null_coordinates() {
        let data = json!([{"id":3,"lat":null,"lon":20.0}]);
        assert!(map_json_to_entities(&data, &mapping(), "plugin1", None).is_empty());
    }

    // Mirrors upstream mapGeoJsonToEntities.test.ts.
    #[test]
    fn geojson_mapping_falls_back_to_index_id_and_empty_properties() {
        let data = json!({"features":[{
            "geometry":{"coordinates":[174.0,-36.0]},"properties":{}
        }]});
        let entities = map_geojson_to_entities(&data, &mapping(), "plugin1");
        assert_eq!(entities.len(), 1);
        assert_eq!(entities[0].id, "plugin1-0");
        assert!(entities[0].properties.is_empty());
    }

    #[test]
    fn geojson_mapping_drops_non_finite_field_values() {
        let mut edge = mapping();
        edge.speed = Some("properties.speed".into());
        edge.heading = Some("properties.heading".into());
        edge.altitude = Some("properties.alt".into());
        let data = json!({"features":[{
            "id":"feat-2","geometry":{"coordinates":[174.0,-36.0]},
            "properties":{"speed":null,"heading":"NaN","alt":"Infinity"}
        }]});
        let entities = map_geojson_to_entities(&data, &edge, "plugin1");
        assert_eq!(entities.len(), 1);
        assert_eq!(entities[0].speed, None);
        assert_eq!(entities[0].heading, None);
        // geometry coordinates[2] absent -> None, matching upstream `?? undefined`
        assert_eq!(entities[0].altitude, None);
    }

    #[test]
    fn geojson_mapping_falls_back_to_now_on_invalid_timestamp() {
        let mut edge = mapping();
        edge.timestamp = Some("properties.time1".into());
        let data = json!({"features":[{
            "geometry":{"coordinates":[174.0,-36.0]},
            "properties":{"time1":"invalid-date","time2":null}
        }]});
        let entities = map_geojson_to_entities(&data, &edge, "plugin1");
        assert_eq!(entities.len(), 1);
        assert!(entities[0].timestamp.timestamp_millis() > 0);
    }

    #[test]
    fn geojson_mapping_resolves_full_field_mapping() {
        // Mirrors upstream's full-mapping case incl. custom properties.
        let mut full = mapping();
        full.speed = Some("properties.speed".into());
        full.heading = Some("properties.heading".into());
        full.timestamp = Some("properties.time".into());
        full.label = Some("properties.label".into());
        full.properties
            .insert("custom".into(), "properties.speed".into());
        let data = json!({"features":[{
            "id":"feat-1","geometry":{"coordinates":[174.0,-36.0,10.0]},
            "properties":{"speed":100,"heading":90,"time":"2026-05-14T00:00:00Z","label":"Test"}
        }]});
        let entities = map_geojson_to_entities(&data, &full, "plugin1");
        assert_eq!(entities.len(), 1);
        assert_eq!(entities[0].altitude, Some(10.0));
        assert_eq!(entities[0].speed, Some(100.0));
        assert_eq!(entities[0].heading, Some(90.0));
        assert_eq!(entities[0].label.as_deref(), Some("Test"));
        assert_eq!(entities[0].properties.get("custom"), Some(&json!(100)));
    }
}
