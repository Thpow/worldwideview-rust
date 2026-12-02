use crate::state::AppState;
use chrono::{Datelike, Timelike};
use serde_json::Value;
use wwv_persistence::{create_alert_event, list_enabled_alert_rules, recent_alert_event_exists};

const DEFAULT_EVAL_SECONDS: u64 = 30;
const DEDUPE_WINDOW_SECS: i64 = 1800;
const MAX_EVENTS_PER_CYCLE: usize = 50;

fn as_f64(value: &Value) -> Option<f64> {
    value
        .as_f64()
        .or_else(|| value.as_str().and_then(|s| s.parse::<f64>().ok()))
}

fn compare_op(op: &str, actual: &Value, expected: &Value) -> bool {
    match op {
        "gt" | "lt" | "gte" | "lte" => {
            let (Some(a), Some(e)) = (as_f64(actual), as_f64(expected)) else {
                return false;
            };
            match op {
                "gt" => a > e,
                "lt" => a < e,
                "gte" => a >= e,
                _ => a <= e,
            }
        }
        "eq" => actual == expected || actual.as_str() == expected.as_str(),
        "neq" => !(actual == expected || actual.as_str() == expected.as_str()),
        "contains" => match (actual.as_str(), expected.as_str()) {
            (Some(a), Some(e)) => a.contains(e),
            _ => false,
        },
        "exists" => !actual.is_null(),
        _ => false,
    }
}

fn lookup_field<'a>(
    properties: &'a serde_json::Map<String, Value>,
    field: &str,
) -> Option<&'a Value> {
    if let Some(value) = properties.get(field) {
        return Some(value);
    }
    // tolerate dotted paths one level deep for nested objects
    let mut parts = field.split('.');
    let first = parts.next()?;
    let mut current = properties.get(first)?;
    for part in parts {
        current = current.get(part)?;
    }
    Some(current)
}

fn within_active_window(condition: &Value) -> bool {
    let Some(window) = condition.get("activeWindowEt") else {
        return true;
    };
    let (Some(start), Some(end)) = (
        window.get("startMin").and_then(Value::as_i64),
        window.get("endMin").and_then(Value::as_i64),
    ) else {
        return true;
    };
    let now_et = chrono::Utc::now().with_timezone(&chrono_tz::America::New_York);
    let mins = i64::from(now_et.hour() * 60 + now_et.minute());
    let weekday = now_et.weekday().num_days_from_monday() as i64;
    if weekday > 4 {
        return false;
    }
    mins >= start && mins < end
}

pub async fn evaluate_alert_rules(state: &AppState) -> Result<usize, String> {
    let Some(database) = state.database.as_ref() else {
        return Ok(0);
    };
    let pool = database.pool();
    let rules = list_enabled_alert_rules(pool)
        .await
        .map_err(|e| format!("list rules: {e}"))?;
    if rules.is_empty() {
        return Ok(0);
    }
    let mut fired = 0usize;
    for rule in rules {
        if fired >= MAX_EVENTS_PER_CYCLE {
            break;
        }
        let condition = &rule.condition;
        let Some(field) = condition.get("field").and_then(Value::as_str) else {
            continue;
        };
        let Some(op) = condition.get("op").and_then(Value::as_str) else {
            continue;
        };
        if !within_active_window(condition) {
            continue;
        }
        let expected = condition.get("value").cloned().unwrap_or(Value::Null);
        let entities = state.store.layer_entities(&rule.plugin_id);
        for entity in entities {
            if fired >= MAX_EVENTS_PER_CYCLE {
                break;
            }
            let Some(actual) = lookup_field(&entity.properties, field) else {
                continue;
            };
            if !compare_op(op, actual, &expected) {
                continue;
            }
            let entity_id = if entity.id.is_empty() {
                None
            } else {
                Some(entity.id.as_str())
            };
            match recent_alert_event_exists(pool, &rule.id, entity_id, DEDUPE_WINDOW_SECS).await {
                Ok(true) => continue,
                Ok(false) => {}
                Err(e) => {
                    tracing::warn!(rule = %rule.id, error = %e, "alert dedupe check failed");
                    continue;
                }
            }
            let summary = format!(
                "{}: {} {} {} (actual {})",
                rule.name,
                field,
                op,
                if op == "exists" {
                    String::new()
                } else {
                    expected.to_string()
                },
                actual
            );
            match create_alert_event(pool, &rule.id, &rule.plugin_id, entity_id, &summary).await {
                Ok(_) => {
                    fired += 1;
                    tracing::info!(rule = %rule.id, plugin = %rule.plugin_id, "alert event fired");
                }
                Err(e) => tracing::warn!(rule = %rule.id, error = %e, "alert event insert failed"),
            }
        }
    }
    Ok(fired)
}

pub fn spawn_alert_evaluator(state: AppState) {
    tokio::spawn(async move {
        loop {
            if let Err(error) = evaluate_alert_rules(&state).await {
                tracing::warn!(%error, "alert rule evaluation failed");
            }
            let seconds = std::env::var("WWV_ALERT_EVAL_SECONDS")
                .ok()
                .and_then(|value| value.parse::<u64>().ok())
                .unwrap_or(DEFAULT_EVAL_SECONDS)
                .clamp(10, 300);
            tokio::time::sleep(std::time::Duration::from_secs(seconds)).await;
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn numeric_comparisons_coerce_strings() {
        assert!(compare_op("gt", &json!(63.5), &json!(63)));
        assert!(compare_op("gt", &json!("63.5"), &json!(63)));
        assert!(!compare_op("lt", &json!(63.5), &json!(63)));
        assert!(compare_op("lte", &json!(63), &json!(63)));
        assert!(!compare_op("gt", &json!("abc"), &json!(63)));
    }

    #[test]
    fn equality_and_contains() {
        assert!(compare_op("eq", &json!("above"), &json!("above")));
        assert!(compare_op("neq", &json!("above"), &json!("below")));
        assert!(compare_op(
            "contains",
            &json!("rejected at wall"),
            &json!("wall")
        ));
        assert!(!compare_op("contains", &json!(5), &json!("wall")));
        assert!(compare_op("exists", &json!(0), &Value::Null));
        assert!(!compare_op("exists", &Value::Null, &Value::Null));
    }
}
