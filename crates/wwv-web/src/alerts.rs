//! Direct translation of the upstream client-side alert condition evaluator.

use serde_json::Value;
use wwv_core::GeoEntity;

fn field(entity: &GeoEntity, name: &str) -> Option<Value> {
    if let Some(value) = entity.properties.get(name) {
        return Some(value.clone());
    }
    match name {
        "id" => Some(Value::String(entity.id.clone())),
        "pluginId" => Some(Value::String(entity.plugin_id.clone())),
        "latitude" => Some(Value::from(entity.latitude)),
        "longitude" => Some(Value::from(entity.longitude)),
        "altitude" => entity.altitude.map(Value::from),
        "heading" => entity.heading.map(Value::from),
        "speed" => entity.speed.map(Value::from),
        "label" => entity.label.clone().map(Value::String),
        _ => None,
    }
}

fn present(value: Option<&Value>) -> bool {
    value.is_some_and(|value| !value.is_null())
}

fn number(value: &Value) -> Option<f64> {
    match value {
        Value::Number(number) => number.as_f64(),
        Value::String(text) => {
            if text.trim().is_empty() {
                None
            } else {
                text.parse::<f64>().ok()
            }
        }
        Value::Bool(flag) => Some(if *flag { 1.0 } else { 0.0 }),
        _ => None,
    }
}

fn loose_equals(left: &Value, right: &Value) -> bool {
    if left == right {
        return true;
    }
    match (left, right) {
        (Value::Number(_), Value::String(text)) | (Value::String(text), Value::Number(_)) => {
            !text.trim().is_empty() && number(left).zip(number(right)).is_some_and(|(a, b)| a == b)
        }
        (Value::Bool(flag), Value::String(text)) | (Value::String(text), Value::Bool(flag)) => {
            match text.trim().to_ascii_lowercase().as_str() {
                "true" => *flag,
                "false" => !*flag,
                _ => false,
            }
        }
        _ => value_string(left) == value_string(right),
    }
}

fn value_string(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        Value::Null => "null".into(),
        other => other.to_string(),
    }
}

pub fn evaluate_condition(condition: &Value, entity: &GeoEntity) -> bool {
    let Some(field_name) = condition.get("field").and_then(Value::as_str) else {
        return false;
    };
    let Some(op) = condition.get("op").and_then(Value::as_str) else {
        return false;
    };
    let actual = field(entity, field_name);
    let is_present = present(actual.as_ref());
    let expected = condition.get("value").unwrap_or(&Value::Null);
    match op {
        "gt" | "lt" | "gte" | "lte" => {
            let Some(actual) = actual.as_ref().and_then(number) else {
                return false;
            };
            let Some(expected) = number(expected) else {
                return false;
            };
            match op {
                "gt" => actual > expected,
                "lt" => actual < expected,
                "gte" => actual >= expected,
                _ => actual <= expected,
            }
        }
        "eq" => is_present && loose_equals(actual.as_ref().unwrap(), expected),
        "neq" => is_present && !loose_equals(actual.as_ref().unwrap(), expected),
        "contains" => {
            is_present
                && present(Some(expected))
                && value_string(actual.as_ref().unwrap())
                    .to_ascii_lowercase()
                    .contains(&value_string(expected).to_ascii_lowercase())
        }
        "exists" => is_present,
        _ => false,
    }
}

pub fn evaluate_rule(rule: &Value, entity: &GeoEntity) -> bool {
    rule.get("condition")
        .is_some_and(|condition| evaluate_condition(condition, entity))
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;
    use serde_json::json;

    fn entity() -> GeoEntity {
        let mut entity = GeoEntity::new("e1", "test", 1.0, 2.0, Utc::now());
        entity.speed = Some(7.5);
        entity.properties.insert("magnitude".into(), json!("5.5"));
        entity
            .properties
            .insert("place".into(), json!("North Atlantic"));
        entity
    }

    #[test]
    fn numeric_and_text_conditions_match_upstream_coercion() {
        let entity = entity();
        assert!(evaluate_rule(
            &json!({"condition":{"field":"magnitude","op":"gt","value":5}}),
            &entity
        ));
        assert!(evaluate_rule(
            &json!({"condition":{"field":"speed","op":"eq","value":"7.5"}}),
            &entity
        ));
        assert!(evaluate_rule(
            &json!({"condition":{"field":"place","op":"contains","value":"atlantic"}}),
            &entity
        ));
        assert!(evaluate_rule(
            &json!({"condition":{"field":"place","op":"exists"}}),
            &entity
        ));
        assert!(!evaluate_rule(
            &json!({"condition":{"field":"missing","op":"exists"}}),
            &entity
        ));
        assert!(!evaluate_rule(
            &json!({"condition":{"field":"place","op":"gt","value":1}}),
            &entity
        ));
    }
}
