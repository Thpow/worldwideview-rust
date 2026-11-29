use crate::rate_limit::{enforce_rate_limit, feedback_limiter};
use crate::state::AppState;
use axum::extract::State;
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::Json;
use axum::routing::post;
use axum::Router;
use serde_json::{json, Value};

const MAX_BODY_BYTES: u64 = 100_000;
const ALLOWED_TYPES: [&str; 4] = [
    "Bug Report",
    "Feature Request",
    "Auth and Billing",
    "General Feedback",
];

fn error(status: StatusCode, message: &str) -> (StatusCode, Json<Value>) {
    (status, Json(json!({"error":message})))
}

async fn submit_feedback(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    // demo-gate: allow — public-by-design anonymous feedback submission. Demo
    // users must be able to report issues; the route validates type/description/
    // body size, rate-limits, and writes ONLY to the configured webhook — no DB,
    // no platform state mutation.
    if headers
        .get(header::CONTENT_LENGTH)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.parse::<u64>().ok())
        .is_some_and(|length| length > MAX_BODY_BYTES)
    {
        return Err(error(
            StatusCode::PAYLOAD_TOO_LARGE,
            "Request body too large",
        ));
    }
    let feedback_type = body.get("type").and_then(Value::as_str).unwrap_or_default();
    if !ALLOWED_TYPES.contains(&feedback_type) {
        return Err(error(StatusCode::BAD_REQUEST, "Invalid feedback type"));
    }
    let description = body
        .get("description")
        .and_then(Value::as_str)
        .unwrap_or_default();
    if description.len() < 10 {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "Description must be at least 10 characters",
        ));
    }
    let Some(webhook) = std::env::var("FEEDBACK_WEBHOOK_URL").ok() else {
        return Err(error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Server configuration error",
        ));
    };
    let upstream = state
        .http_client
        .post(webhook)
        .json(&body)
        .send()
        .await
        .map_err(|_| error(StatusCode::BAD_GATEWAY, "Failed to submit feedback"))?;
    if !upstream.status().is_success() {
        return Err(error(StatusCode::BAD_GATEWAY, "Failed to submit feedback"));
    }
    Ok(Json(json!({"success":true})))
}

pub fn feedback_router() -> Router<AppState> {
    Router::new().route(
        "/api/feedback",
        post(submit_feedback).route_layer(axum::middleware::from_fn_with_state(
            feedback_limiter(),
            enforce_rate_limit,
        )),
    )
}
