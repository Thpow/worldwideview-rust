//! Rust translation of upstream `packages/wwv-ci-probe/src/payloadShape.ts`.
//! Shared payload-shape validator for the WWV data contract
//! (docs/upstream/data-engine-architecture.md §7). A valid live payload is one of three
//! non-empty shapes:
//!  - geo-entity-array: a top-level non-empty array
//!  - items-object: an object with a non-empty `items` array
//!  - named-collection: an object whose single array-valued key is non-empty

use serde_json::Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PayloadShape {
    GeoEntityArray,
    ItemsObject,
    NamedCollection,
}

impl PayloadShape {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::GeoEntityArray => "geo-entity-array",
            Self::ItemsObject => "items-object",
            Self::NamedCollection => "named-collection",
        }
    }
}

/// Upstream `{ ok: true, shape }` / `{ ok: false, reason }` union.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PayloadValidation {
    Ok(PayloadShape),
    Err(String),
}

impl PayloadValidation {
    pub fn is_ok(&self) -> bool {
        matches!(self, Self::Ok(_))
    }
}

/// JavaScript `typeof` for the values that reach the reject branch.
fn js_typeof(value: &Value) -> &'static str {
    match value {
        Value::Null => "object",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        _ => "object",
    }
}

/// Validate an already-parsed payload value.
pub fn validate_payload_value(value: &Value) -> PayloadValidation {
    match value {
        Value::Array(items) => {
            if items.is_empty() {
                PayloadValidation::Err("GeoEntity[] is empty".into())
            } else {
                PayloadValidation::Ok(PayloadShape::GeoEntityArray)
            }
        }
        Value::Object(obj) => {
            if let Some(Value::Array(items)) = obj.get("items") {
                return if items.is_empty() {
                    PayloadValidation::Err("items[] is empty".into())
                } else {
                    PayloadValidation::Ok(PayloadShape::ItemsObject)
                };
            }
            let array_keys: Vec<&String> = obj.keys().filter(|key| obj[*key].is_array()).collect();
            if array_keys.len() == 1 {
                let key = array_keys[0];
                return if obj[key].as_array().is_some_and(|arr| arr.is_empty()) {
                    PayloadValidation::Err(format!("{key}[] is empty"))
                } else {
                    PayloadValidation::Ok(PayloadShape::NamedCollection)
                };
            }
            PayloadValidation::Err(format!(
                "payload object has no recognizable array field (keys: {})",
                obj.keys()
                    .map(String::as_str)
                    .collect::<Vec<_>>()
                    .join(", ")
            ))
        }
        other => PayloadValidation::Err(format!(
            "payload is neither array nor object (typeof={})",
            js_typeof(other)
        )),
    }
}

/// Parse a raw JSON string, then validate the resulting value's shape.
pub fn validate_payload_string(raw: &str) -> PayloadValidation {
    match serde_json::from_str::<Value>(raw) {
        Ok(parsed) => validate_payload_value(&parsed),
        Err(err) => PayloadValidation::Err(format!("not valid JSON ({err})")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn accepts_non_empty_geo_entity_array() {
        assert_eq!(
            validate_payload_value(&json!([{"id":"a"}])),
            PayloadValidation::Ok(PayloadShape::GeoEntityArray)
        );
    }

    #[test]
    fn rejects_empty_array() {
        assert_eq!(
            validate_payload_value(&json!([])),
            PayloadValidation::Err("GeoEntity[] is empty".into())
        );
    }

    #[test]
    fn accepts_non_empty_items_object() {
        assert_eq!(
            validate_payload_value(&json!({"items":[1]})),
            PayloadValidation::Ok(PayloadShape::ItemsObject)
        );
    }

    #[test]
    fn rejects_empty_items_array() {
        assert_eq!(
            validate_payload_value(&json!({"items":[]})),
            PayloadValidation::Err("items[] is empty".into())
        );
    }

    #[test]
    fn accepts_single_named_collection() {
        assert_eq!(
            validate_payload_value(&json!({"quakes":[1,2]})),
            PayloadValidation::Ok(PayloadShape::NamedCollection)
        );
    }

    #[test]
    fn rejects_object_with_no_array_field() {
        assert!(!validate_payload_value(&json!({"a":1,"b":2})).is_ok());
    }

    #[test]
    fn rejects_non_object_non_array_value() {
        assert!(!validate_payload_value(&json!(42)).is_ok());
    }

    #[test]
    fn string_parses_then_validates() {
        assert_eq!(
            validate_payload_string("[{\"id\":\"x\"}]"),
            PayloadValidation::Ok(PayloadShape::GeoEntityArray)
        );
    }

    #[test]
    fn string_rejects_invalid_json() {
        assert!(!validate_payload_string("{not json").is_ok());
    }
}
