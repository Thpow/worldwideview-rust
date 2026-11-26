use crate::cross_service::{unauthorized, verify_cross_service_request};
use crate::state::AppState;
use axum::body::Bytes;
use axum::extract::{OriginalUri, State};
use axum::http::{HeaderMap, Method};
use axum::response::Json;
use axum::routing::get;
use axum::Router;
use serde_json::{json, Value};

async fn service_ping(
    State(state): State<AppState>,
    method: Method,
    OriginalUri(uri): OriginalUri,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Json<Value>, (axum::http::StatusCode, Json<Value>)> {
    verify_cross_service_request(&state, &method, uri.path(), &headers, &body)
        .await
        .map_err(|_| unauthorized())?;
    Ok(Json(json!({
        "status":"ok",
        "service":"globe",
        "timestamp":chrono::Utc::now().timestamp_millis(),
    })))
}

pub fn service_router() -> Router<AppState> {
    Router::new().route("/api/service/ping", get(service_ping))
}
