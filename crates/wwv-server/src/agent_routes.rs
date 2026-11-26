use crate::auth_routes::authenticate_session;
use crate::state::AppState;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::Json;
use axum::routing::{get, post};
use axum::Router;
use futures_util::{stream, StreamExt};
use serde_json::{json, Value};
use std::convert::Infallible;
use std::time::Duration;
use tokio::sync::broadcast::error::RecvError;

fn error(status: StatusCode, message: &str) -> (StatusCode, Json<Value>) {
    (status, Json(json!({"error":message})))
}

async fn publish(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let Some(user_id) = authenticate_session(&state, &headers).await else {
        return Err(error(StatusCode::UNAUTHORIZED, "Unauthorized"));
    };
    let action = body
        .get("action")
        .and_then(Value::as_str)
        .unwrap_or_default();
    if ![
        "fly_to",
        "face_towards",
        "layer_toggle",
        "highlight_layer",
        "select_entity",
        "ping",
    ]
    .contains(&action)
    {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "Body must be an AgentAction with a recognized `action` field",
        ));
    }
    let (delivered, _) = state.publish_agent_action(&user_id, body);
    Ok(Json(json!({
        "ok":true,
        "delivered":delivered,
        "subscribers":state.agent_subscribers(&user_id),
    })))
}

async fn stream_actions(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<
    Sse<impl futures_util::Stream<Item = Result<Event, Infallible>>>,
    (StatusCode, Json<Value>),
> {
    let Some(user_id) = authenticate_session(&state, &headers).await else {
        return Err(error(StatusCode::UNAUTHORIZED, "Unauthorized"));
    };
    let receiver = state.subscribe_agent_actions(&user_id);
    let initial = stream::once(async {
        Ok(Event::default()
            .comment("connected")
            .retry(Duration::from_secs(3)))
    });
    let actions = stream::unfold(receiver, |mut receiver| async move {
        loop {
            match receiver.recv().await {
                Ok(action) => {
                    let event = Event::default()
                        .event("agent-action")
                        .data(action.to_string());
                    return Some((Ok(event), receiver));
                }
                Err(RecvError::Lagged(_)) => continue,
                Err(RecvError::Closed) => return None,
            }
        }
    });
    Ok(Sse::new(initial.chain(actions)).keep_alive(
        KeepAlive::new()
            .interval(Duration::from_secs(25))
            .text("hb"),
    ))
}

pub fn agent_router() -> Router<AppState> {
    Router::new()
        .route("/api/agent/publish", post(publish))
        .route("/api/agent/stream", get(stream_actions))
}
