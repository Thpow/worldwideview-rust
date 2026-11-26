use crate::alert_routes::alert_router;
use crate::auth_routes::{auth_router, authenticate_request};
use crate::camera_routes::camera_router;
use crate::dev_routes::dev_router;
use crate::marketplace_routes::marketplace_router;
use crate::mcp_routes::mcp_router;
use crate::proxy::{earthquake_feed, iss_position, iss_positions, iss_tle};
use crate::public_data_routes::public_data_router;
use crate::state::AppState;
use crate::user_routes::user_router;
use crate::ws::stream_events;
use axum::extract::{Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::Json;
use axum::routing::{get, post};
use axum::Router;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tower_http::services::ServeDir;
use tower_http::trace::TraceLayer;
use wwv_core::{BoundingBox, EntitySummary, GeoEntity, PluginManifest};

pub fn router(state: AppState) -> Router {
    Router::new()
        .merge(auth_router())
        .merge(user_router())
        .merge(alert_router())
        .merge(marketplace_router())
        .merge(public_data_router())
        .merge(camera_router())
        .merge(dev_router())
        .merge(mcp_router())
        .merge(
            Router::new()
                .route("/api/health", get(health))
                .route("/api/health/readiness", get(readiness))
                .route("/api/layers", get(layers))
                .route("/api/plugins/manifests", get(layers))
                .route("/api/entities/summary", get(entity_summary))
                .route("/api/v1/entities/search", get(search_entities))
                .route("/api/v1/entities/region", get(region_entities))
                .route("/api/earthquake", get(earthquake_feed))
                .route("/api/iss", get(iss_position))
                .route("/api/iss/positions", get(iss_positions))
                .route("/api/iss/tle", get(iss_tle))
                .route("/api/globe/state", get(globe_state).post(write_globe_state))
                .route(
                    "/api/globe/commands",
                    get(drain_commands).post(submit_command),
                )
                .route("/api/mcp/catalog", get(mcp_catalog))
                .route("/api/mcp/invocations", post(mcp_invoke))
                .route("/api/stream", get(stream_events))
                .route("/api/globe/commands/stream", get(stream_events))
                .fallback_service(ServeDir::new("web"))
                .layer(TraceLayer::new_for_http()),
        )
        .with_state(state)
}

#[derive(Debug, Serialize)]
struct HealthResponse {
    status: &'static str,
    version: &'static str,
    timestamp: DateTime<Utc>,
}

async fn health() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok",
        version: env!("CARGO_PKG_VERSION"),
        timestamp: Utc::now(),
    })
}

async fn readiness(State(state): State<AppState>) -> Json<Value> {
    Json(json!({
        "status": "ready",
        "uptimeSeconds": state.started_at.elapsed().as_secs(),
        "entities": state.store.summary(),
    }))
}

async fn layers(State(state): State<AppState>) -> Json<Vec<PluginManifest>> {
    Json(state.manifests.as_ref().clone())
}

async fn entity_summary(State(state): State<AppState>) -> Json<EntitySummary> {
    Json(state.store.summary())
}

#[derive(Debug, Serialize)]
struct EntitySearchResult {
    id: String,
    #[serde(rename = "pluginId")]
    plugin_id: String,
    name: String,
    latitude: f64,
    longitude: f64,
}

impl From<&GeoEntity> for EntitySearchResult {
    fn from(entity: &GeoEntity) -> Self {
        Self {
            id: entity.id.clone(),
            plugin_id: entity.plugin_id.clone(),
            name: entity.label.clone().unwrap_or_else(|| entity.id.clone()),
            latitude: entity.latitude,
            longitude: entity.longitude,
        }
    }
}

fn api_error(status: StatusCode, message: &str) -> (StatusCode, Json<Value>) {
    (status, Json(json!({ "error": message })))
}

fn parse_int_prefix(raw: &str) -> Option<i64> {
    let trimmed = raw.trim_start();
    let mut end = 0;
    for (index, c) in trimmed.char_indices() {
        let valid = c.is_ascii_digit() || (index == 0 && matches!(c, '-' | '+'));
        if !valid {
            break;
        }
        end = index + c.len_utf8();
    }
    let prefix = &trimmed[..end];
    if prefix.is_empty() || prefix == "-" || prefix == "+" {
        None
    } else {
        prefix.parse().ok()
    }
}

fn parse_float_prefix(raw: &str) -> Option<f64> {
    let trimmed = raw.trim_start();
    let mut result = None;
    for (index, _) in trimmed.char_indices().skip(1) {
        if let Ok(value) = trimmed[..index].parse::<f64>() {
            result = Some(value);
        }
    }
    if let Ok(value) = trimmed.parse::<f64>() {
        result = Some(value);
    }
    result.filter(|value| value.is_finite())
}

#[derive(Debug, Deserialize)]
struct SearchQuery {
    q: Option<String>,
    #[serde(rename = "pluginId")]
    plugin_id: Option<String>,
    limit: Option<String>,
}

async fn search_entities(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<SearchQuery>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    if state.demo_mode {
        return Err(api_error(StatusCode::FORBIDDEN, "Demo mode"));
    }
    if authenticate_request(&state, &headers).await.is_none() {
        return Err(api_error(StatusCode::UNAUTHORIZED, "Unauthorized"));
    }
    let Some(q) = query.q.filter(|q| !q.trim().is_empty()) else {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "Missing query parameter: q",
        ));
    };
    let parsed_limit = query
        .limit
        .as_deref()
        .and_then(parse_int_prefix)
        .unwrap_or(20);
    let limit = parsed_limit.clamp(1, 100) as usize;
    let plugin_id = query.plugin_id.as_deref();

    if let Some(plugin_id) = plugin_id {
        if !state.store.has_layer(plugin_id) {
            return Ok(Json(json!({
                "entities": [],
                "count": 0,
                "query": q,
                "pluginId": plugin_id,
                "emptyReason": "plugin_not_streaming",
            })));
        }
    }

    let matches = state
        .store
        .search(&q, plugin_id)
        .iter()
        .take(limit)
        .map(EntitySearchResult::from)
        .collect::<Vec<_>>();
    let mut response = json!({
        "entities": matches,
        "count": matches.len(),
        "query": q,
    });
    if let Some(plugin_id) = plugin_id {
        response["pluginId"] = json!(plugin_id);
    }
    if matches.is_empty() {
        let empty_reason = if state.store.summary().total_entities == 0 {
            "plugin_not_streaming"
        } else {
            "no_data_matches"
        };
        response["emptyReason"] = json!(empty_reason);
    }
    Ok(Json(response))
}

#[derive(Debug, Deserialize)]
struct RegionQuery {
    north: Option<String>,
    south: Option<String>,
    east: Option<String>,
    west: Option<String>,
    #[serde(rename = "pluginId")]
    plugin_id: Option<String>,
    limit: Option<String>,
}

async fn region_entities(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<RegionQuery>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    if state.demo_mode {
        return Err(api_error(StatusCode::FORBIDDEN, "Demo mode"));
    }
    if authenticate_request(&state, &headers).await.is_none() {
        return Err(api_error(StatusCode::UNAUTHORIZED, "Unauthorized"));
    }
    let values = [&query.north, &query.south, &query.east, &query.west]
        .into_iter()
        .map(|value| value.as_deref().and_then(parse_float_prefix))
        .collect::<Vec<_>>();
    let (Some(north), Some(south), Some(east), Some(west)) =
        (values[0], values[1], values[2], values[3])
    else {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "Missing or invalid bounding box parameters (north, south, east, west)",
        ));
    };
    if !(-90.0..=90.0).contains(&north) || !(-90.0..=90.0).contains(&south) {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "north and south must be within [-90, 90]",
        ));
    }
    if !(-180.0..=180.0).contains(&east) || !(-180.0..=180.0).contains(&west) {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "east and west must be within [-180, 180]",
        ));
    }

    let plugin_id = query.plugin_id.as_deref();
    if let Some(plugin_id) = plugin_id {
        if !state.store.has_layer(plugin_id) {
            return Ok(Json(json!({
                "entities": [],
                "count": 0,
                "bounds": {"north": north, "south": south, "east": east, "west": west},
                "emptyReason": "plugin_not_streaming",
            })));
        }
    }

    let parsed_limit = query
        .limit
        .as_deref()
        .and_then(parse_int_prefix)
        .unwrap_or(100);
    let limit = parsed_limit.clamp(1, 1000) as usize;
    let bbox = BoundingBox {
        min_latitude: south,
        min_longitude: west,
        max_latitude: north,
        max_longitude: east,
    };
    let all_matched = state
        .store
        .region(bbox, plugin_id)
        .iter()
        .map(EntitySearchResult::from)
        .collect::<Vec<_>>();
    let total_matched = all_matched.len();
    let truncated = total_matched > limit;
    let entities = all_matched.into_iter().take(limit).collect::<Vec<_>>();

    let mut response = json!({
        "entities": entities,
        "count": entities.len(),
        "bounds": {"north": north, "south": south, "east": east, "west": west},
    });
    if total_matched == 0 {
        let empty_reason = if state.store.summary().total_entities == 0 {
            "plugin_not_streaming"
        } else {
            "no_data_matches"
        };
        response["emptyReason"] = json!(empty_reason);
    }
    if truncated {
        response["totalMatched"] = json!(total_matched);
    }
    Ok(Json(response))
}

async fn globe_state(State(state): State<AppState>) -> Json<Value> {
    let command_count = state.commands.read().expect("command log poisoned").len();
    Json(json!({
        "uptimeSeconds": state.started_at.elapsed().as_secs(),
        "entities": state.store.summary(),
        "layers": state.manifests.iter().map(|manifest| json!({
            "id": manifest.id,
            "name": manifest.name,
            "version": manifest.version,
            "category": manifest.category,
            "trust": manifest.trust,
            "capabilities": manifest.capabilities,
        })).collect::<Vec<_>>(),
        "commandLogSize": command_count,
    }))
}

async fn write_globe_state(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> (StatusCode, Json<Value>) {
    let Some((user_id, _key_id)) = authenticate_request(&state, &headers).await else {
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({"error":"Unauthorized"})),
        );
    };
    let Some(session_id) = body.get("sessionId").and_then(Value::as_str) else {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({"error":"sessionId is required"})),
        );
    };
    if session_id.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({"error":"sessionId is required"})),
        );
    }
    let Some(snapshot) = body.get("snapshot").filter(|value| value.is_object()) else {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({"error":"snapshot is required"})),
        );
    };
    state.write_globe_state(&user_id, session_id, snapshot.clone());
    (StatusCode::OK, Json(json!({"ok":true})))
}

fn valid_session_id(value: &str) -> bool {
    value.len() == 36 && value.chars().all(|ch| ch.is_ascii_hexdigit() || ch == '-')
}

async fn drain_commands(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<std::collections::HashMap<String, String>>,
) -> (StatusCode, Json<Value>) {
    let Some((user_id, _key_id)) = authenticate_request(&state, &headers).await else {
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({"error":"Unauthorized"})),
        );
    };
    let Some(session_id) = query.get("sessionId") else {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({"error":"invalid sessionId"})),
        );
    };
    if !valid_session_id(session_id) {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({"error":"invalid sessionId"})),
        );
    }
    let commands = state.drain_globe_commands(&user_id, session_id);
    (StatusCode::OK, Json(json!({"commands":commands})))
}

fn valid_number(value: Option<&Value>, min: f64, max: f64) -> bool {
    value
        .and_then(Value::as_f64)
        .is_some_and(|number| (min..=max).contains(&number))
}

fn valid_globe_command(command: &Value) -> bool {
    let Some(kind) = command.get("type").and_then(Value::as_str) else {
        return false;
    };
    match kind {
        "flyTo" => {
            valid_number(command.get("lat"), -90.0, 90.0)
                && valid_number(command.get("lng"), -180.0, 180.0)
        }
        "pan" => {
            valid_number(command.get("lat"), -90.0, 90.0)
                && valid_number(command.get("lon"), -180.0, 180.0)
                && command
                    .get("alt")
                    .and_then(Value::as_f64)
                    .is_some_and(|alt| alt > 0.0)
        }
        "toggleLayer" => command
            .get("layerId")
            .and_then(Value::as_str)
            .is_some_and(|id| !id.is_empty() && id.len() <= 64),
        "setTimeline" | "focusEntity" | "clearFilter" => true,
        "setFilter" => {
            command.get("pluginId").and_then(Value::as_str).is_some()
                && command.get("filters").is_some_and(Value::is_object)
        }
        _ => false,
    }
}

async fn submit_command(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(command): Json<Value>,
) -> (StatusCode, Json<Value>) {
    let Some((user_id, _key_id)) = authenticate_request(&state, &headers).await else {
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({"error": "Unauthorized"})),
        );
    };
    if !valid_globe_command(&command) {
        return (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(json!({"error": "invalid globe command"})),
        );
    }
    let Some(session_id) = state.resolve_active_session_id(&user_id) else {
        return (
            StatusCode::CONFLICT,
            Json(json!({"error": "no active globe session to control"})),
        );
    };
    state.enqueue_globe_command(&user_id, &session_id, command);
    (
        StatusCode::ACCEPTED,
        Json(json!({"status": "accepted", "sessionId": session_id})),
    )
}

async fn mcp_catalog() -> Json<Value> {
    Json(json!({
        "server": "worldwideview-rust",
        "protocol": "wwv-mcp-foundation",
        "tools": [
            {
                "name": "globe_get_state",
                "description": "Read layer and entity counts plus uptime",
                "inputSchema": {"type": "object", "properties": {}}
            },
            {
                "name": "entities_search",
                "description": "Search normalized geospatial entities by label or identifier",
                "inputSchema": {"type": "object", "properties": {"q": {"type": "string"}, "layer": {"type": "string"}}}
            },
            {
                "name": "entities_region",
                "description": "Query entities inside a WGS84 bounding box",
                "inputSchema": {"type": "object", "properties": {"min_lat": {"type": "number"}, "min_lon": {"type": "number"}, "max_lat": {"type": "number"}, "max_lon": {"type": "number"}}, "required": ["min_lat", "min_lon", "max_lat", "max_lon"]}
            },
            {
                "name": "globe_fly_to",
                "description": "Queue a browser globe camera movement",
                "inputSchema": {"type": "object", "properties": {"latitude": {"type": "number"}, "longitude": {"type": "number"}, "height_meters": {"type": "number"}}, "required": ["latitude", "longitude"]}
            }
        ]
    }))
}

async fn mcp_invoke(State(state): State<AppState>, Json(body): Json<Value>) -> Json<Value> {
    let tool = body.get("tool").and_then(Value::as_str).unwrap_or_default();
    let arguments = body.get("arguments").cloned().unwrap_or_else(|| json!({}));
    match tool {
        "globe_get_state" => Json(json!({"ok": true, "result": state.store.summary()})),
        "entities_search" => {
            let q = arguments.get("q").and_then(Value::as_str).unwrap_or("");
            let layer = arguments.get("layer").and_then(Value::as_str);
            Json(json!({"ok": true, "result": state.store.search(q, layer)}))
        }
        "entities_region" => {
            let bbox = BoundingBox {
                min_latitude: arguments
                    .get("min_lat")
                    .and_then(Value::as_f64)
                    .unwrap_or(-90.0),
                min_longitude: arguments
                    .get("min_lon")
                    .and_then(Value::as_f64)
                    .unwrap_or(-180.0),
                max_latitude: arguments
                    .get("max_lat")
                    .and_then(Value::as_f64)
                    .unwrap_or(90.0),
                max_longitude: arguments
                    .get("max_lon")
                    .and_then(Value::as_f64)
                    .unwrap_or(180.0),
            };
            Json(json!({"ok": true, "result": state.store.region(bbox, None)}))
        }
        "globe_fly_to" => {
            let latitude = arguments.get("latitude").and_then(Value::as_f64);
            let longitude = arguments.get("longitude").and_then(Value::as_f64);
            match (latitude, longitude) {
                (Some(latitude), Some(longitude)) => {
                    let command = json!({"type":"flyTo","lat":latitude,"lng":longitude,"alt":arguments.get("height_meters").and_then(Value::as_f64)});
                    state.record_command(command);
                    Json(json!({"ok": true, "result": {"queued": true}}))
                }
                _ => Json(json!({"ok": false, "error": "latitude and longitude are required"})),
            }
        }
        _ => Json(json!({"ok": false, "error": format!("unknown tool `{tool}`")})),
    }
}
