use crate::state::AppState;
use axum::body::Bytes;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::Json;
use axum::routing::post;
use axum::Router;
use serde_json::{json, Value};

fn error(status: StatusCode, message: &str) -> (StatusCode, Json<Value>) {
    (status, Json(json!({"status":"error","message":message})))
}

async fn glitchtip_tunnel(
    State(state): State<AppState>,
    body: Bytes,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    // demo-gate: allow — public-by-design client-side error-reporting relay
    // (Sentry tunnel pattern). Keeps the GlitchTip DSN/secret server-side,
    // requires GLITCHTIP_* env config (500 otherwise), and mutates no DB or
    // platform state.
    let (Ok(server_url), Ok(project_id), Ok(secret_key)) = (
        std::env::var("GLITCHTIP_SERVER_URL"),
        std::env::var("GLITCHTIP_PROJECT_ID"),
        std::env::var("GLITCHTIP_SECRET_KEY"),
    ) else {
        return Err(error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "GlitchTip tunnel configuration missing",
        ));
    };
    let url = format!(
        "{server_url}/api/{project_id}/envelope/?sentry_version=7&sentry_key={secret_key}&sentry_client=sentry.javascript.nextjs"
    );
    let upstream = state
        .http_client
        .post(url)
        .header("content-type", "text/plain;charset=UTF-8")
        .header("accept", "*/*")
        .body(body)
        .send()
        .await
        .map_err(|_| error(StatusCode::INTERNAL_SERVER_ERROR, "Tunnel relay failed"))?;
    if !upstream.status().is_success() {
        let status =
            StatusCode::from_u16(upstream.status().as_u16()).unwrap_or(StatusCode::BAD_GATEWAY);
        return Err(error(status, "GlitchTip rejected payload"));
    }
    Ok(Json(json!({"status":"ok"})))
}

pub fn system_router() -> Router<AppState> {
    Router::new().route("/api/glitchtip-tunnel", post(glitchtip_tunnel))
}
