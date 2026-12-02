use crate::auth_routes::authenticate_session;
use crate::state::AppState;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::Json;
use axum::routing::{get, patch};
use axum::Router;
use serde_json::{json, Value};
use wwv_persistence::{
    alert_rule_exists, create_alert_event, create_alert_rule, delete_alert_rule,
    get_alert_rule_condition, installed_plugin_exists, list_alert_events_for_user,
    list_alert_rules, recent_alert_event_exists, update_alert_rule,
};

fn error(status: StatusCode, code: &str, message: &str) -> (StatusCode, Json<Value>) {
    (status, Json(json!({"error": code, "message": message})))
}

fn plain_error(status: StatusCode, message: &str) -> (StatusCode, Json<Value>) {
    (status, Json(json!({"error": message})))
}

async fn user(state: &AppState, headers: &HeaderMap) -> Result<String, (StatusCode, Json<Value>)> {
    if state.demo_mode {
        return Err(plain_error(
            StatusCode::FORBIDDEN,
            "Not available in demo edition",
        ));
    }
    authenticate_session(state, headers)
        .await
        .ok_or_else(|| plain_error(StatusCode::UNAUTHORIZED, "Unauthorized"))
}

fn db(state: &AppState) -> Result<&wwv_persistence::Database, (StatusCode, Json<Value>)> {
    state
        .database
        .as_ref()
        .ok_or_else(|| plain_error(StatusCode::SERVICE_UNAVAILABLE, "Database unavailable"))
}

fn valid_plugin_id(id: &str) -> bool {
    !id.is_empty()
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-' || b == b'.')
}

fn validate_rule_name(value: &Value) -> Option<String> {
    let Some(name) = value.as_str() else {
        return Some("name must be a non-empty string".into());
    };
    if name.trim().is_empty() {
        return Some("name must be a non-empty string".into());
    }
    if name.len() > 120 {
        return Some("name must be 120 characters or fewer".into());
    }
    None
}

fn validate_condition(value: &Value) -> Option<String> {
    let Some(obj) = value.as_object() else {
        return Some("condition must be an object".into());
    };
    let Some(field) = obj.get("field").and_then(Value::as_str) else {
        return Some("condition.field must be a non-empty string".into());
    };
    if field.trim().is_empty() {
        return Some("condition.field must be a non-empty string".into());
    }
    if field.len() > 100 {
        return Some("condition.field must be 100 characters or fewer".into());
    }
    let Some(op) = obj.get("op").and_then(Value::as_str) else {
        return Some(
            "condition.op must be one of: gt, lt, gte, lte, eq, neq, contains, exists".into(),
        );
    };
    if !["gt", "lt", "gte", "lte", "eq", "neq", "contains", "exists"].contains(&op) {
        return Some(
            "condition.op must be one of: gt, lt, gte, lte, eq, neq, contains, exists".into(),
        );
    }
    let has_value = obj.get("value").is_some_and(|v| !v.is_null());
    if op != "exists" && !has_value {
        return Some(format!("condition.value is required for operator \"{op}\""));
    }
    if op == "exists" && obj.contains_key("value") && !obj["value"].is_null() {
        return Some("condition.value must be omitted for operator \"exists\"".into());
    }
    None
}

async fn is_known_plugin_id(state: &AppState, plugin_id: &str) -> bool {
    if ["earthquakes", "geojson", "iss", "weather"].contains(&plugin_id)
        || state.store.has_layer(plugin_id)
        || state
            .manifests
            .iter()
            .any(|manifest| manifest.id == plugin_id)
    {
        return true;
    }
    let local_plugin = std::path::Path::new("web/plugins-local").join(plugin_id);
    if local_plugin.join("plugin.mjs").exists() || local_plugin.join("manifest.json").exists() {
        return true;
    }
    if let Some(database) = state.database.as_ref() {
        if let Ok(true) = installed_plugin_exists(database.pool(), plugin_id).await {
            return true;
        }
    }
    false
}

async fn list_rules(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let user_id = user(&state, &headers).await?;
    let rules = list_alert_rules(db(&state)?.pool(), &user_id)
        .await
        .map_err(|_| {
            plain_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Failed to fetch alert rules",
            )
        })?;
    Ok(Json(json!({"rules": rules})))
}

async fn create_rule(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Result<(StatusCode, Json<Value>), (StatusCode, Json<Value>)> {
    let user_id = user(&state, &headers).await?;
    let Some(plugin_id) = body
        .get("pluginId")
        .and_then(Value::as_str)
        .filter(|v| valid_plugin_id(v))
    else {
        return Err(error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "invalid_plugin",
            "pluginId must be a valid plugin channel id",
        ));
    };
    if let Some(message) = body
        .get("name")
        .map(validate_rule_name)
        .unwrap_or_else(|| Some("name must be a non-empty string".into()))
    {
        return Err(error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "invalid_name",
            &message,
        ));
    }
    if let Some(message) = body
        .get("condition")
        .map(validate_condition)
        .unwrap_or_else(|| Some("condition must be an object".into()))
    {
        return Err(error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "invalid_condition",
            &message,
        ));
    }
    if !is_known_plugin_id(&state, plugin_id).await {
        return Err(error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "unknown_plugin",
            &format!("No known channel named \"{plugin_id}\""),
        ));
    }
    let name = body["name"].as_str().unwrap().trim();
    let rule = create_alert_rule(
        db(&state)?.pool(),
        &user_id,
        plugin_id,
        name,
        body["condition"].clone(),
    )
    .await
    .map_err(|_| {
        plain_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Failed to create alert rule",
        )
    })?;
    Ok((StatusCode::CREATED, Json(json!({"rule": rule}))))
}

async fn patch_rule(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let user_id = user(&state, &headers).await?;
    let enabled = if let Some(v) = body.get("enabled") {
        Some(v.as_bool().ok_or_else(|| {
            error(
                StatusCode::UNPROCESSABLE_ENTITY,
                "invalid_enabled",
                "enabled must be a boolean",
            )
        })?)
    } else {
        None
    };
    let name = if let Some(v) = body.get("name") {
        if let Some(msg) = validate_rule_name(v) {
            return Err(error(
                StatusCode::UNPROCESSABLE_ENTITY,
                "invalid_name",
                &msg,
            ));
        }
        Some(v.as_str().unwrap().trim().to_owned())
    } else {
        None
    };
    let condition = if let Some(v) = body.get("condition") {
        if let Some(msg) = validate_condition(v) {
            return Err(error(
                StatusCode::UNPROCESSABLE_ENTITY,
                "invalid_condition",
                &msg,
            ));
        }
        Some(v.clone())
    } else {
        None
    };
    if enabled.is_none() && name.is_none() && condition.is_none() {
        return Err(error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "empty_update",
            "Provide at least one of enabled, name, condition",
        ));
    }
    let rule = update_alert_rule(
        db(&state)?.pool(),
        &user_id,
        &id,
        enabled,
        name.as_deref(),
        condition,
    )
    .await
    .map_err(|_| {
        plain_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Failed to update alert rule",
        )
    })?
    .ok_or_else(|| error(StatusCode::NOT_FOUND, "not_found", ""))?;
    Ok(Json(json!({"rule": rule})))
}

async fn remove_rule(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let user_id = user(&state, &headers).await?;
    let rows = delete_alert_rule(db(&state)?.pool(), &user_id, &id)
        .await
        .map_err(|_| {
            plain_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Failed to delete alert rule",
            )
        })?;
    if rows == 0 {
        return Err(error(StatusCode::NOT_FOUND, "not_found", ""));
    }
    Ok(Json(json!({"success": true})))
}

async fn create_event(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Result<(StatusCode, Json<Value>), (StatusCode, Json<Value>)> {
    let user_id = user(&state, &headers).await?;
    let Some(rule_id) = body
        .get("ruleId")
        .and_then(Value::as_str)
        .filter(|v| !v.trim().is_empty())
    else {
        return Err(error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "invalid_rule",
            "ruleId is required",
        ));
    };
    let Some(plugin_id) = body
        .get("pluginId")
        .and_then(Value::as_str)
        .filter(|v| valid_plugin_id(v))
    else {
        return Err(error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "invalid_plugin",
            "pluginId is invalid",
        ));
    };
    let Some(summary) = body
        .get("summary")
        .and_then(Value::as_str)
        .filter(|v| !v.trim().is_empty())
    else {
        return Err(error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "invalid_summary",
            "summary is required",
        ));
    };
    if summary.len() > 500 {
        return Err(error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "invalid_summary",
            "summary must be 500 characters or fewer",
        ));
    }
    let entity_id = body
        .get("entityId")
        .and_then(Value::as_str)
        .filter(|v| !v.is_empty());
    let pool = db(&state)?.pool();
    if !alert_rule_exists(pool, &user_id, rule_id)
        .await
        .map_err(|_| {
            plain_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Failed to persist alert event",
            )
        })?
    {
        return Err(error(StatusCode::NOT_FOUND, "not_found", ""));
    }
    let condition = get_alert_rule_condition(pool, &user_id, rule_id)
        .await
        .map_err(|_| {
            plain_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Failed to persist alert event",
            )
        })?
        .unwrap_or(json!({}));
    if !crate::alert_eval::within_active_window(&condition) {
        return Ok((
            StatusCode::OK,
            Json(json!({"deduped":true,"reason":"outside_active_window"})),
        ));
    }
    if recent_alert_event_exists(
        pool,
        rule_id,
        entity_id,
        crate::alert_eval::DEDUPE_WINDOW_SECS,
    )
    .await
    .map_err(|_| {
        plain_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Failed to persist alert event",
        )
    })? {
        return Ok((StatusCode::OK, Json(json!({"deduped":true}))));
    }
    let event = create_alert_event(pool, rule_id, plugin_id, entity_id, summary)
        .await
        .map_err(|_| {
            plain_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Failed to persist alert event",
            )
        })?;
    Ok((StatusCode::CREATED, Json(json!({"event":event}))))
}

async fn list_events(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let user_id = user(&state, &headers).await?;
    let events = list_alert_events_for_user(db(&state)?.pool(), &user_id, 200)
        .await
        .map_err(|_| {
            plain_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Failed to fetch alert events",
            )
        })?;
    Ok(Json(json!({"events": events})))
}

pub fn alert_router() -> Router<AppState> {
    Router::new()
        .route("/api/alerts", get(list_rules).post(create_rule))
        .route("/api/alerts/{id}", patch(patch_rule).delete(remove_rule))
        .route("/api/alerts/events", get(list_events).post(create_event))
}
