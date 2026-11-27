use crate::auth_routes::authenticate_request;
use crate::state::AppState;
use axum::extract::{Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{Html, Json};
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

fn request_origin(headers: &HeaderMap) -> String {
    let host = headers
        .get("x-forwarded-host")
        .or_else(|| headers.get("host"))
        .and_then(|value| value.to_str().ok())
        .unwrap_or("127.0.0.1:8080");
    let proto = headers
        .get("x-forwarded-proto")
        .and_then(|value| value.to_str().ok())
        .unwrap_or(
            if host.starts_with("localhost") || host.starts_with("127.") {
                "http"
            } else {
                "https"
            },
        );
    format!("{proto}://{host}")
}

async fn connect_robinhood(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    if authenticate_request(&state, &headers).await.is_none() {
        return Err(unauthorized());
    }
    let redirect_uri = format!(
        "{}/api/brokers/robinhood/callback",
        request_origin(&headers)
    );
    match state
        .broker_runtime
        .begin_robinhood_oauth(redirect_uri)
        .await
    {
        Ok(begin) => Ok(Json(json!({
            "status":"ok",
            "authorizationUrl":begin.authorization_url,
            "state":begin.state,
            "redirectUri":begin.redirect_uri,
            "expiresAt":begin.expires_at,
        }))),
        Err(error) => Err((StatusCode::BAD_GATEWAY, Json(json!({"error":error})))),
    }
}

#[derive(Debug, Deserialize)]
struct OAuthCallbackQuery {
    code: Option<String>,
    state: Option<String>,
    error: Option<String>,
}

async fn robinhood_callback(
    State(state): State<AppState>,
    Query(query): Query<OAuthCallbackQuery>,
) -> Html<String> {
    if let Some(error) = query.error {
        return Html(format!(
            "Robinhood sign-in failed: {error}. Return to WorldWideView."
        ));
    }
    let (Some(code), Some(oauth_state)) = (query.code, query.state) else {
        return Html(
            "Robinhood sign-in failed: missing code or state. Return to WorldWideView.".into(),
        );
    };
    match state
        .broker_runtime
        .complete_robinhood_oauth(&code, &oauth_state)
        .await
    {
        Ok(()) => Html("Robinhood agentic account connected. Return to WorldWideView.".into()),
        Err(error) => Html(format!(
            "Robinhood sign-in failed: {error}. Return to WorldWideView."
        )),
    }
}

async fn disconnect_robinhood(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    if authenticate_request(&state, &headers).await.is_none() {
        return Err(unauthorized());
    }
    match state.broker_runtime.disconnect_robinhood().await {
        Ok(()) => Ok(Json(json!({"status":"ok","connected":false}))),
        Err(error) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"error":error})),
        )),
    }
}

pub fn execution_router() -> Router<AppState> {
    Router::new()
        .route("/api/ai/execution/status", get(execution_status))
        .route("/api/ai/execution/orders", get(execution_orders))
        .route("/api/ai/execution/audit", get(execution_audit))
        .route("/api/ai/execution/autonomy", post(set_autonomy))
        .route("/api/ai/execution/config", patch(update_execution_config))
        .route("/api/ai/execution/run", post(run_execution))
        .route("/api/brokers/robinhood/connect", post(connect_robinhood))
        .route("/api/brokers/robinhood/callback", get(robinhood_callback))
        .route(
            "/api/brokers/robinhood/disconnect",
            post(disconnect_robinhood),
        )
}
