//! Direct Rust translation of the upstream client filter engine.

use crate::GeoEntity;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FilterSelectOption {
    pub value: String,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FilterRangeConfig {
    pub min: f64,
    pub max: f64,
    pub step: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FilterDefinitionType {
    Text,
    Select,
    Range,
    Boolean,
    #[serde(other)]
    #[serde(skip)]
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FilterDefinition {
    pub id: String,
    pub label: String,
    #[serde(rename = "type")]
    pub filter_type: FilterDefinitionType,
    pub property_key: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub options: Option<Vec<FilterSelectOption>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub range: Option<FilterRangeConfig>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum FilterValue {
    Text { value: String },
    Select { values: Vec<String> },
    Range { min: f64, max: f64 },
    Boolean { value: bool },
    Unknown,
}

fn js_string(value: Option<&Value>) -> String {
    match value {
        None | Some(Value::Null) => String::new(),
        Some(Value::String(value)) => value.clone(),
        Some(Value::Bool(value)) => value.to_string(),
        Some(Value::Number(value)) => value.to_string(),
        Some(Value::Array(values)) => values
            .iter()
            .map(|value| js_string(Some(value)))
            .collect::<Vec<_>>()
            .join(","),
        Some(Value::Object(_)) => "[object Object]".into(),
    }
}

fn js_number(value: Option<&Value>) -> Option<f64> {
    match value {
        None | Some(Value::Null) => Some(0.0),
        Some(Value::Number(value)) => value.as_f64(),
        Some(Value::Bool(value)) => Some(if *value { 1.0 } else { 0.0 }),
        Some(Value::String(value)) => {
            let trimmed = value.trim();
            if trimmed.is_empty() {
                Some(0.0)
            } else {
                trimmed.parse::<f64>().ok()
            }
        }
        Some(Value::Array(values)) if values.is_empty() => Some(0.0),
        Some(Value::Array(values)) if values.len() == 1 => js_number(values.first()),
        Some(_) => None,
    }
}

fn js_boolean(value: Option<&Value>) -> bool {
    match value {
        None | Some(Value::Null) => false,
        Some(Value::Bool(value)) => *value,
        Some(Value::Number(value)) => value.as_f64().is_some_and(|number| number != 0.0),
        Some(Value::String(value)) => !value.is_empty(),
        Some(Value::Array(_)) | Some(Value::Object(_)) => true,
    }
}

/// Match one property against one active filter using upstream JavaScript
/// coercion semantics.
pub fn match_filter_value(prop_value: Option<&Value>, filter: &FilterValue) -> bool {
    match filter {
        FilterValue::Text { value } => {
            if value.is_empty() {
                return true;
            }
            js_string(prop_value)
                .to_lowercase()
                .contains(&value.to_lowercase())
        }
        FilterValue::Select { values } => {
            if values.is_empty() {
                return true;
            }
            let prop = js_string(prop_value).to_lowercase();
            values.iter().any(|value| value.to_lowercase() == prop)
        }
        FilterValue::Range { min, max } => {
            js_number(prop_value).is_some_and(|number| number >= *min && number <= *max)
        }
        FilterValue::Boolean { value } => js_boolean(prop_value) == *value,
        FilterValue::Unknown => true,
    }
}

/// Apply all active filters with upstream AND logic. Active filters without
/// a matching definition are silently ignored.
pub fn apply_filters(
    entities: &[GeoEntity],
    definitions: &[FilterDefinition],
    active_filters: &BTreeMap<String, FilterValue>,
) -> Vec<GeoEntity> {
    if active_filters.is_empty() {
        return entities.to_vec();
    }
    let definition_map = definitions
        .iter()
        .map(|definition| (definition.id.as_str(), definition))
        .collect::<BTreeMap<_, _>>();
    entities
        .iter()
        .filter(|entity| {
            active_filters.iter().all(|(filter_id, filter)| {
                let Some(definition) = definition_map.get(filter_id.as_str()) else {
                    return true;
                };
                match_filter_value(entity.properties.get(&definition.property_key), filter)
            })
        })
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::DateTime;

    fn entity(id: &str, properties: serde_json::Map<String, Value>) -> GeoEntity {
        let mut entity = GeoEntity::new(
            id,
            "test",
            0.0,
            0.0,
            DateTime::from_timestamp(0, 0).unwrap(),
        );
        entity.properties = properties;
        entity
    }

    #[test]
    fn matches_upstream_filter_semantics() {
        let entities = vec![
            entity(
                "1",
                serde_json::Map::from_iter([
                    ("category".into(), Value::from("A")),
                    ("speed".into(), Value::from(50)),
                    ("active".into(), Value::from(true)),
                    ("invalidNum".into(), Value::from("NaN")),
                ]),
            ),
            entity(
                "2",
                serde_json::Map::from_iter([
                    ("category".into(), Value::from("B")),
                    ("speed".into(), Value::from(100)),
                    ("active".into(), Value::from(false)),
                ]),
            ),
        ];
        assert_eq!(apply_filters(&entities, &[], &BTreeMap::new()), entities);
        let missing = BTreeMap::from([("missing".into(), FilterValue::Boolean { value: true })]);
        assert_eq!(apply_filters(&entities, &[], &missing), entities);

        let select = FilterDefinition {
            id: "cat".into(),
            label: "Category".into(),
            filter_type: FilterDefinitionType::Select,
            property_key: "category".into(),
            options: None,
            range: None,
        };
        let active = BTreeMap::from([(
            "cat".into(),
            FilterValue::Select {
                values: vec!["A".into()],
            },
        )]);
        assert_eq!(
            apply_filters(&entities, &[select.clone()], &active),
            vec![entities[0].clone()]
        );
        let none = BTreeMap::from([("cat".into(), FilterValue::Select { values: vec![] })]);
        assert_eq!(apply_filters(&entities, &[select], &none), entities);

        let range = FilterDefinition {
            id: "spd".into(),
            label: "Speed".into(),
            filter_type: FilterDefinitionType::Range,
            property_key: "speed".into(),
            options: None,
            range: Some(FilterRangeConfig {
                min: 0.0,
                max: 200.0,
                step: 1.0,
            }),
        };
        let active = BTreeMap::from([(
            "spd".into(),
            FilterValue::Range {
                min: 60.0,
                max: 150.0,
            },
        )]);
        assert_eq!(
            apply_filters(&entities, &[range], &active),
            vec![entities[1].clone()]
        );

        let boolean = FilterDefinition {
            id: "act".into(),
            label: "Active".into(),
            filter_type: FilterDefinitionType::Boolean,
            property_key: "active".into(),
            options: None,
            range: None,
        };
        let active = BTreeMap::from([("act".into(), FilterValue::Boolean { value: false })]);
        assert_eq!(
            apply_filters(&entities, &[boolean], &active),
            vec![entities[1].clone()]
        );
    }
}
