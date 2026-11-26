//! Direct Rust translation of upstream globe-command input validation (SEC-04).

use chrono::DateTime;
use serde_json::Value;

pub const PLUGIN_ID_MAX: usize = 64;
pub const ENTITY_ID_MAX: usize = 256;
pub const TIME_WINDOW_VALUES: [&str; 5] = ["1h", "6h", "24h", "48h", "7d"];

fn number(value: Option<&Value>) -> bool {
    value.and_then(Value::as_f64).is_some_and(f64::is_finite)
}
fn optional_number(value: Option<&Value>) -> bool {
    value.is_none() || number(value)
}
fn lat(value: Option<&Value>) -> bool {
    value
        .and_then(Value::as_f64)
        .is_some_and(|value| value.is_finite() && (-90.0..=90.0).contains(&value))
}
fn lon(value: Option<&Value>) -> bool {
    value
        .and_then(Value::as_f64)
        .is_some_and(|value| value.is_finite() && (-180.0..=180.0).contains(&value))
}
fn alt(value: Option<&Value>) -> bool {
    value
        .and_then(Value::as_f64)
        .is_some_and(|value| value.is_finite() && value > 0.0)
}
fn plugin_id(value: Option<&Value>) -> bool {
    value.and_then(Value::as_str).is_some_and(|value| {
        !value.is_empty()
            && value.len() <= PLUGIN_ID_MAX
            && value
                .chars()
                .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '_' | '.' | '-'))
    })
}
fn optional_plugin_id(value: Option<&Value>) -> bool {
    value.is_none() || plugin_id(value)
}
fn entity_id(value: Option<&Value>) -> bool {
    value.and_then(Value::as_str).is_some_and(|value| {
        !value.is_empty()
            && value.len() <= ENTITY_ID_MAX
            && value.chars().all(|ch| !ch.is_control() && ch != '\u{7f}')
    })
}
fn optional_entity_id(value: Option<&Value>) -> bool {
    value.is_none() || entity_id(value)
}
fn optional_bool(value: Option<&Value>) -> bool {
    value.is_none() || value.is_some_and(Value::is_boolean)
}
fn optional_time_window(value: Option<&Value>) -> bool {
    value.is_none()
        || value
            .and_then(Value::as_str)
            .is_some_and(|value| TIME_WINDOW_VALUES.contains(&value))
}
fn optional_date_string(value: Option<&Value>) -> bool {
    value.is_none()
        || value
            .and_then(Value::as_str)
            .is_some_and(|value| DateTime::parse_from_rfc3339(value).is_ok())
}
fn filter_value(value: &Value) -> bool {
    let Some(object) = value.as_object() else {
        return false;
    };
    match object.get("type").and_then(Value::as_str) {
        Some("text") => object.get("value").is_some_and(Value::is_string),
        Some("select") => object
            .get("values")
            .and_then(Value::as_array)
            .is_some_and(|values| values.iter().all(Value::is_string)),
        Some("range") => number(object.get("min")) && number(object.get("max")),
        Some("boolean") => object.get("value").is_some_and(Value::is_boolean),
        _ => false,
    }
}

/// Validate the exact upstream command union. Unknown command types and malformed
/// optional fields are rejected rather than partially accepted.
pub fn is_valid_globe_command(value: &Value) -> bool {
    let Some(command) = value.as_object() else {
        return false;
    };
    let get = |key: &str| command.get(key);
    match command.get("type").and_then(Value::as_str) {
        Some("pan") => {
            lat(get("lat"))
                && lon(get("lon"))
                && alt(get("alt"))
                && optional_number(get("duration"))
                && optional_number(get("heading"))
                && optional_number(get("pitch"))
        }
        Some("focusEntity") => {
            optional_entity_id(get("entityId"))
                && (get("lat").is_none() || lat(get("lat")))
                && (get("lon").is_none() || lon(get("lon")))
        }
        Some("toggleLayer") => plugin_id(get("layerId")) && optional_bool(get("enabled")),
        Some("setTimeline") => {
            optional_date_string(get("currentTime"))
                && optional_time_window(get("timeWindow"))
                && optional_bool(get("isPlaybackMode"))
        }
        Some("flyTo") => {
            if !lat(get("lat")) || !lon(get("lng")) {
                return false;
            }
            if !(optional_number(get("alt")) && (get("alt").is_none() || alt(get("alt")))) {
                return false;
            }
            if let Some(bbox) = get("bbox") {
                let Some(values) = bbox.as_array() else {
                    return false;
                };
                if values.len() != 4 || !values.iter().all(|value| number(Some(value))) {
                    return false;
                }
                let west = values[0].as_f64().unwrap();
                let south = values[1].as_f64().unwrap();
                let east = values[2].as_f64().unwrap();
                let north = values[3].as_f64().unwrap();
                if !(-180.0..=180.0).contains(&west)
                    || !(-90.0..=90.0).contains(&south)
                    || !(-180.0..=180.0).contains(&east)
                    || !(-90.0..=90.0).contains(&north)
                {
                    return false;
                }
            }
            true
        }
        Some("setFilter") => {
            plugin_id(get("pluginId"))
                && get("filters")
                    .and_then(Value::as_object)
                    .is_some_and(|filters| filters.values().all(filter_value))
        }
        Some("clearFilter") => optional_plugin_id(get("pluginId")),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn validates_command_shapes_and_ranges() {
        assert!(is_valid_globe_command(
            &json!({"type":"pan","lat":10,"lon":20,"alt":1000})
        ));
        assert!(!is_valid_globe_command(
            &json!({"type":"pan","lat":91,"lon":20,"alt":1000})
        ));
        assert!(is_valid_globe_command(
            &json!({"type":"toggleLayer","layerId":"wwv-flights-2","enabled":false})
        ));
        assert!(!is_valid_globe_command(
            &json!({"type":"toggleLayer","layerId":"bad id"})
        ));
        assert!(is_valid_globe_command(
            &json!({"type":"setTimeline","timeWindow":"24h","currentTime":"2026-01-01T00:00:00Z"})
        ));
        assert!(!is_valid_globe_command(
            &json!({"type":"setTimeline","timeWindow":"2h"})
        ));
    }

    #[test]
    fn validates_filters_and_identifiers() {
        assert!(is_valid_globe_command(
            &json!({"type":"setFilter","pluginId":"p","filters":{"a":{"type":"boolean","value":true}}})
        ));
        assert!(!is_valid_globe_command(
            &json!({"type":"setFilter","pluginId":"p","filters":{"a":{"type":"boolean","value":"true"}}})
        ));
        assert!(is_valid_globe_command(
            &json!({"type":"focusEntity","entityId":"ship:123"})
        ));
        assert!(!is_valid_globe_command(
            &json!({"type":"focusEntity","entityId":"bad\u{7f}"})
        ));
    }
}
