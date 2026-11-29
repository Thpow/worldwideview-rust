use crate::ai::refresh_ai_intelligence;
use crate::rate_limit::{ai_refresh_limiter, enforce_rate_limit};
use crate::state::AppState;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::Json;
use axum::routing::{get, post};
use axum::Router;
use serde_json::{json, Value};

fn snapshot(state: &AppState) -> crate::ai::AiIntelligenceSnapshot {
    state
        .ai_intelligence
        .read()
        .expect("ai intelligence poisoned")
        .clone()
}

async fn market_intelligence(State(state): State<AppState>) -> Json<Value> {
    Json(json!(snapshot(&state)))
}

async fn option_signals(State(state): State<AppState>) -> Json<Value> {
    let snapshot = snapshot(&state);
    Json(json!({
        "generatedAt": snapshot.generated_at,
        "status": snapshot.status,
        "count": snapshot.option_signals.len(),
        "signals": snapshot.option_signals,
    }))
}

async fn robinhood_intents(State(state): State<AppState>) -> Json<Value> {
    let snapshot = snapshot(&state);
    let intents = snapshot
        .option_signals
        .iter()
        .map(|signal| {
            let mut intent = signal.robinhood_intent.clone();
            intent["signalId"] = json!(signal.id);
            intent["signalScore"] = json!(signal.score);
            intent["thesis"] = json!(signal.thesis);
            intent
        })
        .collect::<Vec<_>>();
    Json(json!({
        "generatedAt": snapshot.generated_at,
        "executionMode": "recommendation_only",
        "approvalRequired": true,
        "count": intents.len(),
        "intents": intents,
    }))
}

async fn refresh(State(state): State<AppState>) -> (StatusCode, Json<Value>) {
    if state.demo_mode {
        return (
            StatusCode::FORBIDDEN,
            Json(json!({"error":"Not available in demo edition"})),
        );
    }
    tokio::spawn(async move {
        let _ = refresh_ai_intelligence(&state).await;
    });
    (
        StatusCode::ACCEPTED,
        Json(json!({"status":"refresh_queued"})),
    )
}

pub fn ai_router() -> Router<AppState> {
    Router::new()
        .route("/api/ai/market-intelligence", get(market_intelligence))
        .route("/api/ai/options-signals", get(option_signals))
        .route("/api/ai/robinhood-intents", get(robinhood_intents))
        .route(
            "/api/ai/refresh",
            post(refresh).route_layer(axum::middleware::from_fn_with_state(
                ai_refresh_limiter(),
                enforce_rate_limit,
            )),
        )
}
