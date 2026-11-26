use crate::state::{AppState, GlobeCommand};
use crate::ws::stream_events;
use axum::extract::{Query, State};
use axum::http::StatusCode;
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
        .route("/api/health", get(health))
        .route("/api/health/readiness", get(readiness))
        .route("/api/layers", get(layers))
        .route("/api/plugins/manifests", get(layers))
        .route("/api/entities/summary", get(entity_summary))
        .route("/api/v1/entities/search", get(search_entities))
        .route("/api/v1/entities/region", get(region_entities))
        .route("/api/earthquake", get(earthquakes))
        .route("/api/iss", get(iss))
        .route("/api/iss/positions", get(iss))
        .route("/api/globe/state", get(globe_state))
        .route("/api/globe/commands", post(submit_command))
        .route("/api/mcp/catalog", get(mcp_catalog))
        .route("/api/mcp/invocations", post(mcp_invoke))
        .route("/api/stream", get(stream_events))
        .route("/api/globe/commands/stream", get(stream_events))
        .fallback_service(ServeDir::new("web"))
        .layer(TraceLayer::new_for_http())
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

#[derive(Debug, Deserialize)]
struct SearchQuery {
    q: Option<String>,
    layer: Option<String>,
}

async fn search_entities(
    State(state): State<AppState>,
    Query(query): Query<SearchQuery>,
) -> Json<Vec<GeoEntity>> {
    Json(
        state
            .store
            .search(query.q.as_deref().unwrap_or(""), query.layer.as_deref()),
    )
}

#[derive(Debug, Deserialize)]
struct RegionQuery {
    min_lat: f64,
    min_lon: f64,
    max_lat: f64,
    max_lon: f64,
    layer: Option<String>,
}

async fn region_entities(
    State(state): State<AppState>,
    Query(query): Query<RegionQuery>,
) -> Json<Vec<GeoEntity>> {
    let bbox = BoundingBox {
        min_latitude: query.min_lat,
        min_longitude: query.min_lon,
        max_latitude: query.max_lat,
        max_longitude: query.max_lon,
    };
    Json(state.store.region(bbox, query.layer.as_deref()))
}

async fn earthquakes(State(state): State<AppState>) -> Json<Vec<GeoEntity>> {
    Json(state.store.layer_entities("core.earthquakes"))
}

async fn iss(State(state): State<AppState>) -> Json<Vec<GeoEntity>> {
    Json(state.store.layer_entities("core.iss"))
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

async fn submit_command(
    State(state): State<AppState>,
    Json(command): Json<GlobeCommand>,
) -> (StatusCode, Json<Value>) {
    state.record_command(command);
    (StatusCode::ACCEPTED, Json(json!({"status": "accepted"})))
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
                    if let Ok(position) = wwv_core::GeoPosition::new(latitude, longitude) {
                        state.record_command(GlobeCommand::FlyTo {
                            position,
                            height_meters: arguments.get("height_meters").and_then(Value::as_f64),
                        });
                        Json(json!({"ok": true, "result": {"queued": true}}))
                    } else {
                        Json(json!({"ok": false, "error": "invalid coordinates"}))
                    }
                }
                _ => Json(json!({"ok": false, "error": "latitude and longitude are required"})),
            }
        }
        _ => Json(json!({"ok": false, "error": format!("unknown tool `{tool}`")})),
    }
}
