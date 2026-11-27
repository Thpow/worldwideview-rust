use crate::auth_routes::authenticate_request;
use crate::state::AppState;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::response::Json;
use axum::routing::{get, patch, post};
use axum::Router;
use serde::Deserialize;
use serde_json::{json, Value};
use wwv_broker::ExecutionConfigPatch;

fn unauthorized() -> (StatusCode, Json<Value>) {
    (
        StatusCode::UNAUTHORIZED,
        Json(json!({"error":"authentication_required"})),
    )
}

async fn execution_status(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    if state.database.is_none() {
        return Err((
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({"error":"database_unavailable"})),
        ));
    }
    if authenticate_request(&state, &headers).await.is_none() {
        return Err(unauthorized());
    }
    Ok(Json(json!({
        "config": state.broker_runtime.config(),
        "state": state.broker_runtime.snapshot(),
    })))
}

async fn execution_orders(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    if authenticate_request(&state, &headers).await.is_none() {
        return Err(unauthorized());
    }
    let snapshot = state.broker_runtime.snapshot();
    Ok(Json(
        json!({"count":snapshot.orders.len(),"orders":snapshot.orders}),
    ))
}

async fn execution_audit(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    if authenticate_request(&state, &headers).await.is_none() {
        return Err(unauthorized());
    }
    let snapshot = state.broker_runtime.snapshot();
    Ok(Json(
        json!({"count":snapshot.audit.len(),"events":snapshot.audit}),
    ))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AutonomyPatch {
    enabled: bool,
}

async fn set_autonomy(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<AutonomyPatch>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    if authenticate_request(&state, &headers).await.is_none() {
        return Err(unauthorized());
    }
    state.broker_runtime.set_autonomy_enabled(body.enabled);
    Ok(Json(json!({"status":"ok","autonomyEnabled":body.enabled})))
}

async fn update_execution_config(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(patch): Json<ExecutionConfigPatch>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    if authenticate_request(&state, &headers).await.is_none() {
        return Err(unauthorized());
    }
    let config = state.broker_runtime.update_risk_config(patch);
    Ok(Json(json!({"status":"ok","config":config})))
}

async fn run_execution(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    if authenticate_request(&state, &headers).await.is_none() {
        return Err(unauthorized());
    }
    let snapshot = state
        .ai_intelligence
        .read()
        .expect("ai intelligence poisoned")
        .clone();
    let created = state
        .broker_runtime
        .process_signals(crate::ai::trade_signals(&snapshot))
        .await;
    Ok(Json(
        json!({"status":"ok","created":created.len(),"orders":created}),
    ))
}

pub fn execution_router() -> Router<AppState> {
    Router::new()
        .route("/api/ai/execution/status", get(execution_status))
        .route("/api/ai/execution/orders", get(execution_orders))
        .route("/api/ai/execution/audit", get(execution_audit))
        .route("/api/ai/execution/autonomy", post(set_autonomy))
        .route("/api/ai/execution/config", patch(update_execution_config))
        .route("/api/ai/execution/run", post(run_execution))
}
