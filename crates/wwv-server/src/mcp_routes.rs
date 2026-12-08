use crate::rate_limit::{enforce_rate_limit, mcp_limiter};
use crate::state::AppState;
use axum::extract::State;
use axum::http::{header, HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Json, Response};
use axum::routing::get;
use axum::Router;
use serde_json::{json, Value};
use std::sync::atomic::Ordering;
use tower_http::set_header::SetResponseHeaderLayer;
use wwv_core::filters::{match_filter_value, FilterValue};
use wwv_core::BoundingBox;

fn rpc_error(id: Value, code: i64, message: &str) -> Json<Value> {
    Json(json!({"jsonrpc":"2.0","error":{"code":code,"message":message},"id":id}))
}
struct McpError {
    status: StatusCode,
    body: Json<Value>,
    retry_after_seconds: Option<u64>,
}

impl IntoResponse for McpError {
    fn into_response(self) -> Response {
        let mut response = (self.status, self.body).into_response();
        if let Some(retry_after) = self.retry_after_seconds {
            response.headers_mut().insert(
                header::RETRY_AFTER,
                HeaderValue::from_str(&retry_after.to_string())
                    .unwrap_or_else(|_| HeaderValue::from_static("1")),
            );
        }
        response
    }
}

fn gate_error(status: StatusCode, message: &str) -> McpError {
    McpError {
        status,
        body: Json(json!({"jsonrpc":"2.0","error":{"code":-32600,"message":message},"id":null})),
        retry_after_seconds: None,
    }
}

fn rate_limited_gate(retry_after_ms: i64) -> McpError {
    McpError {
        status: StatusCode::TOO_MANY_REQUESTS,
        body: Json(
            json!({"jsonrpc":"2.0","error":{"code":-32000,"message":"rate limit exceeded"},"id":null}),
        ),
        retry_after_seconds: Some((retry_after_ms.max(1) as u64).div_ceil(1000)),
    }
}
fn text_result(id: Value, value: Value) -> Json<Value> {
    let text = match &value {
        Value::String(text) => text.clone(),
        other => other.to_string(),
    };
    Json(json!({"jsonrpc":"2.0","id":id,"result":{"content":[{"type":"text","text":text}]}}))
}

fn text_result_str(id: Value, text: &str) -> Json<Value> {
    Json(json!({"jsonrpc":"2.0","id":id,"result":{"content":[{"type":"text","text":text}]}}))
}

fn text_result_error(id: Value, value: Value) -> Json<Value> {
    let text = match &value {
        Value::String(text) => text.clone(),
        other => other.to_string(),
    };
    Json(
        json!({"jsonrpc":"2.0","id":id,"result":{"content":[{"type":"text","text":text}],"isError":true}}),
    )
}
const MCP_SERVER_INSTRUCTIONS: &str = "You are a geospatial intelligence assistant connected to WorldWideView, a live 3D globe that streams real-world data in real time. You control the globe and query its data on behalf of the authenticated user. All state is scoped to your API key: you only ever see and control your own sessions and data.\n\nMENTAL MODEL\n- Globe: a 3D interactive viewer running in the user's browser. Think of it as a live map you can steer.\n- Plugins: data layers loaded onto the globe (e.g. flights, earthquakes, shipping). Each plugin streams its own live data.\n- Sessions: open browser tabs showing the globe. Each tab is an independent session identified by a UUID.\n\nCAPABILITIES\n- Globe command tools (require a live browser session): pan_globe, focus_entity, toggle_layer, set_timeline.\n- Data query tools (server-side, NO session required): search_entities, get_entities_in_region, get_entity_details, get_plugin_data, find_nearby_entities.\n- Discovery tools: list_available_plugins, get_globe_context, investigate_area.\n- Filter tools: set_filter, clear_filter, get_plugin_filters.\n- Resources (read): globe://sessions, globe://state/{sessionId}, globe://layers.\n- Plugin tools (dynamic): extra tools named \"<pluginId>__<toolName>\" appear after a browser tab loads that plugin. This server is stateless; re-call tools/list to discover them after enabling a plugin.\n\nTWO TOOL CATEGORIES\n1. Data query tools (search_entities, get_entities_in_region, get_entity_details, get_plugin_data, find_nearby_entities) run on the server and return real data WITHOUT a browser session. emptyReason values: \"plugin_not_streaming\" (plugin not active), \"no_data_matches\" (query ran, nothing matched).\n2. Command tools (pan_globe, focus_entity, toggle_layer, set_timeline, set_filter, clear_filter) enqueue browser commands. They require an active globe session and return \"no active globe session to control\" when none exists.\n\nDATA AVAILABILITY\n- list_available_plugins returns { \"plugins\": [] } with reason \"engine_unreachable\" when the data engine is down, or reason \"no_active_plugins\" when the engine is up but no plugins are streaming.\n- Data query tools return emptyReason \"plugin_not_streaming\" when the plugin is not loaded, and \"no_data_matches\" when the plugin is streaming but no entities matched.\n- Large result sets from get_entities_in_region or get_plugin_data are capped and return \"truncated\": true plus \"totalMatched\" for the full count.\n- investigate_area uses \"cappedTotal\" instead of \"totalMatched\" because each matched plugin is itself capped at 100 entities, so the summed value is not the true global total.\n\nRESPONSE SHAPES\n- Data tool success: { \"success\": true, \"entities\": [...], \"count\": N }\n- Data tool empty: { \"success\": true, \"entities\": [], \"count\": 0, \"emptyReason\": \"...\" }\n- Truncated result (region/snapshot capped): adds \"truncated\": true, \"totalMatched\": N\n- investigate_area truncated: adds \"truncated\": true, \"cappedTotal\": N (sum of per-plugin capped results)\n- Discovery (list_available_plugins): { \"plugins\": [...] } or { \"plugins\": [], \"reason\": \"engine_unreachable\" | \"no_active_plugins\" }\n- Command success: plain text confirmation\n- Command no-session: plain text \"no active globe session to control\"\n- Command unknown id: plain text warning including \"is not a recognized plugin\"\n\nWORKFLOWS (follow these sequences, order matters)\nRule 1: Before any command tool, READ globe://sessions to discover active sessions. Calling a command without knowing the active session may target the wrong tab.\nRule 2: Before calling get_plugin_data or get_entities_in_region, call list_available_plugins to confirm the plugin is active.\nRule 3: Before focus_entity or pan_globe for a named place, geocode the place name first.\n\nSESSIONS\n- To discover sessions, READ globe://sessions. It returns tabs active in the last ~45 seconds.\n- Every command tool takes an optional sessionId. Omit to target the most-recently-active tab.\n- To see what a tab currently shows, read globe://state/{sessionId}.\n\nCOORDINATES\n- latitude in [-90, 90], longitude in [-180, 180], altitude greater than 0 metres.";

fn tool(name: &str, description: &str, schema: Value) -> Value {
    json!({"name":name,"description":description,"inputSchema":schema})
}

async fn authenticate(state: &AppState, headers: &HeaderMap) -> Option<(String, String)> {
    let (Some(db), Some(signer)) = (state.database.as_ref(), state.api_key_signer.as_ref()) else {
        return None;
    };
    let authorization = headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok());
    wwv_persistence::ApiKeySigner::authenticate_api_key(signer, db.pool(), authorization)
        .await
        .map(|auth| (auth.user_id, auth.key_id))
}

async fn authenticated_user_id(state: &AppState, headers: &HeaderMap) -> Result<String, McpError> {
    let Some((user_id, key_id)) = authenticate(state, headers).await else {
        return Err(gate_error(StatusCode::UNAUTHORIZED, "Unauthorized"));
    };
    if let Some((false, retry_after_ms)) = state
        .redis_sliding_window(&format!("mcp:ratelimit:key:{key_id}"), 120, 60_000)
        .await
    {
        return Err(rate_limited_gate(retry_after_ms));
    }
    Ok(user_id)
}

async fn command_session(state: &AppState, user_id: &str, args: &Value) -> Option<String> {
    if let Some(session_id) = args
        .get("sessionId")
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
    {
        return Some(session_id.to_owned());
    }
    state.resolve_active_session_id(user_id).await
}

async fn enqueue_session_command(
    state: &AppState,
    user_id: &str,
    args: &Value,
    command: Value,
) -> Result<String, &'static str> {
    let Some(session_id) = command_session(state, user_id, args).await else {
        return Err("no active globe session to control");
    };
    state
        .enqueue_globe_command(user_id, &session_id, command)
        .await;
    Ok(session_id)
}

async fn in_process_nominatim_gate(state: &AppState) {
    let now = chrono::Utc::now().timestamp_millis();
    let mut gate = state.nominatim_gate.lock().await;
    let elapsed = now - *gate;
    if elapsed < 1_000 {
        tokio::time::sleep(std::time::Duration::from_millis((1_000 - elapsed) as u64)).await;
    }
    *gate = chrono::Utc::now().timestamp_millis();
}

/// Match upstream Nominatim DEPLOY-03 behavior: a Redis-backed global 1 req/s
/// throttle, read-only peek polling, a 1.1s maximum wait, a ten-waiter cap,
/// and an in-process fallback gate when Redis is unavailable.
async fn wait_for_nominatim_slot(state: &AppState) -> bool {
    if state.redis.is_none() {
        in_process_nominatim_gate(state).await;
        return true;
    }
    if state.nominatim_waiters.load(Ordering::Relaxed) >= 10 {
        return false;
    }
    state.nominatim_waiters.fetch_add(1, Ordering::Relaxed);
    let deadline = chrono::Utc::now().timestamp_millis() + 1_100;
    loop {
        let Some((count, retry_after_ms)) = state
            .redis_sliding_window_peek("nominatim:global", 1_000)
            .await
        else {
            in_process_nominatim_gate(state).await;
            state.nominatim_waiters.fetch_sub(1, Ordering::Relaxed);
            return true;
        };
        if count < 1 {
            let _ = state
                .redis_sliding_window("nominatim:global", 1, 1_000)
                .await;
            state.nominatim_waiters.fetch_sub(1, Ordering::Relaxed);
            return true;
        }
        let remaining = deadline - chrono::Utc::now().timestamp_millis();
        if remaining <= 0 {
            state.nominatim_waiters.fetch_sub(1, Ordering::Relaxed);
            return true;
        }
        let wait_ms = retry_after_ms.min(remaining).min(1_000).max(1) as u64;
        tokio::time::sleep(std::time::Duration::from_millis(wait_ms)).await;
    }
}

fn parse_inline_filters(args: &Value) -> Result<Vec<(String, FilterValue)>, String> {
    let Some(filters) = args.get("filters") else {
        return Ok(Vec::new());
    };
    let Some(object) = filters.as_object() else {
        return Err("filters must be an object".into());
    };
    let mut parsed = Vec::new();
    for (key, value) in object {
        let filter_type = value
            .get("type")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let filter =
            match filter_type {
                "text" => value
                    .get("value")
                    .and_then(Value::as_str)
                    .map(|text| FilterValue::Text { value: text.into() }),
                "select" => value.get("values").and_then(Value::as_array).map(|values| {
                    FilterValue::Select {
                        values: values
                            .iter()
                            .filter_map(Value::as_str)
                            .map(str::to_owned)
                            .collect(),
                    }
                }),
                "range" => match (
                    value.get("min").and_then(Value::as_f64),
                    value.get("max").and_then(Value::as_f64),
                ) {
                    (Some(min), Some(max)) => Some(FilterValue::Range { min, max }),
                    _ => None,
                },
                "boolean" => value
                    .get("value")
                    .and_then(Value::as_bool)
                    .map(|boolean| FilterValue::Boolean { value: boolean }),
                _ => None,
            };
        let Some(filter) = filter else {
            return Err(format!("invalid filter value for {key}"));
        };
        parsed.push((key.clone(), filter));
    }
    Ok(parsed)
}

fn entity_matches_inline_filters(
    entity: &wwv_core::GeoEntity,
    filters: &[(String, FilterValue)],
) -> bool {
    filters
        .iter()
        .all(|(key, filter)| match_filter_value(entity.properties.get(key), filter))
}

fn search_result(entity: &wwv_core::GeoEntity) -> Value {
    let mut correlation = serde_json::Map::new();
    for key in [
        "theme",
        "assetClass",
        "newsCategory",
        "correlationKeys",
        "correlationKeywords",
        "relatedLayers",
        "locationCountryCode",
        "locationName",
        "symbol",
        "tradingRelevanceScore",
        "eventRootCode",
        "goldsteinScale",
        "avgTone",
        "keyLevels",
    ] {
        if let Some(value) = entity.properties.get(key) {
            correlation.insert(key.into(), value.clone());
        }
    }
    json!({
        "id": entity.id,
        "pluginId": entity.plugin_id,
        "name": entity.label.clone().unwrap_or_else(|| entity.id.clone()),
        "latitude": entity.latitude,
        "longitude": entity.longitude,
        "timestamp": entity.timestamp,
        "correlation": correlation,
    })
}

fn distance_km(lat_a: f64, lon_a: f64, lat_b: f64, lon_b: f64) -> f64 {
    let dlat = (lat_b - lat_a).to_radians();
    let dlon = (lon_b - lon_a).to_radians();
    let a = (dlat / 2.0).sin().powi(2)
        + lat_a.to_radians().cos() * lat_b.to_radians().cos() * (dlon / 2.0).sin().powi(2);
    6371.0 * 2.0 * a.sqrt().atan2((1.0 - a).sqrt())
}

fn string_list(entity: &wwv_core::GeoEntity, key: &str) -> Vec<String> {
    entity
        .properties
        .get(key)
        .and_then(Value::as_array)
        .map(|values| {
            values
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

fn merge_string_list_property(
    primary: &mut wwv_core::GeoEntity,
    duplicate: &wwv_core::GeoEntity,
    key: &str,
) {
    let mut values = string_list(primary, key);
    for value in string_list(duplicate, key) {
        if !values.contains(&value) {
            values.push(value);
        }
    }
    if !values.is_empty() {
        primary.properties.insert(key.into(), json!(values));
    }
}

fn merge_duplicate_metadata(primary: &mut wwv_core::GeoEntity, duplicate: &wwv_core::GeoEntity) {
    merge_string_list_property(primary, duplicate, "correlationKeys");
    merge_string_list_property(primary, duplicate, "relatedLayers");
    if duplicate.plugin_id != primary.plugin_id {
        let mut plugin_ids = string_list(primary, "duplicatePluginIds");
        if !plugin_ids.contains(&duplicate.plugin_id) {
            plugin_ids.push(duplicate.plugin_id.clone());
        }
        primary
            .properties
            .insert("duplicatePluginIds".into(), json!(plugin_ids));
    }
}

fn dedupe_entities_with_merged_metadata<'a>(
    entities: impl Iterator<Item = &'a wwv_core::GeoEntity>,
    limit: usize,
) -> Vec<wwv_core::GeoEntity> {
    let mut positions = std::collections::HashMap::<String, usize>::new();
    let mut deduped = Vec::<wwv_core::GeoEntity>::new();
    for entity in entities {
        let identity = item_identity(entity);
        if let Some(position) = positions.get(&identity).copied() {
            merge_duplicate_metadata(&mut deduped[position], entity);
        } else if deduped.len() < limit {
            positions.insert(identity, deduped.len());
            deduped.push(entity.clone());
        }
    }
    deduped
}

fn item_identity(entity: &wwv_core::GeoEntity) -> String {
    if let Some(key) = entity.properties.get("newsItemKey").and_then(Value::as_str) {
        return key.to_owned();
    }
    // Kalshi contracts in one series share a series-level link; the market
    // ticker is the distinct contract identity, otherwise every rate
    // threshold collapses into a single deduped entity.
    if let Some(ticker) = entity
        .properties
        .get("marketTicker")
        .and_then(Value::as_str)
    {
        return format!("market:{ticker}");
    }
    entity
        .properties
        .get("link")
        .and_then(Value::as_str)
        .filter(|link| !link.is_empty())
        .map(str::to_owned)
        .unwrap_or_else(|| format!("{}:{}", entity.plugin_id, entity.id))
}

fn same_underlying_item(left: &wwv_core::GeoEntity, right: &wwv_core::GeoEntity) -> bool {
    item_identity(left) == item_identity(right)
}

fn compact_entity(entity: &wwv_core::GeoEntity, distance: Option<f64>) -> Value {
    let mut row = json!({
        "id": entity.id,
        "pluginId": entity.plugin_id,
        "name": entity.label.clone().unwrap_or_else(|| entity.id.clone()),
        "latitude": entity.latitude,
        "longitude": entity.longitude,
        "timestamp": entity.timestamp,
    });
    if let Some(distance) = distance {
        row["distanceKm"] = json!(distance);
    }
    for key in [
        "newsCategory",
        "theme",
        "assetClass",
        "symbol",
        "locationCountryCode",
    ] {
        if let Some(value) = entity.properties.get(key) {
            row[key] = value.clone();
        }
    }
    row
}

fn is_trading_signal(entity: &wwv_core::GeoEntity) -> bool {
    entity.properties.contains_key("newsCategory")
        || entity.properties.contains_key("theme")
        || entity.properties.contains_key("eventRootCode")
        || entity.properties.contains_key("keyLevels")
}

fn js_typeof(value: &Value) -> &'static str {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) | Value::Object(_) => "object",
    }
}

fn js_string(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        other => other.to_string(),
    }
}

fn validate_tool_args(args: &Value, schema: &Value) -> Vec<String> {
    let mut errors = Vec::new();
    let empty = serde_json::Map::new();
    let properties = schema
        .get("properties")
        .and_then(Value::as_object)
        .unwrap_or(&empty);
    if let Some(required) = schema.get("required").and_then(Value::as_array) {
        for key in required.iter().filter_map(Value::as_str) {
            let missing = match args.get(key) {
                None => true,
                Some(Value::Null) => true,
                Some(_) => false,
            };
            if missing {
                errors.push(format!("Missing required argument: \"{key}\""));
            }
        }
    }
    for (key, property) in properties {
        let Some(value) = args.get(key) else {
            continue;
        };
        if let Some(expected) = property.get("type").and_then(Value::as_str) {
            let type_ok = !value.is_null() && js_typeof(value) == expected;
            if !type_ok {
                errors.push(format!(
                    "Argument \"{key}\" must be of type {expected}, got {}",
                    js_typeof(value)
                ));
                continue;
            }
        }
        if let Some(enum_values) = property.get("enum").and_then(Value::as_array) {
            if !enum_values.is_empty() && !enum_values.iter().any(|allowed| allowed == value) {
                let allowed = enum_values
                    .iter()
                    .map(|v| format!("\"{}\"", js_string(v)))
                    .collect::<Vec<_>>()
                    .join(", ");
                errors.push(format!(
                    "Argument \"{key}\" must be one of [{allowed}], got \"{}\"",
                    js_string(value)
                ));
            }
        }
    }
    errors
}

// Zod-boundary replication: upstream validates tool inputs with zod schemas inside
// the MCP SDK before invoking handlers. Failures produce a JSON-RPC -32602 error:
// "Input validation error: Invalid arguments for tool <name>: <issues>" where each
// issue is "<message> at <path>" (path omitted when empty) joined by newlines.

fn enrich_schema_constraints(schema: &mut Value, specs: &[ZodSpec]) {
    let Some(properties) = schema.get_mut("properties").and_then(Value::as_object_mut) else {
        return;
    };
    for spec in specs {
        let Some(property) = properties.get_mut(spec.name) else {
            continue;
        };
        match &spec.field {
            ZodField::Number {
                min,
                max,
                positive,
                int,
            } => {
                if *int {
                    property["type"] = json!("integer");
                }
                if *positive {
                    property["exclusiveMinimum"] = json!(0);
                }
                if let Some((bound, inclusive)) = min {
                    if *inclusive {
                        property["minimum"] = zod_schema_number(*bound);
                    } else {
                        property["exclusiveMinimum"] = zod_schema_number(*bound);
                    }
                }
                if let Some((bound, inclusive)) = max {
                    if *inclusive {
                        property["maximum"] = zod_schema_number(*bound);
                    } else {
                        property["exclusiveMaximum"] = zod_schema_number(*bound);
                    }
                }
            }
            ZodField::Text {
                min_len,
                max_len,
                pattern,
                ..
            } => {
                if *min_len > 0 {
                    property["minLength"] = json!(min_len);
                }
                if let Some(cap) = max_len {
                    property["maxLength"] = json!(cap);
                }
                if let Some(regex) = pattern {
                    property["pattern"] = json!(regex);
                }
            }
            ZodField::Enum(options) => {
                property["enum"] = json!(options);
            }
            _ => {}
        }
    }
}

fn zod_schema_number(number: f64) -> Value {
    if number.fract() == 0.0 && number.abs() < 1e15 {
        json!(number as i64)
    } else {
        json!(number)
    }
}

fn enrich_tool_schema(tool: &mut Value) {
    let Some(name) = tool.get("name").and_then(Value::as_str) else {
        return;
    };
    let Some(specs) = zod_specs(name) else {
        return;
    };
    if let Some(schema) = tool.get_mut("inputSchema") {
        enrich_schema_constraints(schema, &specs);
        if let Some(object) = schema.as_object_mut() {
            object.insert(
                "$schema".into(),
                json!("http://json-schema.org/draft-07/schema#"),
            );
        }
    }
}

fn zod_parsed_type(value: &Value) -> &'static str {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
    }
}

enum ZodField {
    Number {
        min: Option<(f64, bool)>,
        max: Option<(f64, bool)>,
        positive: bool,
        int: bool,
    },
    Text {
        min_len: usize,
        max_len: Option<usize>,
        pattern: Option<&'static str>,
        pattern_display: &'static str,
    },
    Bool,
    Enum(&'static [&'static str]),
    AnyNumber,
    AnyString,
}

struct ZodSpec {
    name: &'static str,
    required: bool,
    field: ZodField,
}

fn zod_validate_field(spec: &ZodSpec, args: &Value, issues: &mut Vec<String>) {
    let value = args.get(spec.name);
    if value.is_none() {
        if spec.required {
            issues.push(format!(
                "Invalid input: expected {}, received undefined at {}",
                zod_expected(&spec.field),
                spec.name
            ));
        }
        return;
    }
    let value = value.unwrap();
    match &spec.field {
        ZodField::Number {
            min,
            max,
            positive,
            int,
        } => {
            if !value.is_number() {
                issues.push(format!(
                    "Invalid input: expected number, received {} at {}",
                    zod_parsed_type(value),
                    spec.name
                ));
                return;
            }
            let number = value.as_f64().unwrap_or(f64::NAN);
            if *int && number.fract() != 0.0 {
                issues.push(format!(
                    "Invalid input: expected int, received number at {}",
                    spec.name
                ));
                return;
            }
            if *positive && number <= 0.0 {
                issues.push(format!(
                    "Too small: expected number to be >0 at {}",
                    spec.name
                ));
            }
            if let Some((bound, inclusive)) = min {
                let ok = if *inclusive {
                    number >= *bound
                } else {
                    number > *bound
                };
                if !ok {
                    let adj = if *inclusive { ">=" } else { ">" };
                    issues.push(format!(
                        "Too small: expected number to be {adj}{} at {}",
                        zod_number_display(*bound),
                        spec.name
                    ));
                }
            }
            if let Some((bound, inclusive)) = max {
                let ok = if *inclusive {
                    number <= *bound
                } else {
                    number < *bound
                };
                if !ok {
                    let adj = if *inclusive { "<=" } else { "<" };
                    issues.push(format!(
                        "Too big: expected number to be {adj}{} at {}",
                        zod_number_display(*bound),
                        spec.name
                    ));
                }
            }
        }
        ZodField::Text {
            min_len,
            max_len,
            pattern,
            pattern_display,
        } => {
            if !value.is_string() {
                issues.push(format!(
                    "Invalid input: expected string, received {} at {}",
                    zod_parsed_type(value),
                    spec.name
                ));
                return;
            }
            let text = value.as_str().unwrap_or_default();
            let len = text.chars().count();
            if len < *min_len {
                issues.push(format!(
                    "Too small: expected string to have >={min_len} characters at {}",
                    spec.name
                ));
            }
            if let Some(cap) = max_len {
                if len > *cap {
                    issues.push(format!(
                        "Too big: expected string to have <={cap} characters at {}",
                        spec.name
                    ));
                }
            }
            if let Some(regex) = pattern {
                let matched = match *regex {
                    "^[a-zA-Z0-9_.-]+$" => {
                        !text.is_empty()
                            && text
                                .chars()
                                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-'))
                    }
                    "^[^\\x00-\\x1F\\x7F]+$" => {
                        !text.is_empty() && text.chars().all(|c| c > '\x1F' && c != '\x7F')
                    }
                    _ => true,
                };
                if !matched {
                    issues.push(format!(
                        "Invalid string: must match pattern {pattern_display} at {}",
                        spec.name
                    ));
                }
            }
        }
        ZodField::Bool => {
            if !value.is_boolean() {
                issues.push(format!(
                    "Invalid input: expected boolean, received {} at {}",
                    zod_parsed_type(value),
                    spec.name
                ));
            }
        }
        ZodField::Enum(options) => {
            if !value.is_string() {
                issues.push(format!(
                    "Invalid input: expected string, received {} at {}",
                    zod_parsed_type(value),
                    spec.name
                ));
                return;
            }
            let text = value.as_str().unwrap_or_default();
            if !options.contains(&text) {
                let joined = options
                    .iter()
                    .map(|option| format!("\"{option}\""))
                    .collect::<Vec<_>>()
                    .join("|");
                issues.push(format!(
                    "Invalid option: expected one of {joined} at {}",
                    spec.name
                ));
            }
        }
        ZodField::AnyNumber => {
            if !value.is_number() {
                issues.push(format!(
                    "Invalid input: expected number, received {} at {}",
                    zod_parsed_type(value),
                    spec.name
                ));
            }
        }
        ZodField::AnyString => {
            if !value.is_string() {
                issues.push(format!(
                    "Invalid input: expected string, received {} at {}",
                    zod_parsed_type(value),
                    spec.name
                ));
            }
        }
    }
}

fn zod_expected(field: &ZodField) -> &'static str {
    match field {
        ZodField::Number { .. } | ZodField::AnyNumber => "number",
        ZodField::Text { .. } | ZodField::Enum(_) | ZodField::AnyString => "string",
        ZodField::Bool => "boolean",
    }
}

fn zod_number_display(number: f64) -> String {
    if number.fract() == 0.0 && number.abs() < 1e15 {
        format!("{}", number as i64)
    } else {
        format!("{number}")
    }
}

fn lat_field(name: &'static str, required: bool) -> ZodSpec {
    ZodSpec {
        name,
        required,
        field: ZodField::Number {
            min: Some((-90.0, true)),
            max: Some((90.0, true)),
            positive: false,
            int: false,
        },
    }
}

fn lon_field(name: &'static str, required: bool) -> ZodSpec {
    ZodSpec {
        name,
        required,
        field: ZodField::Number {
            min: Some((-180.0, true)),
            max: Some((180.0, true)),
            positive: false,
            int: false,
        },
    }
}

fn plugin_id_field(name: &'static str, required: bool) -> ZodSpec {
    ZodSpec {
        name,
        required,
        field: ZodField::Text {
            min_len: 1,
            max_len: Some(64),
            pattern: Some("^[a-zA-Z0-9_.-]+$"),
            pattern_display: "/^[a-zA-Z0-9_.-]+$/",
        },
    }
}

fn entity_id_field(name: &'static str, required: bool) -> ZodSpec {
    ZodSpec {
        name,
        required,
        field: ZodField::Text {
            min_len: 1,
            max_len: Some(256),
            pattern: Some("^[^\\x00-\\x1F\\x7F]+$"),
            pattern_display: "/^[^\\x00-\\x1F\\x7F]+$/",
        },
    }
}

fn string_field(name: &'static str, required: bool, min_len: usize) -> ZodSpec {
    ZodSpec {
        name,
        required,
        field: ZodField::Text {
            min_len,
            max_len: None,
            pattern: None,
            pattern_display: "",
        },
    }
}

fn number_field(name: &'static str, required: bool) -> ZodSpec {
    ZodSpec {
        name,
        required,
        field: ZodField::AnyNumber,
    }
}

fn positive_number_field(name: &'static str, required: bool) -> ZodSpec {
    ZodSpec {
        name,
        required,
        field: ZodField::Number {
            min: None,
            max: None,
            positive: true,
            int: false,
        },
    }
}

fn bool_field(name: &'static str) -> ZodSpec {
    ZodSpec {
        name,
        required: false,
        field: ZodField::Bool,
    }
}

fn session_field() -> ZodSpec {
    string_field("sessionId", false, 0)
}

fn zod_specs(tool: &str) -> Option<Vec<ZodSpec>> {
    let specs = match tool {
        "pan_globe" => vec![
            lat_field("lat", true),
            lon_field("lon", true),
            positive_number_field("alt", true),
            number_field("heading", false),
            number_field("pitch", false),
            number_field("duration", false),
            session_field(),
        ],
        "focus_entity" => vec![
            entity_id_field("entityId", false),
            plugin_id_field("pluginId", false),
            lat_field("lat", false),
            lon_field("lon", false),
            session_field(),
        ],
        "toggle_layer" => vec![
            plugin_id_field("layerId", true),
            bool_field("enabled"),
            session_field(),
        ],
        "set_timeline" => vec![
            string_field("currentTime", false, 0),
            ZodSpec {
                name: "timeWindow",
                required: false,
                field: ZodField::Enum(&["1h", "6h", "24h", "48h", "7d"]),
            },
            bool_field("isPlaybackMode"),
            session_field(),
        ],
        "fly_to" => vec![
            lat_field("lat", true),
            lon_field("lng", true),
            positive_number_field("altitude", false),
            session_field(),
        ],
        "geocode_location" => vec![
            string_field("query", true, 1),
            ZodSpec {
                name: "limit",
                required: false,
                field: ZodField::Number {
                    min: Some((1.0, true)),
                    max: Some((20.0, true)),
                    positive: false,
                    int: true,
                },
            },
        ],
        "investigate_area" => vec![
            string_field("place_name", true, 1),
            string_field("entity_type", true, 1),
            positive_number_field("radius_km", false),
        ],
        "search_entities" => vec![
            string_field("query", true, 0),
            string_field("pluginId", false, 0),
            number_field("limit", false),
        ],
        "get_entities_in_region" => vec![
            lat_field("north", true),
            lat_field("south", true),
            lon_field("east", true),
            lon_field("west", true),
            string_field("pluginId", false, 0),
            number_field("limit", false),
        ],
        "get_entity_details" => vec![
            string_field("pluginId", true, 0),
            string_field("entityId", true, 0),
        ],
        "get_plugin_data" => vec![string_field("pluginId", true, 0)],
        "find_nearby_entities" => vec![
            lat_field("lat", false),
            lon_field("lon", false),
            string_field("originPluginId", false, 0),
            string_field("originEntityId", false, 0),
            number_field("radiusKm", false),
            number_field("limit", false),
        ],
        "save_favorite" => vec![
            entity_id_field("entityId", true),
            plugin_id_field("pluginId", true),
            ZodSpec {
                name: "name",
                required: false,
                field: ZodField::Text {
                    min_len: 1,
                    max_len: Some(120),
                    pattern: None,
                    pattern_display: "",
                },
            },
        ],
        "update_favorite" => vec![
            entity_id_field("favoriteId", true),
            ZodSpec {
                name: "name",
                required: false,
                field: ZodField::Text {
                    min_len: 1,
                    max_len: Some(120),
                    pattern: None,
                    pattern_display: "",
                },
            },
            ZodSpec {
                name: "notes",
                required: false,
                field: ZodField::Text {
                    min_len: 0,
                    max_len: Some(2000),
                    pattern: None,
                    pattern_display: "",
                },
            },
        ],
        "remove_favorite" => vec![entity_id_field("entityId", true)],
        "get_regional_analytics" => vec![
            lat_field("north", true),
            lat_field("south", true),
            lon_field("east", true),
            lon_field("west", true),
            number_field("clusterResolution", false),
            number_field("topN", false),
        ],
        "set_filter" => vec![plugin_id_field("pluginId", true), session_field()],
        "clear_filter" => vec![plugin_id_field("pluginId", false), session_field()],
        "get_plugin_filters" => vec![plugin_id_field("pluginId", true)],
        _ => return None,
    };
    Some(specs)
}

fn zod_boundary_error(tool: &str, args: &Value) -> Option<String> {
    let specs = zod_specs(tool)?;
    let mut issues = Vec::new();
    for spec in &specs {
        zod_validate_field(spec, args, &mut issues);
    }
    if issues.is_empty() {
        return None;
    }
    Some(format!(
        "Input validation error: Invalid arguments for tool {tool}: {}",
        issues.join("\n")
    ))
}

async fn active_catalog(state: &AppState, user_id: &str) -> Option<(String, Value)> {
    let session_id = state.resolve_active_session_id(user_id).await?;
    let catalog = state.read_session_catalog(user_id, &session_id).await?;
    Some((session_id, catalog))
}

fn append_catalog_tools(tools: &mut Vec<Value>, catalog: Option<&Value>) {
    if let Some(entries) = catalog
        .and_then(|catalog| catalog.get("tools"))
        .and_then(Value::as_array)
    {
        tools.extend(entries.iter().filter_map(|entry| {
            let name = entry.get("namespacedName").and_then(Value::as_str)?;
            Some(json!({
                "name": name,
                "description": entry.get("description").and_then(Value::as_str).unwrap_or_default(),
                "inputSchema": entry.get("inputSchema").cloned().unwrap_or_else(|| json!({"type":"object"})),
            }))
        }));
    }
}

async fn static_plugin_tools(state: &AppState) -> Vec<Value> {
    let Some(db) = state.database.as_ref() else {
        return Vec::new();
    };
    let rows: Vec<(String, String)> =
        sqlx::query_as(r#"SELECT "pluginId", config FROM installed_plugins WHERE enabled = TRUE"#)
            .fetch_all(db.pool())
            .await
            .unwrap_or_default();
    let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut tools = Vec::new();
    for (plugin_id, config) in rows {
        let Ok(manifest) = serde_json::from_str::<Value>(&config) else {
            continue;
        };
        let plugin_id = manifest
            .get("id")
            .and_then(Value::as_str)
            .unwrap_or(&plugin_id)
            .to_owned();
        if seen.contains(&plugin_id) {
            continue;
        }
        let Some(decls) = manifest.get("mcpTools").and_then(Value::as_array) else {
            continue;
        };
        if decls.is_empty() {
            continue;
        }
        seen.insert(plugin_id.clone());
        for decl in decls {
            let Some(name) = decl.get("name").and_then(Value::as_str) else {
                continue;
            };
            tools.push(json!({
                "name": format!("{plugin_id}__{name}"),
                "pluginId": plugin_id,
                "description": decl.get("description").and_then(Value::as_str).unwrap_or_default(),
                "inputSchema": decl.get("inputSchema").cloned().unwrap_or_else(|| json!({"type":"object"})),
            }));
        }
    }
    if let Ok(entries) = std::fs::read_dir("public/plugins-local") {
        for entry in entries.flatten() {
            let folder = entry.file_name().to_string_lossy().to_string();
            if seen.contains(&folder) {
                continue;
            }
            let manifest_path = entry.path().join("plugin.json");
            let Ok(content) = std::fs::read_to_string(&manifest_path) else {
                continue;
            };
            let Ok(manifest) = serde_json::from_str::<Value>(&content) else {
                continue;
            };
            let plugin_id = manifest
                .get("id")
                .and_then(Value::as_str)
                .unwrap_or(&folder)
                .to_owned();
            if seen.contains(&plugin_id) {
                continue;
            }
            let Some(decls) = manifest.get("mcpTools").and_then(Value::as_array) else {
                continue;
            };
            if decls.is_empty() {
                continue;
            }
            seen.insert(plugin_id.clone());
            for decl in decls {
                let Some(name) = decl.get("name").and_then(Value::as_str) else {
                    continue;
                };
                tools.push(json!({
                    "name": format!("{plugin_id}__{name}"),
                    "pluginId": plugin_id,
                    "description": decl.get("description").and_then(Value::as_str).unwrap_or_default(),
                    "inputSchema": decl.get("inputSchema").cloned().unwrap_or_else(|| json!({"type":"object"})),
                }));
            }
        }
    }
    tools
}

async fn fetch_nominatim(state: &AppState, query: &str, limit: u64) -> Result<Vec<Value>, ()> {
    let now = chrono::Utc::now().timestamp_millis();
    let mut gate = state.nominatim_gate.lock().await;
    let elapsed = now - *gate;
    if elapsed < 1_000 {
        tokio::time::sleep(std::time::Duration::from_millis((1_000 - elapsed) as u64)).await;
    }
    *gate = chrono::Utc::now().timestamp_millis();
    drop(gate);
    let response = state
        .http_client
        .get("https://nominatim.openstreetmap.org/search")
        .query(&[
            ("q", query),
            ("format", "json"),
            ("limit", &limit.to_string()),
            ("addressdetails", "1"),
            ("namedetails", "1"),
        ])
        .header(
            reqwest::header::USER_AGENT,
            "WorldWideView-MCP/1.3 (contact@worldwideview.app)",
        )
        .timeout(std::time::Duration::from_secs(8))
        .send()
        .await
        .map_err(|_| ())?;
    response.json::<Vec<Value>>().await.map_err(|_| ())
}

fn normalize_nominatim(item: &Value) -> Value {
    let empty = Vec::new();
    let bbox = item
        .get("boundingbox")
        .and_then(Value::as_array)
        .unwrap_or(&empty);
    let num = |value: Option<&Value>| {
        value
            .and_then(Value::as_str)
            .and_then(|v| v.parse::<f64>().ok())
            .unwrap_or(0.0)
    };
    json!({"lat":item.get("lat").and_then(Value::as_str).and_then(|v|v.parse::<f64>().ok()).unwrap_or(0.0),"lng":item.get("lon").and_then(Value::as_str).and_then(|v|v.parse::<f64>().ok()).unwrap_or(0.0),"name":item.get("name").and_then(Value::as_str).unwrap_or_default(),"name_en":item.pointer("/namedetails/name:en").and_then(Value::as_str).or_else(||item.get("name").and_then(Value::as_str)).unwrap_or_default(),"type":item.get("type").and_then(Value::as_str).unwrap_or_default(),"addresstype":item.get("addresstype").and_then(Value::as_str).unwrap_or_default(),"country":item.pointer("/address/country").and_then(Value::as_str).unwrap_or_default(),"display_name":item.get("display_name").and_then(Value::as_str).unwrap_or_default(),"bbox":[num(bbox.get(2)),num(bbox.first()),num(bbox.get(3)),num(bbox.get(1))],"importance":item.get("importance").and_then(Value::as_f64).unwrap_or(0.0)})
}

fn radius_bbox(lat: f64, lon: f64, radius_km: f64) -> BoundingBox {
    let lat_delta = radius_km / 111.0;
    let cos_lat = lat.to_radians().cos().max(0.01);
    let lon_delta = (radius_km / (111.0 * cos_lat)).min(180.0);
    let wrap = |value: f64| (value + 180.0).rem_euclid(360.0) - 180.0;
    BoundingBox {
        min_latitude: (lat - lat_delta).max(-90.0),
        min_longitude: wrap(lon - lon_delta),
        max_latitude: (lat + lat_delta).min(90.0),
        max_longitude: wrap(lon + lon_delta),
    }
}

fn prompt_result(text: String, id: Value) -> Json<Value> {
    Json(
        json!({"jsonrpc":"2.0","id":id,"result":{"messages":[{"role":"user","content":{"type":"text","text":text}}]}}),
    )
}

async fn orientation_prompt(state: &AppState, user_id: &str) -> String {
    let mut sessions = state.active_sessions(user_id).await;
    sessions.sort_by(|a, b| b.1.cmp(&a.1));
    if sessions.is_empty() {
        return "GLOBE ORIENTATION

Active sessions: none

No browser tab is currently showing the globe. Ask the user to open the WorldWideView app in a browser first, then call orient-globe again.

Loaded layers: none
Camera state: none".into();
    }
    let now = chrono::Utc::now().timestamp_millis();
    let session_lines = sessions
        .iter()
        .enumerate()
        .map(|(index, (session, last_seen))| {
            format!(
                "  {}. sessionId={} (last seen {}s ago)",
                index + 1,
                session,
                (now - last_seen) / 1000
            )
        })
        .collect::<Vec<_>>();
    let most_recent = sessions[0].0.clone();
    let snapshot = state.read_globe_state(user_id, &most_recent).await;
    let layers = snapshot
        .as_ref()
        .and_then(|s| s.get("layers"))
        .and_then(Value::as_object);
    let layer_lines = layers
        .map(|layers| {
            if layers.is_empty() {
                vec!["  none".into()]
            } else {
                layers
                    .iter()
                    .map(|(key, value)| {
                        format!(
                            "  - {key}: {}",
                            serde_json::to_string(value).unwrap_or_else(|_| "{}".into())
                        )
                    })
                    .collect()
            }
        })
        .unwrap_or_else(|| vec!["  none".into()]);
    let viewport = snapshot.as_ref().and_then(|s| s.get("viewport"));
    let camera = viewport
        .map(|viewport| {
            vec![
                format!(
                    "  latitude:  {}",
                    viewport
                        .get("lat")
                        .and_then(Value::as_f64)
                        .map(|v| v.to_string())
                        .unwrap_or_else(|| "unknown".into())
                ),
                format!(
                    "  longitude: {}",
                    viewport
                        .get("lon")
                        .and_then(Value::as_f64)
                        .map(|v| v.to_string())
                        .unwrap_or_else(|| "unknown".into())
                ),
                format!(
                    "  altitude:  {} m",
                    viewport
                        .get("altitude")
                        .and_then(Value::as_f64)
                        .map(|v| v.to_string())
                        .unwrap_or_else(|| "unknown".into())
                ),
            ]
        })
        .unwrap_or_else(|| vec!["  unknown (no snapshot available)".into()]);
    [
        "GLOBE ORIENTATION".into(),
        "".into(),
        format!("Active sessions ({}):", sessions.len()),
    ]
    .into_iter()
    .chain(session_lines)
    .chain([
        "".into(),
        format!("Most-recent session: {most_recent}"),
        "".into(),
        "Loaded layers:".into(),
    ])
    .chain(layer_lines)
    .chain(["".into(), "Camera state:".into()])
    .chain(camera)
    .collect::<Vec<_>>()
    .join(
        "
",
    )
}

fn investigation_prompt(place: Option<&str>) -> String {
    let target = place.unwrap_or("the place of interest");
    let suffix = place
        .map(|p| format!(": {}", p.to_uppercase()))
        .unwrap_or_default();
    let template = r#"INVESTIGATION WORKFLOW%SUFFIX%

Step 1 -- Geocode the target
  Call: geocode_location({ query: "%TARGET%" })
  Result: latitude, longitude, display name.
  Stop if no result is returned -- the place name may be misspelled or too ambiguous.

Step 2 -- Check plugin availability
  Call: tools/list
  Look for "<pluginId>__<toolName>" entries relevant to your investigation.
  If the tools you need are absent, ask the user to load the relevant plugin in their browser tab, then re-call tools/list.

Step 3 -- Orient the globe
  Call: orient-globe (this prompt) or READ globe://sessions to find the active sessionId.
  Then call: pan_globe({ lat, lon, alt: 500000 }) to fly to the geocoded coordinates.

Step 4 -- Toggle relevant layers
  Call: toggle_layer({ layerId: "<layerId>", enabled: true }) for each plugin layer relevant to your query.
  Wait a moment for the plugin to stream data before querying.

Step 5 -- Query entities in the region
  Call: get_entities_in_region({ north, south, east, west }) -- a bounding box around the geocoded coordinates -- or the plugin-specific tool if available.
  An empty result means the plugin is not streaming data for this region right now -- that is normal.

Step 6 -- Drill into specific entities
  Call: get_entity_details({ pluginId: "<pluginId>", entityId: "<id>" }) for any entity of interest.
  Call: focus_entity({ entityId: "<id>" }) to centre the camera on it."#;
    template
        .replace("%SUFFIX%", &suffix)
        .replace("%TARGET%", target)
}

async fn mcp_get(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<([(header::HeaderName, &'static str); 1], &'static str), McpError> {
    if state.demo_mode {
        return Err(gate_error(
            StatusCode::FORBIDDEN,
            "MCP is not available in demo mode",
        ));
    }
    if let Err(error) = authenticated_user_id(&state, &headers).await {
        return Err(error);
    }
    Ok((
        [(header::CONTENT_TYPE, "text/event-stream")],
        ": connected\n\n",
    ))
}

async fn mcp_delete(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<StatusCode, McpError> {
    if state.demo_mode {
        return Err(gate_error(
            StatusCode::FORBIDDEN,
            "MCP is not available in demo mode",
        ));
    }
    if let Err(error) = authenticated_user_id(&state, &headers).await {
        return Err(error);
    }
    Ok(StatusCode::OK)
}

async fn mcp_post(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Result<Json<Value>, McpError> {
    if state.demo_mode {
        return Err(gate_error(
            StatusCode::FORBIDDEN,
            "MCP is not available in demo mode",
        ));
    }
    let user_id = authenticated_user_id(&state, &headers).await?;
    let id = body.get("id").cloned().unwrap_or(Value::Null);
    let Some(method) = body.get("method").and_then(Value::as_str) else {
        return Ok(rpc_error(id, -32600, "Invalid Request"));
    };
    match method {
        "initialize" => Ok(Json(json!({"jsonrpc":"2.0","id":id,"result":{
            "protocolVersion":"2025-03-26",
            "capabilities":{"tools":{"listChanged":false},"resources":{},"prompts":{}},
            "serverInfo":{"name":"worldwideview","version":"1.3.0"},
            "instructions":MCP_SERVER_INSTRUCTIONS
        }}))),
        "ping" => Ok(Json(json!({"jsonrpc":"2.0","id":id,"result":{}}))),
        "notifications/initialized" => Ok(Json(json!({"jsonrpc":"2.0","id":id,"result":{}}))),
        "tools/list" => {
            let mut tools = vec![
                tool(
                    "search_entities",
                    "Full-text search for geospatial entities by name across active plugins. This is a READ-ONLY data tool -- it does NOT require an active globe session. Before calling, verify the plugin is active via tools/list. Returns emptyReason on empty results: 'plugin_not_streaming' (plugin not loaded or not streaming), 'no_data_matches' (query ran but nothing matched). Returns up to 20 results (id, name, lat, lon, pluginId). Optional 'filters' apply inline property filters independent of set_filter state. Example: search_entities({ query: 'flight', pluginId: 'flights' })",
                    json!({"type":"object","properties":{"query":{"type":"string","description":"Search query string"},"pluginId":{"type":"string","description":"Restrict search to a specific plugin"},"limit":{"type":"number","description":"Maximum results to return (max 20)"},"filters":{"type":"object","description":"Optional inline filters keyed by entity property key (e.g. { status: { type: 'select', values: ['airborne'] } }). Independent of set_filter state."}},"required":["query"]}),
                ),
                tool(
                    "get_entities_in_region",
                    "Spatial query returning entities within a bounding box (north/south/east/west lat-lon bounds). This is a READ-ONLY data tool -- it does NOT require an active globe session. Before calling, verify the plugin is active via tools/list. Returns emptyReason on empty results: 'plugin_not_streaming' (plugin not loaded or not streaming), 'no_data_matches' (no entities matched the region). Returns up to 100 results per call. IMPORTANT: when 'truncated' is true the returned list is an UNORDERED SAMPLE (not nearest-first). Check 'count' (returned) and 'totalMatched' (total in region, when truncated) to understand coverage. Example: get_entities_in_region({ north: 52, south: 51, east: 0, west: -1, pluginId: 'flights' })",
                    json!({"type":"object","properties":{"north":{"type":"number","minimum":-90,"maximum":90,"description":"Northern latitude bound"},"south":{"type":"number","minimum":-90,"maximum":90,"description":"Southern latitude bound"},"east":{"type":"number","minimum":-180,"maximum":180,"description":"Eastern longitude bound"},"west":{"type":"number","minimum":-180,"maximum":180,"description":"Western longitude bound"},"pluginId":{"type":"string","description":"Restrict to a specific plugin"},"limit":{"type":"number","description":"Maximum results to return (max 100)"}},"required":["north","south","east","west"]}),
                ),
                tool(
                    "get_entity_details",
                    "Single entity lookup returning full detail by pluginId + entityId. This is a READ-ONLY data tool -- it does NOT require an active globe session. Use after search_entities or get_entities_in_region to retrieve complete properties for one entity. Before calling, verify the plugin is active via tools/list. Returns emptyReason on empty results: 'plugin_not_streaming' (plugin not loaded or not streaming), 'no_data_matches' (nothing matched -- entity not found in snapshot). Example: get_entity_details({ pluginId: 'flights', entityId: 'BA123' })",
                    json!({"type":"object","properties":{"pluginId":{"type":"string","description":"The plugin that owns this entity"},"entityId":{"type":"string","description":"The entity identifier"}},"required":["pluginId","entityId"]}),
                ),
                tool(
                    "get_plugin_data",
                    "Full data snapshot returning current entities for one plugin by pluginId. This is a READ-ONLY data tool -- it does NOT require an active globe session. Use to bulk-read a plugin's live state. Before calling, verify the plugin is active via tools/list. Returns emptyReason on empty results: 'plugin_not_streaming' (plugin not loaded or not streaming), 'no_data_matches' (nothing matched -- plugin loaded but no entities streamed yet). Response is capped at 200 entities. When 'truncated' is true, check 'totalMatched' for the full count. Includes a capturedAt timestamp when the plugin has streamed data (absent for the not-loaded case). Example: get_plugin_data({ pluginId: 'earthquakes' })",
                    json!({"type":"object","properties":{"pluginId":{"type":"string","description":"The plugin identifier"}},"required":["pluginId"]}),
                ),
                tool(
                    "set_filter",
                    "Requires a live, signed-in WorldWideView browser tab; without an open globe tab the command is accepted but has no visible effect. Apply one or more filters to a plugin's live globe layer (no page reload). Use after get_plugin_filters to discover valid filter ids; affects the live globe layer, not data query tools. Use list_available_plugins to confirm valid pluginIds before calling. Limitations: filter ids are plugin-specific; unknown pluginIds produce a warning in the response. Parameters: pluginId (string, required); filters (object, required) -- filterId -> { type: 'text', value } | { type: 'select', values } | { type: 'range', min, max } | { type: 'boolean', value }; sessionId (optional). Output: 'set_filter command enqueued for <pluginId> (N filter(s))' or a warning when the pluginId is unrecognized. Example: set_filter({ pluginId: 'flights', filters: { status: { type: 'select', values: ['airborne'] } } }).",
                    json!({"type":"object","properties":{"pluginId":{"type":"string","description":"Plugin whose layer to filter, e.g. 'flights'"},"filters":{"type":"object","description":"Map of filterId -> filter value. Discover valid filter ids via get_plugin_filters."},"sessionId":{"type":"string","description":"Target globe session id. Omit to target most-recently-active tab."}},"required":["pluginId","filters"]}),
                ),
                tool(
                    "clear_filter",
                    "Requires a live, signed-in WorldWideView browser tab; without an open globe tab the command is accepted but has no visible effect. Clear active filters on the live globe. Prefer clear_filter over re-setting filters to empty values; omit pluginId to clear ALL filters across every plugin at once. Limitations: requires an active globe session; returns 'no active globe session to control' when no tab is live. Parameters: pluginId (string, optional) -- omit to clear all plugins; sessionId (optional). Output: 'clear_filter enqueued for <pluginId>' or 'clear_filter enqueued for ALL plugins'. Example: clear_filter({ pluginId: 'flights' }) or clear_filter({}).",
                    json!({"type":"object","properties":{"pluginId":{"type":"string","description":"Plugin whose filters to clear. Omit to clear ALL filters on the globe."},"sessionId":{"type":"string","description":"Target globe session id. Omit to target most-recently-active tab."}}}),
                ),
                tool(
                    "get_plugin_filters",
                    "Read-only discovery: list filterable fields a plugin has declared, so you can build a valid set_filter call. Use before set_filter to confirm filter ids and value types for a plugin. Limitations: returns { available: false, reason: 'no_session_active' } when no globe session is active (browser must be open); returns { available: false, reason: 'plugin not loaded' } when the plugin has not published its catalog. Parameters: pluginId (string, required) -- the plugin to inspect. Output: { available: true, filters: FilterDefinition[] } when the plugin is loaded, where each FilterDefinition is { id, label, type: 'text'|'select'|'range'|'boolean', propertyKey, options?, range? }; or { available: false, reason: 'plugin not loaded' | 'no_session_active' } when unavailable. Example: get_plugin_filters({ pluginId: 'flights' }) -> { available: true, filters: [{ id: 'status', label: 'Status', type: 'select', options: [...] }] }.",
                    json!({"type":"object","properties":{"pluginId":{"type":"string","description":"Plugin to inspect for declared filterable fields"}},"required":["pluginId"]}),
                ),
                tool(
                    "list_available_plugins",
                    "List all plugins currently streaming live data from the engine. Returns pluginId, pluginName, entityCount, and entityTypes (queryable field names) for each active plugin. Use this tool BEFORE search_entities or get_entities_in_region to verify the target plugin is actually streaming -- calling those tools with a non-streaming plugin always returns plugin_not_streaming. When the data engine is unreachable the result contains an empty plugins array and a reason field. No parameters required. Example: list_available_plugins({})",
                    json!({"type":"object","properties":{}}),
                ),
                tool(
                    "pan_globe",
                    "Requires a live, signed-in WorldWideView browser tab; without an open globe tab the command is accepted but has no visible effect. Fly the globe camera to an explicit coordinate. Requires an active globe session: READ globe://sessions first. If no tab is open, returns \\\"no active globe session to control\\\". Prefer pan_globe over focus_entity when you have a lat/lon and no entity id, or when focus_entity entity-id resolution is not needed. Limitations: latitude [-90, 90], longitude [-180, 180], altitude > 0 metres; out-of-range values are rejected. Parameters: lat (required), lon (required), alt in metres (required), heading (deg, optional), pitch (deg, optional), duration (seconds, optional), sessionId (optional, omit to target most-recently-active tab). Example: pan_globe({lat:48.8566,lon:2.3522,alt:500000})",
                    json!({"type":"object","properties":{"lat":{"type":"number","description":"Latitude in decimal degrees [-90, 90]"},"lon":{"type":"number","description":"Longitude in decimal degrees [-180, 180]"},"alt":{"type":"number","description":"Altitude in metres above the ellipsoid (must be > 0)"},"heading":{"type":"number","description":"Camera heading in degrees (0 = north)"},"pitch":{"type":"number","description":"Camera pitch in degrees (-90 = straight down)"},"duration":{"type":"number","description":"Flight animation duration in seconds"},"sessionId":{"type":"string","description":"Target globe session id. Obtain valid ids by reading the globe://sessions resource. Omit to target your most-recently-active browser tab."}},"required":["lat","lon","alt"]}),
                ),
                tool(
                    "focus_entity",
                    "Requires a live, signed-in WorldWideView browser tab; without an open globe tab the command is accepted but has no visible effect. Point the globe camera at a known entity or coordinate. Requires an active globe session: READ globe://sessions first. If no tab is open, returns \\\"no active globe session to control\\\". Prefer focus_entity over pan_globe when you have an entity id and want to centre on it. When lat/lon are provided they are used directly. When only entityId is provided (no lat/lon), the server resolves coordinates via pluginId + entityId lookup -- include pluginId for a faster, scoped lookup. Returns an error string when entityId cannot be resolved to coordinates. Limitations: latitude [-90, 90], longitude [-180, 180]. Parameters: entityId (optional), pluginId (optional, scopes entity lookup), lat (optional), lon (optional), sessionId (optional). Example: focus_entity({entityId:\\\"ship-123\\\",pluginId:\\\"ais\\\",lat:35.68,lon:139.69})",
                    json!({"type":"object","properties":{"entityId":{"type":"string","description":"Entity id to focus on"},"pluginId":{"type":"string","description":"Plugin that owns this entity -- narrows the id lookup when lat/lon are not provided"},"lat":{"type":"number","description":"Latitude to focus on [-90, 90]"},"lon":{"type":"number","description":"Longitude to focus on [-180, 180]"},"sessionId":{"type":"string","description":"Target globe session id. Obtain valid ids by reading the globe://sessions resource. Omit to target your most-recently-active browser tab."}}}),
                ),
                tool(
                    "toggle_layer",
                    "Requires a live, signed-in WorldWideView browser tab; without an open globe tab the command is accepted but has no visible effect. Enable or disable a plugin data layer on the globe. Requires an active globe session: READ globe://sessions first. If no tab is open, returns \\\"no active globe session to control\\\". Prefer toggle_layer over pan_globe or set_timeline when changing layer visibility, not camera position or playback time. Use list_available_plugins to confirm valid layerIds before calling. Limitations: layerId must match an installed plugin id. When the id is not recognized a warning is included in the response. Parameters: layerId (required), enabled (true/false, optional -- omit to toggle current state), sessionId (optional). Example: toggle_layer({layerId:\\\"ais\\\",enabled:true})",
                    json!({"type":"object","properties":{"layerId":{"type":"string","description":"The plugin/layer identifier to toggle"},"enabled":{"type":"boolean","description":"True to enable, false to disable, omit to toggle"},"sessionId":{"type":"string","description":"Target globe session id. Obtain valid ids by reading the globe://sessions resource. Omit to target your most-recently-active browser tab."}},"required":["layerId"]}),
                ),
                tool(
                    "set_timeline",
                    "Requires a live, signed-in WorldWideView browser tab; without an open globe tab the command is accepted but has no visible effect. Set the globe timeline position, time window, or playback mode. Requires an active globe session: READ globe://sessions first. If no tab is open, returns \\\"no active globe session to control\\\". Prefer set_timeline over toggle_layer or pan_globe when adjusting time or playback, not layer visibility or camera position. Limitations: currentTime must be ISO 8601; timeWindow must be one of '1h','6h','24h','48h','7d'. Parameters: currentTime (ISO 8601, optional), timeWindow (optional), isPlaybackMode (boolean, optional), sessionId (optional). Example: set_timeline({timeWindow:\\\"24h\\\",isPlaybackMode:true})",
                    json!({"type":"object","properties":{"currentTime":{"type":"string","description":"ISO 8601 datetime to seek to"},"timeWindow":{"type":"string","enum":["1h","6h","24h","48h","7d"],"description":"Time window: one of '1h', '6h', '24h', '48h', '7d'"},"isPlaybackMode":{"type":"boolean","description":"True to start playback, false to pause"},"sessionId":{"type":"string","description":"Target globe session id. Obtain valid ids by reading the globe://sessions resource. Omit to target your most-recently-active browser tab."}}}),
                ),
                tool(
                    "geocode_location",
                    "Resolve a place name or address to coordinates and a bounding box via OpenStreetMap Nominatim. Use before fly_to to obtain lat/lng from a name; do not guess coordinates. Limitations: Nominatim is rate-limited per user; results are cached 24h; returns 'no results found' when nothing matches. Parameters: query (string, required) - place name or address; limit (integer 1-20, optional, default 5). Output: JSON array sorted by importance, each { lat, lng, name, name_en, type, addresstype, country, display_name, bbox: [west,south,east,north], importance }. Example: geocode_location({ query: 'Paris', limit: 3 }) -> [{ lat: 48.85, lng: 2.35, name: 'Paris', bbox: [...] }].",
                    json!({"type":"object","properties":{"query":{"type":"string","description":"Location name or address to geocode"},"limit":{"type":"integer","description":"Max results to return (default 5, max 20)"}},"required":["query"]}),
                ),
                tool(
                    "fly_to",
                    "Requires a live, signed-in WorldWideView browser tab; without an open globe tab the command is accepted but has no visible effect. Fly the live globe camera to a geocoded coordinate, optionally fitting a bounding box in view. Requires an active globe session (read globe://sessions first); returns 'no active globe session to control' when no tab is live. Prefer pan_globe for relative panning or focus_entity to snap to a known entity; use fly_to when you have explicit lat/lng (e.g. from geocode_location). Parameters: lat (-90..90, required), lng (-180..180, required), altitude (metres, optional, default 15000), bbox ([west,south,east,north], optional - fit this region in view), sessionId (optional - omit for most-recently-active tab). Example: fly_to({ lat: 48.85, lng: 2.35 }) or fly_to({ lat: 0, lng: 0, bbox: [2.2,48.8,2.5,48.9] }).",
                    json!({"type":"object","properties":{"lat":{"type":"number","description":"Latitude [-90, 90]"},"lng":{"type":"number","description":"Longitude [-180, 180]"},"altitude":{"type":"number","description":"Altitude in metres above ellipsoid (default 15000)"},"bbox":{"type":"array","items":{"type":"number"},"description":"[west, south, east, north] bounding box to fit in view"},"sessionId":{"type":"string","description":"Target globe session id. Omit to target most-recently-active tab."}},"required":["lat","lng"]}),
                ),
                tool(
                    "investigate_area",
                    "Investigate what is happening near a named place for a given entity type. Geocodes the place, finds a matching streaming plugin, queries entities in the bounding region, pans the camera when a session is active, and returns entities + a human-readable summary. Use this tool when an agent asks 'what is near X?' or 'show me Y around Z'. Prefer this over manual geocode + search_entities sequences. When no matching plugin streams the given entity_type, the summary explains this and suggests list_available_plugins. When no active session is found, entities are still returned but the summary notes the camera pan was skipped. Response is capped at 200 entities total across all matched plugins. When 'truncated' is true, 'cappedTotal' holds the sum of per-plugin results before the global cap (not the true global count, because each plugin is itself queried with its own 100-entity limit). Parameters: place_name (required), entity_type (required, case-insensitive substring match against plugin ids/names), radius_km (optional, default 50). Example: investigate_area({place_name:\\\"Auckland\\\",entity_type:\\\"flights\\\",radius_km:100})",
                    json!({"type":"object","properties":{"place_name":{"type":"string","description":"Place name to geocode (free-text, e.g. 'Auckland', 'Tokyo Bay')"},"entity_type":{"type":"string","description":"Entity type to look for -- case-insensitive substring matched against streaming plugin ids/names"},"radius_km":{"type":"number","description":"Search radius in kilometres around the geocoded centre (default 50)"}},"required":["place_name","entity_type"]}),
                ),
                tool(
                    "find_nearby_entities",
                    "Server-side proximity search for the nearest entities around a center, sorted by true Haversine great-circle distance (nearest first) with distanceKm on every result. This is a READ-ONLY data tool -- it does NOT require an active globe session. Provide the center either as coordinates (lat + lon) or as an existing entity (originPluginId + originEntityId, resolved server-side). radiusKm defaults to 50 (max 1000); entities farther than radiusKm are excluded. If targetPluginIds is omitted, every active streaming plugin is searched. Optional 'filters' apply inline property filters to candidates (independent of set_filter state). Returns emptyReason 'origin_entity_not_found' when the origin entity does not exist. Example: find_nearby_entities({ lat: 51.5074, lon: -0.1278, radiusKm: 100, targetPluginIds: ['flights'], limit: 10 }) Entity-based example: find_nearby_entities({ originPluginId: 'flights', originEntityId: 'BA123', radiusKm: 250 })",
                    json!({"type":"object","properties":{"lat":{"type":"number","description":"Center latitude [-90, 90]"},"lon":{"type":"number","description":"Center longitude [-180, 180]"},"originPluginId":{"type":"string","description":"Plugin ID of origin entity to center search around (alternative to lat/lon)"},"originEntityId":{"type":"string","description":"Entity ID of origin entity to center search around (alternative to lat/lon)"},"radiusKm":{"type":"number","description":"Search radius in kilometres (default 50, max 1000)"},"targetPluginIds":{"type":"array","items":{"type":"string"},"description":"Optional list of plugin IDs to search within (e.g. ['flights', 'maritime']). If omitted, searches all active plugins."},"limit":{"type":"number","description":"Maximum entities to return (default 20, max 100, nearest first)"},"filters":{"type":"object","description":"Optional property filters applied to candidate entities"}}}),
                ),
                tool(
                    "correlate_trading_signals",
                    "Correlate a trading/news query with nearby geospatial entities, shared correlation keys, and configured related layers",
                    json!({"type":"object","properties":{"query":{"type":"string"},"radiusKm":{"type":"number"},"limit":{"type":"number"}},"required":["query"]}),
                ),
                tool(
                    "get_globe_context",
                    "Retrieve the full current globe context in one call: sessionCount, camera viewport, active layers, filter definitions (note: applied values are NOT server-tracked), and streaming plugin list. Use this tool at the start of a session to orient yourself without reading multiple globe:// resources separately. When no browser session is active, returns sessionCount:0 and camera:null without error -- open the app in a browser tab first to create a session. Filters field shows definitions (field names/types) only; applied filter values are browser-side and not tracked by the server. No parameters required. Example: get_globe_context({})",
                    json!({"type":"object","properties":{}}),
                ),
                tool(
                    "get_regional_analytics",
                    "Compute aggregated geospatial statistics, category/type distributions, and density clusters within a bounding box. Returns totalCount, per-plugin entity counts, optional property breakdown (groupBy), and spatial density clusters without dumping raw entity lists. This is a READ-ONLY data tool -- it does not require an active browser session. Example: get_regional_analytics({ north: 55, south: 50, east: 5, west: -5, groupBy: 'type', clusterResolution: 4 })",
                    json!({"type":"object","properties":{"north":{"type":"number","description":"Northern latitude bound (-90 to 90)"},"south":{"type":"number","description":"Southern latitude bound (-90 to 90)"},"east":{"type":"number","description":"Eastern longitude bound (-180 to 180)"},"west":{"type":"number","description":"Western longitude bound (-180 to 180)"},"pluginId":{"type":"string","description":"Restrict analysis to a single plugin (e.g. 'aviation')"},"pluginIds":{"type":"array","items":{"type":"string"},"description":"Restrict analysis to specific plugin IDs"},"groupBy":{"type":"string","description":"Entity property or field to group counts by (e.g. 'type', 'status', 'country', 'operator', 'plugin')"},"clusterResolution":{"type":"number","description":"Grid clustering resolution (1 to 10 divisions per axis, default 4)"},"topN":{"type":"number","description":"Maximum top categories returned in groupBy breakdown before grouping remainder into 'other' (default 10)"}},"required":["north","south","east","west"]}),
                ),
                tool(
                    "list_favorites",
                    "List the authenticated user's bookmarked entities, most recently seen first. Use to find entityIds before calling remove_favorite, or to review which entities are currently live. Limitations: status is 'live' only with an active globe session; with no active session ALL entries are reported 'stale'. Returns [] when there are no favorites. Parameters: none. Output: JSON array, each { id, entityId, pluginId, label, pluginName, lastSeen, notes, status: 'live'|'stale' }. Example: list_favorites({}) -> [{ entityId: 'AFR123', pluginId: 'flights', label: 'Air France 123', notes: null, status: 'live' }].",
                    json!({"type":"object","properties":{}}),
                ),
                tool(
                    "save_favorite",
                    "Bookmark an entity so the user can return to it later (upsert by entityId -- re-saving updates, not duplicates). Use when the user wants to track a specific entity across sessions. Limitations: entityId must be the exact id used by the plugin; no validation is performed against live data. Parameters: entityId (string, required); pluginId (string, required); name (string, optional, defaults to entityId). Output: 'Saved favorite: <label>'. Example: save_favorite({ entityId: 'AFR123', pluginId: 'flights', name: 'Air France 123' }).",
                    json!({"type":"object","properties":{"entityId":{"type":"string","description":"Unique entity identifier"},"pluginId":{"type":"string","description":"Plugin that owns this entity"},"name":{"type":"string","description":"Human-readable label for the bookmark (defaults to entityId)"}},"required":["entityId","pluginId"]}),
                ),
                tool(
                    "update_favorite",
                    "Rename or annotate an existing bookmarked entity without deleting and re-creating it. Use when the user wants to change the display name or add a personal note to an existing favorite. Limitations: at least one of name or notes must be supplied; favoriteId must match an existing bookmark owned by the user. Parameters: favoriteId (string, required, the entityId of the bookmark); name (string, optional, new display label); notes (string, optional, free-text annotation). Output: 'Updated favorite: <label>' on success, or an error string. Example: update_favorite({ favoriteId: 'AFR123', name: 'Air France 123', notes: 'Check weekly' }).",
                    json!({"type":"object","properties":{"favoriteId":{"type":"string","description":"The entityId of the favorite to update"},"name":{"type":"string","description":"New display label for the bookmark"},"notes":{"type":"string","description":"Free-text annotation to store with the bookmark"}},"required":["favoriteId"]}),
                ),
                tool(
                    "remove_favorite",
                    "Delete a bookmarked entity from the authenticated user's favorites. Pair with list_favorites to find the correct entityId before removing. Limitations: deletes by exact entityId; removing an entity that is not currently a favorite returns 'remove_favorite failed' (call list_favorites first to confirm it exists). Parameters: entityId (string, required). Output: 'Removed favorite: <entityId>'. Example: remove_favorite({ entityId: 'AFR123' }).",
                    json!({"type":"object","properties":{"entityId":{"type":"string","description":"Entity identifier to remove from favorites"}},"required":["entityId"]}),
                ),
            ];
            let mut namespaced: std::collections::HashMap<String, Value> =
                std::collections::HashMap::new();
            for tool in static_plugin_tools(&state).await {
                if let Some(name) = tool.get("name").and_then(Value::as_str) {
                    let mut listed = tool.clone();
                    if let Some(object) = listed.as_object_mut() {
                        object.remove("pluginId");
                    }
                    namespaced.insert(name.to_owned(), listed);
                }
            }
            let mut catalog_tools = Vec::new();
            append_catalog_tools(
                &mut catalog_tools,
                active_catalog(&state, &user_id)
                    .await
                    .map(|(_, catalog)| catalog)
                    .as_ref(),
            );
            for tool in catalog_tools {
                if let Some(name) = tool.get("name").and_then(Value::as_str) {
                    namespaced.insert(name.to_owned(), tool);
                }
            }
            tools.extend(namespaced.into_values());
            for tool in tools.iter_mut() {
                enrich_tool_schema(tool);
            }
            Ok(Json(
                json!({"jsonrpc":"2.0","id":id,"result":{"tools":tools}}),
            ))
        }
        "prompts/list" => Ok(Json(json!({"jsonrpc":"2.0","id":id,"result":{"prompts":[
            {"name":"orient-globe","title":"Orient Globe","description":"Returns active globe sessions, loaded layers, and camera state in one call. Call this first so you know which sessions exist and what each tab is showing before issuing any command tool."},
            {"name":"investigate","title":"Investigate a Place","description":"Returns a step-numbered workflow for investigating a named place on the globe. Covers geocoding, plugin availability check, camera navigation, layer toggling, and entity querying. Provide a place name for a tailored guide, or omit for the generic template.","arguments":[{"name":"place","description":"Optional place name","required":false}]}
        ]}}))),
        "prompts/get" => {
            let name = body
                .pointer("/params/name")
                .and_then(Value::as_str)
                .unwrap_or_default();
            match name {
                "orient-globe" => {
                    return Ok(prompt_result(
                        orientation_prompt(&state, &user_id).await,
                        id,
                    ))
                }
                "investigate" => {
                    return Ok(prompt_result(
                        investigation_prompt(
                            body.pointer("/params/arguments/place")
                                .and_then(Value::as_str),
                        ),
                        id,
                    ))
                }
                _ => return Ok(rpc_error(id, -32602, "Unknown prompt")),
            }
        }
        "resources/list" => Ok(Json(json!({"jsonrpc":"2.0","id":id,"result":{"resources":[
            {"uri":"globe://sessions","name":"globe-sessions","description":"Active globe sessions for the authenticated user"},
            {"uri":"globe://layers","name":"globe-layers","description":"Active layer map from the most-recent globe session"}
        ]}}))),
        "resources/templates/list" => Ok(Json(
            json!({"jsonrpc":"2.0","id":id,"result":{"resourceTemplates":[
                {"uriTemplate":"globe://state/{sessionId}","name":"globe-state","description":"Full GlobeStateSnapshot for a specific session"}
            ]}}),
        )),
        "resources/read" => {
            let uri = body
                .pointer("/params/uri")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let text = if uri == "globe://layers" {
                let sessions = state.active_sessions(&user_id).await;
                if sessions.is_empty() {
                    "{}".to_owned()
                } else {
                    let snapshot = state.read_globe_state(&user_id, &sessions[0].0).await;
                    serde_json::to_string(
                        &snapshot
                            .and_then(|snap| snap.get("layers").cloned())
                            .unwrap_or_else(|| json!({})),
                    )
                    .unwrap_or_else(|_| "{}".into())
                }
            } else if uri == "globe://sessions" {
                let sessions = state.active_sessions(&user_id).await.into_iter().map(|(session_id,last_seen)|json!({"sessionId":session_id,"lastSeen":last_seen})).collect::<Vec<_>>();
                serde_json::to_string(&sessions).unwrap_or_else(|_| "[]".into())
            } else if let Some(session_id) = uri.strip_prefix("globe://state/") {
                let snapshot = state.read_globe_state(&user_id, session_id).await;
                serde_json::to_string(&snapshot).unwrap_or_else(|_| "null".into())
            } else {
                return Ok(rpc_error(id, -32602, "Unknown resource"));
            };
            Ok(Json(
                json!({"jsonrpc":"2.0","id":id,"result":{"contents":[{"uri":uri,"mimeType":"application/json","text":text}]}}),
            ))
        }
        "tools/call" => {
            let name = body
                .pointer("/params/name")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let args = body
                .pointer("/params/arguments")
                .cloned()
                .unwrap_or_else(|| json!({}));
            if let Some(message) = zod_boundary_error(name, &args) {
                return Ok(rpc_error(id, -32602, &message));
            }
            match name {
                "search_entities" => {
                    let query = args
                        .get("query")
                        .or_else(|| args.get("q"))
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .trim();
                    if query.is_empty() {
                        return Ok(text_result(
                            id,
                            json!({"success":true,"entities":[],"count":0,"emptyReason":"no_data_matches"}),
                        ));
                    }
                    let plugin = args.get("pluginId").and_then(Value::as_str);
                    if plugin.is_some_and(|plugin| !state.store.has_layer(plugin)) {
                        return Ok(text_result(
                            id,
                            json!({"success":true,"entities":[],"count":0,"emptyReason":"plugin_not_streaming"}),
                        ));
                    }
                    let inline_filters = match parse_inline_filters(&args) {
                        Ok(filters) => filters,
                        Err(error) => return Ok(text_result(id, json!({"error":error}))),
                    };
                    let limit = args
                        .get("limit")
                        .and_then(Value::as_u64)
                        .unwrap_or(20)
                        .clamp(1, 20) as usize;
                    let lower = query.to_lowercase();
                    let entities = state
                        .store
                        .search(query, plugin)
                        .iter()
                        .filter(|entity| {
                            entity
                                .label
                                .as_deref()
                                .unwrap_or(&entity.id)
                                .to_lowercase()
                                .contains(&lower)
                        })
                        .filter(|entity| entity_matches_inline_filters(entity, &inline_filters))
                        .take(limit)
                        .map(search_result)
                        .collect::<Vec<_>>();
                    if entities.is_empty() {
                        return Ok(text_result(
                            id,
                            json!({"success":true,"entities":[],"count":0,"emptyReason":"no_data_matches"}),
                        ));
                    }
                    Ok(text_result(
                        id,
                        json!({"success":true,"entities":entities,"count":entities.len()}),
                    ))
                }
                "get_entities_in_region" => {
                    let vals = ["north", "south", "east", "west"]
                        .map(|k| args.get(k).and_then(Value::as_f64));
                    let (Some(north), Some(south), Some(east), Some(west)) =
                        (vals[0], vals[1], vals[2], vals[3])
                    else {
                        return Ok(text_result(
                            id,
                            json!({"success":false,"error":"Missing bounding box"}),
                        ));
                    };
                    let plugin = args.get("pluginId").and_then(Value::as_str);
                    if plugin.is_some_and(|plugin| !state.store.has_layer(plugin)) {
                        return Ok(text_result(
                            id,
                            json!({"success":true,"entities":[],"count":0,"emptyReason":"plugin_not_streaming"}),
                        ));
                    }
                    let limit = args
                        .get("limit")
                        .and_then(Value::as_u64)
                        .unwrap_or(100)
                        .clamp(1, 100) as usize;
                    let bbox = BoundingBox {
                        min_latitude: south,
                        min_longitude: west,
                        max_latitude: north,
                        max_longitude: east,
                    };
                    let all = state.store.region(bbox, plugin);
                    let total = all.len();
                    let entities = all
                        .iter()
                        .take(limit)
                        .map(search_result)
                        .collect::<Vec<_>>();
                    if entities.is_empty() {
                        let store_empty = state.store.summary().total_entities == 0;
                        let reason = if plugin.is_none() && store_empty {
                            "plugin_not_streaming"
                        } else {
                            "no_data_matches"
                        };
                        return Ok(text_result(
                            id,
                            json!({"success":true,"entities":[],"count":0,"emptyReason":reason}),
                        ));
                    }
                    let mut payload =
                        json!({"success":true,"entities":entities,"count":entities.len()});
                    if total > payload["count"].as_u64().unwrap_or(0) as usize {
                        payload["truncated"] = json!(true);
                        payload["totalMatched"] = json!(total);
                    }
                    Ok(text_result(id, payload))
                }
                "get_entity_details" => {
                    let Some(plugin_id) = args.get("pluginId").and_then(Value::as_str) else {
                        return Ok(text_result(id, json!({"error":"pluginId is required"})));
                    };
                    let Some(entity_id) = args.get("entityId").and_then(Value::as_str) else {
                        return Ok(text_result(id, json!({"error":"entityId is required"})));
                    };
                    if !state.store.has_layer(plugin_id) {
                        return Ok(text_result(
                            id,
                            json!({"success":true,"data":null,"emptyReason":"plugin_not_streaming"}),
                        ));
                    }
                    let entity = state
                        .store
                        .layer_entities(plugin_id)
                        .into_iter()
                        .find(|entity| entity.id == entity_id);
                    let Some(entity) = entity else {
                        return Ok(text_result(
                            id,
                            json!({"success":true,"data":null,"emptyReason":"no_data_matches"}),
                        ));
                    };
                    Ok(text_result(id, json!({"success":true,"entity":entity})))
                }
                "get_plugin_data" => {
                    let Some(plugin_id) = args.get("pluginId").and_then(Value::as_str) else {
                        return Ok(text_result(id, json!({"error":"pluginId is required"})));
                    };
                    if !state.store.has_layer(plugin_id) {
                        return Ok(text_result(
                            id,
                            json!({"success":true,"data":null,"emptyReason":"plugin_not_streaming"}),
                        ));
                    }
                    let all = state.store.layer_entities(plugin_id);
                    let captured_at = all
                        .iter()
                        .map(|entity| entity.timestamp)
                        .max()
                        .map(|ts| ts.to_rfc3339());
                    if all.is_empty() {
                        let mut payload = json!({"success":true,"entities":[],"count":0,"emptyReason":"no_data_matches"});
                        if let Some(captured) = &captured_at {
                            payload["capturedAt"] = json!(captured);
                        }
                        return Ok(text_result(id, payload));
                    }
                    let total = all.len();
                    let truncated = total > 200;
                    let entities = all.into_iter().take(200).collect::<Vec<_>>();
                    let count = entities.len();
                    let mut payload = json!({"success":true,"entities":entities,"count":count});
                    if truncated {
                        payload["truncated"] = json!(true);
                        payload["totalMatched"] = json!(total);
                    }
                    if let Some(captured) = &captured_at {
                        payload["capturedAt"] = json!(captured);
                    }
                    Ok(text_result(id, payload))
                }
                "set_filter" => {
                    let Some(plugin_id) = args.get("pluginId").and_then(Value::as_str) else {
                        return Ok(text_result(id, json!("pluginId is required")));
                    };
                    if plugin_id.is_empty() {
                        return Ok(text_result(id, json!("pluginId is required")));
                    }
                    if let Err(error) = parse_inline_filters(&args) {
                        return Ok(text_result(id, json!(error)));
                    }
                    let Some(filters) = args.get("filters").and_then(Value::as_object) else {
                        return Ok(text_result(id, json!("filters must be an object")));
                    };
                    let is_known = state.store.has_layer(plugin_id);
                    let command =
                        json!({"type":"setFilter","pluginId":plugin_id,"filters":filters});
                    match enqueue_session_command(&state, &user_id, &args, command).await {
                        Ok(_) => {
                            if !is_known {
                                return Ok(text_result(
                                    id,
                                    json!(format!(
                                        "Command enqueued, but pluginId '{plugin_id}' is not a recognized plugin. It may be ignored."
                                    )),
                                ));
                            }
                            Ok(text_result(
                                id,
                                json!(format!(
                                    "set_filter command enqueued for '{plugin_id}' ({} filter(s))",
                                    filters.len()
                                )),
                            ))
                        }
                        Err(error) => Ok(text_result(id, json!(error))),
                    }
                }
                "clear_filter" => {
                    let mut command = json!({"type":"clearFilter"});
                    if let Some(plugin_id) = args.get("pluginId").and_then(Value::as_str) {
                        command["pluginId"] = json!(plugin_id);
                    }
                    let plugin_id = args
                        .get("pluginId")
                        .and_then(Value::as_str)
                        .map(str::to_owned);
                    match enqueue_session_command(&state, &user_id, &args, command).await {
                        Ok(_) => Ok(text_result(
                            id,
                            json!(plugin_id
                                .map(|plugin| format!("clear_filter enqueued for '{plugin}'"))
                                .unwrap_or_else(|| "clear_filter enqueued for ALL plugins".into())),
                        )),
                        Err(error) => Ok(text_result(id, json!(error))),
                    }
                }
                "get_plugin_filters" => {
                    let Some(plugin_id) = args.get("pluginId").and_then(Value::as_str) else {
                        return Ok(text_result(
                            id,
                            json!({"available":false,"reason":"plugin not loaded"}),
                        ));
                    };
                    let Some((_session_id, catalog)) = active_catalog(&state, &user_id).await
                    else {
                        return Ok(text_result(
                            id,
                            json!({"available":false,"reason":"no_session_active"}),
                        ));
                    };
                    let filters = catalog
                        .get("filterDefinitions")
                        .and_then(Value::as_object)
                        .and_then(|definitions| definitions.get(plugin_id))
                        .cloned();
                    let Some(filters) = filters else {
                        return Ok(text_result(
                            id,
                            json!({"available":false,"reason":"plugin not loaded"}),
                        ));
                    };
                    Ok(text_result(id, json!({"available":true,"filters":filters})))
                }
                "focus_entity" => {
                    if command_session(&state, &user_id, &args).await.is_none() {
                        return Ok(text_result(id, json!("no active globe session to control")));
                    }
                    let mut resolved_lat = args.get("lat").and_then(Value::as_f64);
                    let mut resolved_lon = args.get("lon").and_then(Value::as_f64);
                    let entity_id = args.get("entityId").and_then(Value::as_str);
                    if resolved_lat.is_none() && resolved_lon.is_none() && entity_id.is_some() {
                        if let Some(plugin) = args.get("pluginId").and_then(Value::as_str) {
                            if let Some(entity) = state
                                .store
                                .layer_entities(plugin)
                                .into_iter()
                                .find(|entity| entity.id == entity_id.unwrap_or_default())
                            {
                                resolved_lat = Some(entity.latitude);
                                resolved_lon = Some(entity.longitude);
                            }
                        }
                        if resolved_lat.is_none() {
                            return Ok(text_result(
                                id,
                                json!(format!(
                                    "Could not resolve entityId '{}' to coordinates. Provide pluginId to scope the lookup, or include lat/lon directly.",
                                    entity_id.unwrap_or_default()
                                )),
                            ));
                        }
                    }
                    let mut command = json!({"type":"focusEntity"});
                    if let Some(entity_id) = entity_id {
                        command["entityId"] = json!(entity_id);
                    }
                    if let Some(lat) = resolved_lat {
                        command["lat"] = json!(lat);
                    }
                    if let Some(lon) = resolved_lon {
                        command["lon"] = json!(lon);
                    }
                    match enqueue_session_command(&state, &user_id, &args, command).await {
                        Ok(_) => Ok(text_result(
                            id,
                            json!(format!(
                                "Focus entity command enqueued (entityId={}, lat={}, lon={})",
                                entity_id.unwrap_or("none"),
                                resolved_lat
                                    .map(|v| v.to_string())
                                    .unwrap_or_else(|| "none".into()),
                                resolved_lon
                                    .map(|v| v.to_string())
                                    .unwrap_or_else(|| "none".into())
                            )),
                        )),
                        Err(error) => Ok(text_result(id, json!(error))),
                    }
                }
                "toggle_layer" => {
                    let Some(layer_id) = args.get("layerId").and_then(Value::as_str) else {
                        return Ok(text_result(
                            id,
                            json!({"success":false,"error":"layerId is required"}),
                        ));
                    };
                    if command_session(&state, &user_id, &args).await.is_none() {
                        return Ok(text_result(id, json!("no active globe session to control")));
                    }
                    let is_known = state.manifests.iter().any(|manifest| {
                        manifest.id == layer_id && state.store.has_layer(&manifest.id)
                    });
                    let mut command = json!({"type":"toggleLayer","layerId":layer_id});
                    if let Some(enabled) = args.get("enabled").and_then(Value::as_bool) {
                        command["enabled"] = json!(enabled);
                    }
                    match enqueue_session_command(&state, &user_id, &args, command).await {
                        Ok(_) => {
                            if !is_known {
                                return Ok(text_result(
                                    id,
                                    json!(format!("Command enqueued, but layerId '{layer_id}' is not a recognized plugin. It may be ignored.")),
                                ));
                            }
                            Ok(text_result(
                                id,
                                json!(format!("Layer '{layer_id}' toggle command enqueued")),
                            ))
                        }
                        Err(error) => Ok(text_result(id, json!(error))),
                    }
                }
                "set_timeline" => {
                    if command_session(&state, &user_id, &args).await.is_none() {
                        return Ok(text_result(id, json!("no active globe session to control")));
                    }
                    let mut command = json!({"type":"setTimeline"});
                    if let Some(current_time) = args.get("currentTime").and_then(Value::as_str) {
                        command["currentTime"] = json!(current_time);
                    }
                    if let Some(window) = args.get("timeWindow").and_then(Value::as_str) {
                        command["timeWindow"] = json!(window);
                    }
                    if let Some(playback) = args.get("isPlaybackMode").and_then(Value::as_bool) {
                        command["isPlaybackMode"] = json!(playback);
                    }
                    match enqueue_session_command(&state, &user_id, &args, command).await {
                        Ok(_) => Ok(text_result(id, json!("Timeline command enqueued"))),
                        Err(error) => Ok(text_result(id, json!(error))),
                    }
                }
                "pan_globe" => {
                    let lat = args.get("lat").and_then(Value::as_f64);
                    let lon = args.get("lon").and_then(Value::as_f64);
                    let alt = args.get("alt").and_then(Value::as_f64);
                    let (Some(lat), Some(lon), Some(alt)) = (lat, lon, alt) else {
                        return Ok(text_result(
                            id,
                            json!({"success":false,"error":"lat, lon, and alt are required"}),
                        ));
                    };
                    if !(-90.0..=90.0).contains(&lat)
                        || !(-180.0..=180.0).contains(&lon)
                        || alt <= 0.0
                    {
                        return Ok(text_result(
                            id,
                            json!({"success":false,"error":"coordinates out of range"}),
                        ));
                    }
                    let explicit_session = args
                        .get("sessionId")
                        .and_then(Value::as_str)
                        .map(str::to_owned);
                    let session = match explicit_session {
                        Some(value) => Some(value),
                        None => state.resolve_active_session_id(&user_id).await,
                    };
                    let Some(session_id) = session else {
                        return Ok(text_result(id, json!("no active globe session to control")));
                    };
                    let mut command = json!({"type":"pan","lat":lat,"lon":lon,"alt":alt});
                    for key in ["heading", "pitch", "duration"] {
                        if let Some(value) = args.get(key).and_then(Value::as_f64) {
                            command[key] = json!(value);
                        }
                    }
                    state
                        .enqueue_globe_command(&user_id, &session_id, command)
                        .await;
                    Ok(text_result(
                        id,
                        json!(format!("Camera panning to lat={lat}, lon={lon}, alt={alt}")),
                    ))
                }
                "investigate_area" => {
                    let Some(place_name) = args
                        .get("place_name")
                        .and_then(Value::as_str)
                        .filter(|v| !v.is_empty())
                    else {
                        return Ok(text_result(
                            id,
                            json!({"entities":[],"summary":"place_name is required"}),
                        ));
                    };
                    let Some(entity_type) = args
                        .get("entity_type")
                        .and_then(Value::as_str)
                        .filter(|v| !v.is_empty())
                    else {
                        return Ok(text_result(
                            id,
                            json!({"entities":[],"summary":"entity_type is required"}),
                        ));
                    };
                    let radius = args
                        .get("radius_km")
                        .and_then(Value::as_f64)
                        .unwrap_or(50.0);
                    let Ok(raw) = fetch_nominatim(&state, place_name, 1).await else {
                        return Ok(text_result(
                            id,
                            json!({"entities":[],"summary":format!("investigate_area encountered an unexpected error for \"{place_name}\". Please retry shortly.")}),
                        ));
                    };
                    let Some(first) = raw.first() else {
                        return Ok(text_result(
                            id,
                            json!({"entities":[],"summary":format!("Could not geocode \"{place_name}\". Try a more specific or differently spelled place name.")}),
                        ));
                    };
                    let geo = normalize_nominatim(first);
                    let lat = geo.get("lat").and_then(Value::as_f64).unwrap_or(0.0);
                    let lng = geo.get("lng").and_then(Value::as_f64).unwrap_or(0.0);
                    let display = geo
                        .get("display_name")
                        .and_then(Value::as_str)
                        .unwrap_or(place_name);
                    let lower = entity_type.to_ascii_lowercase();
                    let all = state.store.all_entities();
                    let mut matched = state
                        .manifests
                        .iter()
                        .filter(|manifest| {
                            (manifest.id.to_ascii_lowercase().contains(&lower)
                                || manifest.name.to_ascii_lowercase().contains(&lower))
                                && all.iter().any(|entity| entity.plugin_id == manifest.id)
                        })
                        .map(|manifest| manifest.id.clone())
                        .collect::<Vec<_>>();
                    if matched.is_empty() {
                        return Ok(text_result(
                            id,
                            json!({"entities":[],"summary":format!("No active plugin streams \"{entity_type}\". Use list_available_plugins to see which entity types are currently streaming, then retry investigate_area with a matching entity_type.")}),
                        ));
                    }
                    let bbox = radius_bbox(lat, lng, radius);
                    let mut entities = Vec::new();
                    for plugin in &matched {
                        entities.extend(
                            state
                                .store
                                .region(bbox, Some(plugin))
                                .into_iter()
                                .take(100)
                                .map(|entity| search_result(&entity)),
                        );
                    }
                    let session_present = state.resolve_active_session_id(&user_id).await.is_some();
                    if session_present {
                        let _ = enqueue_session_command(
                            &state,
                            &user_id,
                            &args,
                            json!({"type":"pan","lat":lat,"lon":lng,"alt":300_000.0}),
                        )
                        .await;
                    }
                    let capped_total = entities.len();
                    let truncated = capped_total > 200;
                    if truncated {
                        entities.truncate(200);
                    }
                    let camera_note = if session_present {
                        "Camera has been panned to the area."
                    } else {
                        "No active globe session -- camera pan skipped."
                    };
                    let empty_camera_note = if session_present {
                        "Camera was panned to the area."
                    } else {
                        "No active globe session -- camera pan skipped."
                    };
                    let summary = if entities.is_empty() {
                        format!("No {entity_type} entities found near {display} (plugin: {}). The plugin is streaming but returned no data for this region and radius. {empty_camera_note}",matched[0])
                    } else {
                        format!("Found {} {entity_type} entit{} near {display} (plugin: {}). {camera_note}",entities.len(),if entities.len()==1{"y"}else{"ies"},matched[0])
                    };
                    let mut result =
                        json!({"entities":entities,"count":entities.len(),"summary":summary});
                    if truncated {
                        result["truncated"] = json!(true);
                        result["cappedTotal"] = json!(capped_total);
                    }
                    Ok(text_result(id, result))
                }
                "geocode_location" => {
                    let Some(query) = args
                        .get("query")
                        .and_then(Value::as_str)
                        .map(str::trim)
                        .filter(|v| !v.is_empty())
                    else {
                        return Ok(text_result(id, json!("query is required")));
                    };
                    let limit = args
                        .get("limit")
                        .and_then(Value::as_u64)
                        .unwrap_or(5)
                        .clamp(1, 20);
                    let cache_key = format!("geocode:{}:{limit}", query.to_ascii_lowercase());
                    let now = chrono::Utc::now().timestamp_millis();
                    if state.redis.is_some() {
                        if let Some(cached) = state.redis_get_string(&cache_key).await {
                            let value = serde_json::from_str::<Value>(&cached)
                                .unwrap_or_else(|_| json!([]));
                            return Ok(text_result(id, value));
                        }
                    } else if let Some((cached, stored_at)) = state
                        .geocode_cache
                        .read()
                        .ok()
                        .and_then(|cache| cache.get(&cache_key).cloned())
                    {
                        if now - stored_at < 86_400_000 {
                            let value = serde_json::from_str::<Value>(&cached)
                                .unwrap_or_else(|_| json!([]));
                            return Ok(text_result(id, value));
                        }
                    }
                    if state.redis.is_some() {
                        if let Some((false, _retry_after_ms)) = state
                            .redis_sliding_window(
                                &format!("nominatim:ratelimit:{user_id}"),
                                1,
                                1_000,
                            )
                            .await
                        {
                            return Ok(text_result(
                                id,
                                json!({"error":"rate_limited","retryAfterMs":1000}),
                            ));
                        }
                    } else {
                        if state
                            .geocode_user_rate
                            .read()
                            .ok()
                            .and_then(|rate| rate.get(&user_id).copied())
                            .as_ref()
                            .is_some_and(|last| now - *last < 1_000)
                        {
                            return Ok(text_result(
                                id,
                                json!({"error":"rate_limited","retryAfterMs":1000}),
                            ));
                        }
                        if let Ok(mut rate) = state.geocode_user_rate.write() {
                            rate.insert(user_id.clone(), now);
                        }
                    }
                    if !wait_for_nominatim_slot(&state).await {
                        return Ok(text_result(id, json!("no results found")));
                    }
                    let response = state
                        .http_client
                        .get("https://nominatim.openstreetmap.org/search")
                        .query(&[
                            ("q", query),
                            ("format", "json"),
                            ("limit", &limit.to_string()),
                            ("addressdetails", "1"),
                            ("namedetails", "1"),
                        ])
                        .header(
                            reqwest::header::USER_AGENT,
                            "WorldWideView-MCP/1.3 (contact@worldwideview.app)",
                        )
                        .timeout(std::time::Duration::from_secs(8))
                        .send()
                        .await;
                    let Ok(response) = response else {
                        return Ok(text_result(id, json!("geocode_location command failed")));
                    };
                    let Ok(raw) = response.json::<Vec<Value>>().await else {
                        return Ok(text_result(id, json!("geocode_location command failed")));
                    };
                    if raw.is_empty() {
                        return Ok(text_result(id, json!("no results found")));
                    }
                    let results = raw.iter().map(|item| {
                        let empty = Vec::new(); let bbox = item.get("boundingbox").and_then(Value::as_array).unwrap_or(&empty);
                        let num = |value: Option<&Value>| value.and_then(Value::as_str).and_then(|v| v.parse::<f64>().ok()).unwrap_or(0.0);
                        json!({"lat":item.get("lat").and_then(Value::as_str).and_then(|v|v.parse::<f64>().ok()).unwrap_or(0.0),"lng":item.get("lon").and_then(Value::as_str).and_then(|v|v.parse::<f64>().ok()).unwrap_or(0.0),"name":item.get("name").and_then(Value::as_str).unwrap_or_default(),"name_en":item.pointer("/namedetails/name:en").and_then(Value::as_str).or_else(||item.get("name").and_then(Value::as_str)).unwrap_or_default(),"type":item.get("type").and_then(Value::as_str).unwrap_or_default(),"addresstype":item.get("addresstype").and_then(Value::as_str).unwrap_or_default(),"country":item.pointer("/address/country").and_then(Value::as_str).unwrap_or_default(),"display_name":item.get("display_name").and_then(Value::as_str).unwrap_or_default(),"bbox":[num(bbox.get(2)),num(bbox.first()),num(bbox.get(3)),num(bbox.get(1))],"importance":item.get("importance").and_then(Value::as_f64).unwrap_or(0.0)})
                    }).collect::<Vec<_>>();
                    let serialized =
                        serde_json::to_string(&results).unwrap_or_else(|_| "[]".into());
                    if state.redis.is_some() {
                        state
                            .redis_set_ex_string(&cache_key, &serialized, 86_400)
                            .await;
                    } else if let Ok(mut cache) = state.geocode_cache.write() {
                        cache.insert(cache_key, (serialized.clone(), now));
                    }
                    return Ok(text_result(id, json!(results)));
                }
                "fly_to" => {
                    let (Some(lat), Some(lng)) = (
                        args.get("lat").and_then(Value::as_f64),
                        args.get("lng").and_then(Value::as_f64),
                    ) else {
                        return Ok(text_result(
                            id,
                            json!({"success":false,"error":"lat and lng are required"}),
                        ));
                    };
                    if !(-90.0..=90.0).contains(&lat) || !(-180.0..=180.0).contains(&lng) {
                        return Ok(text_result(id, json!("coordinates out of range")));
                    }
                    let alt = args
                        .get("altitude")
                        .and_then(Value::as_f64)
                        .unwrap_or(15_000.0);
                    if alt <= 0.0 {
                        return Ok(text_result(id, json!("altitude must be positive")));
                    }
                    let mut command = json!({"type":"flyTo","lat":lat,"lng":lng,"alt":alt});
                    if let Some(bbox) = args.get("bbox").and_then(Value::as_array) {
                        if bbox.len() == 4 {
                            command["bbox"] = json!(bbox);
                        }
                    }
                    let label = command
                        .get("bbox")
                        .and_then(Value::as_array)
                        .map(|bbox| {
                            format!(
                                "bbox=[{}]",
                                bbox.iter()
                                    .map(|v| v.as_f64().map(|n| n.to_string()).unwrap_or_default())
                                    .collect::<Vec<_>>()
                                    .join(",")
                            )
                        })
                        .unwrap_or_else(|| format!("lat={lat}, lng={lng}, alt={alt}"));
                    match enqueue_session_command(&state, &user_id, &args, command).await {
                        Ok(_) => Ok(text_result(
                            id,
                            json!(format!("fly_to command enqueued ({label})")),
                        )),
                        Err(error) => Ok(text_result(id, json!(error))),
                    }
                }
                "correlate_trading_signals" => {
                    let query = args
                        .get("query")
                        .or_else(|| args.get("q"))
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .trim();
                    if query.is_empty() {
                        return Ok(text_result(
                            id,
                            json!({"success":false,"error":"query is required"}),
                        ));
                    }
                    let radius_km = args
                        .get("radiusKm")
                        .and_then(Value::as_f64)
                        .unwrap_or(250.0)
                        .clamp(10.0, 2500.0);
                    let limit = args
                        .get("limit")
                        .and_then(Value::as_u64)
                        .unwrap_or(5)
                        .clamp(1, 10) as usize;
                    let matches = state.store.search(query, None);
                    let mut signals = dedupe_entities_with_merged_metadata(
                        matches.iter().filter(|entity| is_trading_signal(entity)),
                        limit,
                    );
                    if signals.is_empty() {
                        signals =
                            dedupe_entities_with_merged_metadata(matches.iter(), limit.min(3));
                    }
                    let all = state.store.all_entities();
                    let correlations = signals
                        .iter()
                        .map(|signal| {
                            let signal_keys = string_list(signal, "correlationKeys")
                                .into_iter()
                                .collect::<std::collections::HashSet<_>>();
                            let mut nearby = all
                                .iter()
                                .filter(|entity| entity.id != signal.id || entity.plugin_id != signal.plugin_id)
                                .filter(|entity| !same_underlying_item(signal, entity))
                                .filter_map(|entity| {
                                    let distance = distance_km(
                                        signal.latitude,
                                        signal.longitude,
                                        entity.latitude,
                                        entity.longitude,
                                    );
                                    (distance <= radius_km).then_some((distance, entity))
                                })
                                .collect::<Vec<_>>();
                            nearby.sort_by(|a, b| a.0.total_cmp(&b.0));
                            let nearby_rows = nearby
                                .iter()
                                .take(8)
                                .map(|(distance, entity)| {
                                    let shared = string_list(entity, "correlationKeys")
                                        .into_iter()
                                        .filter(|key| signal_keys.contains(key))
                                        .collect::<Vec<_>>();
                                    let mut row = compact_entity(entity, Some(*distance));
                                    if !shared.is_empty() {
                                        row["sharedCorrelationKeys"] = json!(shared);
                                    }
                                    row
                                })
                                .collect::<Vec<_>>();
                            let mut shared_key_matches = all
                                .iter()
                                .filter(|entity| entity.id != signal.id || entity.plugin_id != signal.plugin_id)
                                .filter(|entity| !same_underlying_item(signal, entity))
                                .filter_map(|entity| {
                                    let shared = string_list(entity, "correlationKeys")
                                        .into_iter()
                                        .filter(|key| signal_keys.contains(key))
                                        .count();
                                    (shared > 0).then_some((shared, entity))
                                })
                                .collect::<Vec<_>>();
                            shared_key_matches.sort_by(|a, b| b.0.cmp(&a.0));
                            let shared_key_rows = shared_key_matches
                                .iter()
                                .take(10)
                                .map(|(_, entity)| compact_entity(entity, None))
                                .collect::<Vec<_>>();
                            let related_layers = string_list(signal, "relatedLayers")
                                .into_iter()
                                .map(|layer| {
                                    let layer_entities = state.store.layer_entities(&layer);
                                    let count = layer_entities.len();
                                    let mut matching = layer_entities
                                        .iter()
                                        .filter(|entity| !same_underlying_item(signal, entity))
                                        .filter(|entity| {
                                            let keys = string_list(entity, "correlationKeys")
                                                .into_iter()
                                                .collect::<std::collections::HashSet<_>>();
                                            !keys.is_disjoint(&signal_keys)
                                                || entity
                                                    .label
                                                    .as_deref()
                                                    .unwrap_or_default()
                                                    .to_ascii_lowercase()
                                                    .contains(&query.to_ascii_lowercase())
                                        })
                                        .take(3)
                                        .map(|entity| compact_entity(entity, None))
                                        .collect::<Vec<_>>();
                                    if matching.is_empty() {
                                        matching = layer_entities
                                            .iter()
                                            .take(2)
                                            .map(|entity| compact_entity(entity, None))
                                            .collect();
                                    }
                                    json!({"pluginId":layer,"streaming":count>0,"entityCount":count,"sample":matching})
                                })
                                .collect::<Vec<_>>();
                            json!({
                                "signal": search_result(signal),
                                "nearbyEntities": nearby_rows,
                                "sharedKeyEntities": shared_key_rows,
                                "relatedLayers": related_layers,
                                "correlationRationale": "Matches are linked by query text, nested correlation keys, explicit relatedLayers metadata, current timestamps, and geographic proximity. Distances use representative point coordinates; news rows without confident event geography are market/topic anchors rather than event locations."
                            })
                        })
                        .collect::<Vec<_>>();
                    Ok(text_result(
                        id,
                        json!({
                            "success":true,
                            "query":query,
                            "signalCount":signals.len(),
                            "correlations":correlations,
                            "method":"property-aware full-text search + correlation-key intersection + related-layer lookup + haversine proximity over the currently streamed snapshot"
                        }),
                    ))
                }
                "find_nearby_entities" => {
                    let origin_plugin = args.get("originPluginId").and_then(Value::as_str);
                    let origin_entity = args.get("originEntityId").and_then(Value::as_str);
                    let has_origin = origin_plugin.is_some() || origin_entity.is_some();
                    if has_origin && (origin_plugin.is_none() || origin_entity.is_none()) {
                        return Ok(text_result(
                            id,
                            json!({"success":false,"entities":[],"count":0,"error":"originPluginId and originEntityId must be provided together"}),
                        ));
                    }
                    if !has_origin
                        && (args.get("lat").and_then(Value::as_f64).is_none()
                            || args.get("lon").and_then(Value::as_f64).is_none())
                    {
                        return Ok(text_result(
                            id,
                            json!({"success":false,"entities":[],"count":0,"error":"A center is required: provide lat + lon or originPluginId + originEntityId"}),
                        ));
                    }
                    let (center_lat, center_lon, origin_label) = if has_origin {
                        let plugin_id = origin_plugin.unwrap_or_default();
                        let entity_id = origin_entity.unwrap_or_default();
                        let found = state
                            .store
                            .layer_entities(plugin_id)
                            .into_iter()
                            .find(|entity| entity.id == entity_id);
                        let Some(origin) = found else {
                            return Ok(text_result(
                                id,
                                json!({"success":false,"entities":[],"count":0,"emptyReason":"origin_entity_not_found"}),
                            ));
                        };
                        (
                            origin.latitude,
                            origin.longitude,
                            Some(origin.label.clone()),
                        )
                    } else {
                        (
                            args.get("lat").and_then(Value::as_f64).unwrap_or(0.0),
                            args.get("lon").and_then(Value::as_f64).unwrap_or(0.0),
                            None,
                        )
                    };
                    let radius_km = args
                        .get("radiusKm")
                        .and_then(Value::as_f64)
                        .unwrap_or(50.0)
                        .clamp(0.001, 1000.0);
                    let limit = args
                        .get("limit")
                        .and_then(Value::as_u64)
                        .unwrap_or(20)
                        .clamp(1, 100) as usize;
                    let target_ids: Vec<String> =
                        match args.get("targetPluginIds").and_then(Value::as_array) {
                            Some(list) if !list.is_empty() => {
                                let mut seen = std::collections::HashSet::new();
                                list.iter()
                                    .filter_map(Value::as_str)
                                    .filter(|id| seen.insert((*id).to_owned()))
                                    .map(str::to_owned)
                                    .collect()
                            }
                            _ => state
                                .manifests
                                .iter()
                                .filter(|manifest| state.store.has_layer(&manifest.id))
                                .map(|manifest| manifest.id.clone())
                                .collect(),
                        };
                    let inline_filters = match parse_inline_filters(&args) {
                        Ok(filters) => filters,
                        Err(error) => return Ok(text_result(id, json!({"error":error}))),
                    };
                    let bbox = radius_bbox(center_lat, center_lon, radius_km);
                    let entity_centered = has_origin;
                    let mut found: Vec<(f64, wwv_core::GeoEntity)> = Vec::new();
                    for plugin_id in &target_ids {
                        for candidate in state
                            .store
                            .region(bbox, Some(plugin_id))
                            .into_iter()
                            .take(200)
                        {
                            if entity_centered
                                && candidate.plugin_id == origin_plugin.unwrap_or_default()
                                && candidate.id == origin_entity.unwrap_or_default()
                            {
                                continue;
                            }
                            if !entity_matches_inline_filters(&candidate, &inline_filters) {
                                continue;
                            }
                            let dlat = (candidate.latitude - center_lat).to_radians();
                            let dlon = (candidate.longitude - center_lon).to_radians();
                            let a = (dlat / 2.0).sin().powi(2)
                                + center_lat.to_radians().cos()
                                    * candidate.latitude.to_radians().cos()
                                    * (dlon / 2.0).sin().powi(2);
                            let distance = 2.0 * 6371.0 * a.min(1.0).sqrt().asin();
                            if distance > radius_km {
                                continue;
                            }
                            found.push((distance, candidate));
                        }
                    }
                    found.sort_by(|a, b| a.0.total_cmp(&b.0));
                    let rows = found
                        .into_iter()
                        .take(limit)
                        .map(|(distance, entity)| {
                            let mut row = search_result(&entity);
                            row["distanceKm"] = json!(distance);
                            row
                        })
                        .collect::<Vec<_>>();
                    let mut center = json!({"latitude":center_lat,"longitude":center_lon});
                    if entity_centered {
                        center["originPluginId"] = json!(origin_plugin.unwrap_or_default());
                        center["originEntityId"] = json!(origin_entity.unwrap_or_default());
                        if let Some(label) = origin_label {
                            center["originLabel"] = json!(label);
                        }
                    }
                    Ok(text_result(
                        id,
                        json!({"success":true,"center":center,"radiusKm":radius_km,"count":rows.len(),"entities":rows}),
                    ))
                }
                "get_globe_context" => {
                    let mut sessions = state.active_sessions(&user_id).await;
                    sessions.sort_by(|a, b| b.1.cmp(&a.1));
                    let session_count = sessions.len();
                    let empty_payload = |plugins: Value| json!({"sessionCount":0,"camera":null,"layers":{},"filters":{"note":"No active session -- filter values are not server-tracked."},"plugins":plugins});
                    let plugins = Value::Array(
                        state
                            .manifests
                            .iter()
                            .filter(|manifest| state.store.has_layer(&manifest.id))
                            .map(|manifest| json!({"pluginId":manifest.id,"name":manifest.name}))
                            .collect(),
                    );
                    let Some((active_session, _)) = sessions.first().cloned() else {
                        return Ok(text_result(id, empty_payload(plugins)));
                    };
                    let globe_state = state.read_globe_state(&user_id, &active_session).await;
                    let catalog = state.read_session_catalog(&user_id, &active_session).await;
                    let camera = globe_state
                        .as_ref()
                        .and_then(|snap| snap.get("viewport"))
                        .map(|viewport| {
                            json!({"lat":viewport.get("lat"),"lon":viewport.get("lon"),"altitude":viewport.get("altitude"),"heading":viewport.get("heading"),"pitch":viewport.get("pitch")})
                        });
                    let layers = globe_state
                        .as_ref()
                        .and_then(|snap| snap.get("layers").cloned())
                        .unwrap_or_else(|| json!({}));
                    let definitions = catalog
                        .as_ref()
                        .and_then(|cat| cat.get("filterDefinitions").cloned())
                        .unwrap_or_else(|| json!({}));
                    let filters = json!({"note":"Applied filter VALUES are not server-tracked. Only filter definitions (fields/types) are available here.","definitions":definitions});
                    Ok(text_result(
                        id,
                        json!({"sessionCount":session_count,"camera":camera,"layers":layers,"filters":filters,"plugins":plugins}),
                    ))
                }
                "get_regional_analytics" => {
                    let vals = ["north", "south", "east", "west"]
                        .map(|k| args.get(k).and_then(Value::as_f64));
                    let (Some(north), Some(south), Some(east), Some(west)) =
                        (vals[0], vals[1], vals[2], vals[3])
                    else {
                        return Ok(text_result(
                            id,
                            json!({"success":false,"error":"Invalid bounding box: north/south/east/west must all be valid numbers"}),
                        ));
                    };
                    if north < south {
                        return Ok(text_result(
                            id,
                            json!({"success":false,"error":"Invalid bounding box: north latitude must be greater than or equal to south latitude"}),
                        ));
                    }
                    let is_antimeridian = east < west;
                    let group_by = args.get("groupBy").and_then(Value::as_str);
                    let cluster_resolution = args
                        .get("clusterResolution")
                        .and_then(Value::as_f64)
                        .unwrap_or(4.0)
                        .clamp(1.0, 10.0) as usize;
                    let top_n = args
                        .get("topN")
                        .and_then(Value::as_u64)
                        .unwrap_or(10)
                        .clamp(1, 50) as usize;
                    let single = args.get("pluginId").and_then(Value::as_str);
                    let multi: Vec<String> = args
                        .get("pluginIds")
                        .and_then(Value::as_array)
                        .map(|list| {
                            list.iter()
                                .filter_map(Value::as_str)
                                .map(str::to_owned)
                                .collect()
                        })
                        .unwrap_or_default();
                    let target_plugins: Vec<String> = if let Some(single) = single {
                        vec![single.to_owned()]
                    } else if !multi.is_empty() {
                        multi
                    } else {
                        state
                            .manifests
                            .iter()
                            .map(|manifest| manifest.id.clone())
                            .collect()
                    };
                    let mut matched: Vec<wwv_core::GeoEntity> = Vec::new();
                    let mut by_plugin: std::collections::BTreeMap<String, usize> =
                        Default::default();
                    let mut any_streaming = false;
                    for plugin_id in &target_plugins {
                        if !state.store.has_layer(plugin_id) {
                            continue;
                        }
                        any_streaming = true;
                        for entity in state.store.layer_entities(plugin_id) {
                            if entity.latitude < south || entity.latitude > north {
                                continue;
                            }
                            let in_lon = if is_antimeridian {
                                entity.longitude >= west || entity.longitude <= east
                            } else {
                                entity.longitude >= west && entity.longitude <= east
                            };
                            if in_lon {
                                *by_plugin.entry(entity.plugin_id.clone()).or_default() += 1;
                                matched.push(entity);
                            }
                        }
                    }
                    let bounds = json!({"north":north,"south":south,"east":east,"west":west});
                    if !any_streaming {
                        return Ok(text_result(
                            id,
                            json!({"success":true,"totalCount":0,"byPlugin":{},"clusters":[],"bounds":bounds,"emptyReason":"plugin_not_streaming"}),
                        ));
                    }
                    if matched.is_empty() {
                        return Ok(text_result(
                            id,
                            json!({"success":true,"totalCount":0,"byPlugin":{},"clusters":[],"bounds":bounds,"emptyReason":"no_data_matches"}),
                        ));
                    }
                    let breakdown = group_by.map(|group_by| {
                        let mut counts: std::collections::HashMap<String, usize> =
                            Default::default();
                        for entity in &matched {
                            let value: Option<String> =
                                if group_by == "plugin" || group_by == "pluginId" {
                                    Some(entity.plugin_id.clone())
                                } else if let Some(v) = entity.properties.get(group_by) {
                                    Some(match v {
                                        Value::String(t) => t.clone(),
                                        other => other.to_string(),
                                    })
                                } else {
                                    None
                                };
                            let key = value
                                .map(|v| v.trim().to_owned())
                                .filter(|v| !v.is_empty())
                                .unwrap_or_else(|| "unknown".to_owned());
                            *counts.entry(key).or_default() += 1;
                        }
                        let mut sorted: Vec<(String, usize)> = counts.into_iter().collect();
                        sorted.sort_by(|a, b| b.1.cmp(&a.1));
                        let mut breakdown = serde_json::Map::new();
                        if sorted.len() > top_n {
                            let other: usize = sorted[top_n..].iter().map(|(_, c)| c).sum();
                            for (key, count) in sorted.iter().take(top_n) {
                                breakdown.insert(key.clone(), json!(count));
                            }
                            if other > 0 {
                                breakdown.insert(
                                    "other".to_owned(),
                                    json!(
                                        breakdown.get("other").and_then(Value::as_u64).unwrap_or(0)
                                            + other as u64
                                    ),
                                );
                            }
                        } else {
                            for (key, count) in sorted {
                                breakdown.insert(key, json!(count));
                            }
                        }
                        Value::Object(breakdown)
                    });
                    let res = cluster_resolution;
                    let lat_span = north - south;
                    let lon_span = if is_antimeridian {
                        360.0 - (west - east)
                    } else {
                        east - west
                    };
                    let lat_step = if lat_span > 0.0 {
                        lat_span / res as f64
                    } else {
                        1.0
                    };
                    let lon_step = if lon_span > 0.0 {
                        lon_span / res as f64
                    } else {
                        1.0
                    };
                    let normalize_lon = |lon: f64| {
                        let mut l = (lon + 180.0).rem_euclid(360.0) - 180.0;
                        if l == -180.0 && lon > 0.0 {
                            l = 180.0;
                        }
                        l
                    };
                    let mut cells: std::collections::HashMap<
                        (usize, usize),
                        (
                            Vec<f64>,
                            Vec<f64>,
                            std::collections::BTreeMap<String, usize>,
                        ),
                    > = Default::default();
                    for entity in &matched {
                        let r = (((entity.latitude - south) / lat_step).floor() as isize)
                            .clamp(0, res as isize - 1) as usize;
                        let mut lon_offset = entity.longitude - west;
                        if is_antimeridian && lon_offset < 0.0 {
                            lon_offset += 360.0;
                        }
                        let c = ((lon_offset / lon_step).floor() as isize)
                            .clamp(0, res as isize - 1) as usize;
                        let entry = cells.entry((r, c)).or_default();
                        entry.0.push(entity.latitude);
                        entry.1.push(entity.longitude);
                        *entry.2.entry(entity.plugin_id.clone()).or_default() += 1;
                    }
                    let round4 = |v: f64| (v * 10000.0).round() / 10000.0;
                    let mut clusters = Vec::new();
                    for ((r, c), (lats, lons, cell_plugins)) in cells {
                        let cell_south = south + r as f64 * lat_step;
                        let cell_north = north.min(cell_south + lat_step);
                        let cell_west = normalize_lon(west + c as f64 * lon_step);
                        let cell_east = normalize_lon(west + (c + 1) as f64 * lon_step);
                        let count = lats.len();
                        let avg_lat = lats.iter().sum::<f64>() / count as f64;
                        let avg_lon = lons.iter().sum::<f64>() / count as f64;
                        clusters.push(json!({
                            "cellId": format!("grid-{r}:{c}"),
                            "center": {"lat": round4(avg_lat), "lon": round4(avg_lon)},
                            "bounds": {"north": round4(cell_north), "south": round4(cell_south), "east": round4(cell_east), "west": round4(cell_west)},
                            "count": count,
                            "byPlugin": cell_plugins,
                        }));
                    }
                    clusters.sort_by(|a, b| {
                        b.get("count")
                            .and_then(Value::as_u64)
                            .cmp(&a.get("count").and_then(Value::as_u64))
                    });
                    let mut result = json!({"success":true,"totalCount":matched.len(),"byPlugin":by_plugin,"clusters":clusters,"bounds":bounds});
                    if let Some(breakdown) = breakdown {
                        result["breakdown"] = breakdown;
                    }
                    Ok(text_result(id, result))
                }
                "list_favorites" => {
                    let Some(db) = state.database.as_ref() else {
                        return Ok(text_result(id, json!("list_favorites failed")));
                    };
                    let Ok(favorites) =
                        wwv_persistence::list_favorites(db.pool(), &user_id, None).await
                    else {
                        return Ok(text_result(id, json!("list_favorites failed")));
                    };
                    if favorites.is_empty() {
                        return Ok(text_result(
                            id,
                            json!(serde_json::to_string(&Vec::<Value>::new())
                                .unwrap_or_else(|_| "[]".into())),
                        ));
                    }
                    let has_session = !state.active_sessions(&user_id).await.is_empty();
                    let results = favorites
                        .iter()
                        .map(|fav| {
                            let live = has_session
                                && state
                                    .store
                                    .layer_entities(&fav.plugin_id)
                                    .into_iter()
                                    .any(|entity| entity.id == fav.entity_id);
                            let mut value = serde_json::to_value(fav).unwrap_or_else(|_| json!({}));
                            value["status"] = json!(if live { "live" } else { "stale" });
                            value
                        })
                        .collect::<Vec<_>>();
                    Ok(text_result(
                        id,
                        json!(serde_json::to_string(&results).unwrap_or_else(|_| "[]".into())),
                    ))
                }
                "save_favorite" => {
                    let (Some(entity_id), Some(plugin_id)) = (
                        args.get("entityId").and_then(Value::as_str),
                        args.get("pluginId").and_then(Value::as_str),
                    ) else {
                        return Ok(text_result(id, json!("save_favorite failed")));
                    };
                    let Some(db) = state.database.as_ref() else {
                        return Ok(text_result(id, json!("save_favorite failed")));
                    };
                    let existing = wwv_persistence::list_favorites(db.pool(), &user_id, None)
                        .await
                        .unwrap_or_default();
                    if !existing.iter().any(|fav| fav.entity_id == entity_id)
                        && existing.len() >= 500
                    {
                        return Ok(text_result(id, json!("favorite limit of 500 reached")));
                    }
                    let label = args
                        .get("name")
                        .and_then(Value::as_str)
                        .unwrap_or(entity_id);
                    match wwv_persistence::upsert_favorite(
                        db.pool(),
                        &user_id,
                        None,
                        entity_id,
                        plugin_id,
                        label,
                        plugin_id,
                        None,
                    )
                    .await
                    {
                        Ok(_) => Ok(text_result(id, json!(format!("Saved favorite: {label}")))),
                        Err(_) => Ok(text_result(id, json!("save_favorite failed"))),
                    }
                }
                "update_favorite" => {
                    let name = args.get("name").and_then(Value::as_str);
                    let notes = args.get("notes").and_then(Value::as_str);
                    if name.is_none() && notes.is_none() {
                        return Ok(text_result(id, json!("update_favorite: nothing to update")));
                    }
                    let Some(favorite_id) = args.get("favoriteId").and_then(Value::as_str) else {
                        return Ok(text_result(id, json!("update_favorite failed")));
                    };
                    let Some(db) = state.database.as_ref() else {
                        return Ok(text_result(id, json!("update_favorite failed")));
                    };
                    match wwv_persistence::update_favorite(
                        db.pool(),
                        &user_id,
                        favorite_id,
                        name,
                        notes,
                    )
                    .await
                    {
                        Ok(Some(updated)) => Ok(text_result(
                            id,
                            json!(format!("Updated favorite: {}", updated.label)),
                        )),
                        Ok(None) => Ok(text_result(
                            id,
                            json!("update_favorite: favorite not found"),
                        )),
                        Err(_) => Ok(text_result(id, json!("update_favorite failed"))),
                    }
                }
                "remove_favorite" => {
                    let Some(entity_id) = args.get("entityId").and_then(Value::as_str) else {
                        return Ok(text_result(id, json!("remove_favorite failed")));
                    };
                    let Some(db) = state.database.as_ref() else {
                        return Ok(text_result(id, json!("remove_favorite failed")));
                    };
                    match wwv_persistence::delete_favorite(db.pool(), &user_id, entity_id).await {
                        Ok(rows) if rows > 0 => Ok(text_result(
                            id,
                            json!(format!("Removed favorite: {entity_id}")),
                        )),
                        _ => Ok(text_result(id, json!("remove_favorite failed"))),
                    }
                }

                "list_available_plugins" => {
                    let entities = state.store.all_entities();
                    let mut plugins = Vec::new();
                    for manifest in state.manifests.iter() {
                        let plugin_entities = entities
                            .iter()
                            .filter(|entity| entity.plugin_id == manifest.id)
                            .collect::<Vec<_>>();
                        if plugin_entities.is_empty() {
                            continue;
                        }
                        let mut seen_keys = std::collections::HashSet::new();
                        let mut entity_types = Vec::new();
                        for entity in plugin_entities.iter().take(50) {
                            for key in entity.properties.keys() {
                                if seen_keys.insert(key.clone()) {
                                    entity_types.push(key.clone());
                                }
                            }
                        }
                        plugins.push(json!({"pluginId":manifest.id,"pluginName":manifest.id,"entityCount":plugin_entities.len(),"entityTypes":entity_types,"source":"engine"}));
                    }
                    if plugins.is_empty() {
                        Ok(text_result(
                            id,
                            json!({"plugins":[],"reason":"no_active_plugins"}),
                        ))
                    } else {
                        Ok(text_result(id, json!({"plugins":plugins})))
                    }
                }
                _ => {
                    if name.contains("__") {
                        let static_tools = static_plugin_tools(&state).await;
                        let known = static_tools
                            .iter()
                            .filter_map(|tool| tool.get("name").and_then(Value::as_str))
                            .any(|declared| declared == name);
                        if known {
                            let active = active_catalog(&state, &user_id)
                                .await
                                .and_then(|(_, catalog)| {
                                    catalog.get("tools").and_then(Value::as_array).cloned()
                                })
                                .is_some_and(|tools| {
                                    tools.iter().any(|entry| {
                                        entry.get("namespacedName").and_then(Value::as_str)
                                            == Some(name)
                                    })
                                });
                            if !active {
                                let plugin_id = static_tools
                                    .iter()
                                    .find(|tool| {
                                        tool.get("name").and_then(Value::as_str) == Some(name)
                                    })
                                    .and_then(|tool| {
                                        tool.get("pluginId")
                                            .and_then(Value::as_str)
                                            .map(str::to_owned)
                                    })
                                    .unwrap_or_else(|| {
                                        name.split_once("__")
                                            .map(|(prefix, _)| prefix.to_owned())
                                            .unwrap_or_default()
                                    });
                                return Ok(text_result_error(
                                    id,
                                    json!({"error":"Plugin not active in session","reason":"no_active_session","pluginId":plugin_id,"tool":name}),
                                ));
                            }
                        }
                    }
                    let Some((session_id, catalog)) = active_catalog(&state, &user_id).await else {
                        return Ok(rpc_error(id, -32602, &format!("Tool {name} not found")));
                    };
                    let declared =
                        catalog
                            .get("tools")
                            .and_then(Value::as_array)
                            .is_some_and(|tools| {
                                tools.iter().any(|entry| {
                                    entry.get("namespacedName").and_then(Value::as_str)
                                        == Some(name)
                                        || entry.get("name").and_then(Value::as_str) == Some(name)
                                })
                            });
                    if !declared {
                        return Ok(rpc_error(id, -32602, &format!("Tool {name} not found")));
                    }
                    if let Some(tool_entry) = catalog
                        .get("tools")
                        .and_then(Value::as_array)
                        .and_then(|tools| {
                            tools.iter().find(|entry| {
                                entry.get("namespacedName").and_then(Value::as_str) == Some(name)
                                    || entry.get("name").and_then(Value::as_str) == Some(name)
                            })
                        })
                    {
                        let schema = tool_entry
                            .get("inputSchema")
                            .cloned()
                            .unwrap_or_else(|| json!({"type":"object"}));
                        let errors = validate_tool_args(&args, &schema);
                        if !errors.is_empty() {
                            return Ok(text_result_error(
                                id,
                                json!({"error":format!("Validation failed: {}",errors.join("; ")),"errors":errors}),
                            ));
                        }
                    }
                    let invocation = json!({
                        "requestId": uuid::Uuid::new_v4().to_string(),
                        "tool": name,
                        "args": args,
                    });
                    if serde_json::to_string(&invocation)
                        .map(|value| value.len() > 64 * 1024)
                        .unwrap_or(true)
                    {
                        return Ok(text_result_error(
                            id,
                            json!({"error":"Failed to enqueue tool invocation: args payload too large"}),
                        ));
                    }
                    let request_id = invocation
                        .get("requestId")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_owned();
                    state
                        .enqueue_tool_invocation(&user_id, &session_id, invocation)
                        .await;
                    if let Some(result) = state
                        .wait_tool_result(
                            &user_id,
                            &session_id,
                            &request_id,
                            std::time::Duration::from_secs(10),
                        )
                        .await
                    {
                        let text = match &result {
                            Value::String(text) => text.clone(),
                            other => other.to_string(),
                        };
                        return Ok(text_result_str(id, &text));
                    }
                    return Ok(text_result_error(
                        id,
                        json!({"error":"Plugin tool timed out: no response from the browser before the deadline.","timedOut":true,"tool":name}),
                    ));
                }
            }
        }
        _ => Ok(rpc_error(id, -32601, "Method not found")),
    }
}

pub fn mcp_router() -> Router<AppState> {
    Router::new()
        .route(
            "/api/mcp",
            get(mcp_get).post(mcp_post).delete(mcp_delete).route_layer(
                axum::middleware::from_fn_with_state(mcp_limiter(), enforce_rate_limit),
            ),
        )
        .layer(SetResponseHeaderLayer::overriding(
            header::CONNECTION,
            HeaderValue::from_static("keep-alive"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            header::CACHE_CONTROL,
            HeaderValue::from_static("no-cache, no-transform"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            header::HeaderName::from_static("x-accel-buffering"),
            HeaderValue::from_static("no"),
        ))
}
