use crate::state::AppState;
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::State;
use axum::response::IntoResponse;
use futures_util::StreamExt;
use serde_json::json;
use std::collections::HashSet;
use tokio::sync::broadcast::error::RecvError;
use tracing::debug;

pub async fn stream_events(
    ws: WebSocketUpgrade,
    State(state): State<AppState>,
    headers: axum::http::HeaderMap,
) -> impl IntoResponse {
    if crate::routes::allow_unauthenticated_local()
        && !crate::routes::same_origin_browser_request(&headers)
    {
        return axum::http::StatusCode::FORBIDDEN.into_response();
    }
    if let Some(origin) = headers
        .get(axum::http::header::ORIGIN)
        .and_then(|value| value.to_str().ok())
    {
        if !crate::auth_routes::trusted_origin(&headers, origin) {
            return axum::http::StatusCode::FORBIDDEN.into_response();
        }
    }
    ws.on_upgrade(move |socket| handle_socket(socket, state))
}

fn layer_fetched_at(state: &AppState, layer_id: &str) -> String {
    let health = state.seeder_health_snapshot();
    health
        .get(layer_id)
        .and_then(|health| health.last_run)
        .and_then(chrono::DateTime::from_timestamp_millis)
        .map(|timestamp| wwv_core::format_js_timestamp(&timestamp))
        .unwrap_or_else(|| wwv_core::format_js_timestamp(&chrono::Utc::now()))
}

fn stream_layer_entity_cap() -> usize {
    std::env::var("WWV_STREAM_LAYER_ENTITY_CAP")
        .ok()
        .and_then(|raw| raw.parse::<usize>().ok())
        .unwrap_or(0)
}

/// FNV-1a over UTF-16 code units, matching the browser's deterministic
/// entity-budget ordering so server-side caps remain stable across snapshots.
fn stream_hash_id(id: &str) -> f64 {
    let mut hash = 0x811c9dc5u32;
    for unit in id.encode_utf16() {
        hash ^= u32::from(unit);
        hash = hash.wrapping_mul(0x01000193);
    }
    f64::from(hash) / 0x100000000u64 as f64
}

fn apply_stream_entity_cap(
    entities: Vec<wwv_core::GeoEntity>,
    cap: usize,
) -> Vec<wwv_core::GeoEntity> {
    if cap == 0 || entities.len() <= cap {
        return entities;
    }
    let scores = entities
        .iter()
        .map(|entity| stream_hash_id(&entity.id))
        .collect::<Vec<_>>();
    let mut sorted = scores.clone();
    sorted.sort_by(f64::total_cmp);
    let threshold = sorted[cap - 1];
    let mut kept = Vec::with_capacity(cap);
    for (entity, score) in entities.into_iter().zip(scores) {
        if kept.len() >= cap {
            break;
        }
        if score <= threshold {
            kept.push(entity);
        }
    }
    kept
}

fn data_frame(state: &AppState, layer_id: &str) -> serde_json::Value {
    let entities = state.store.layer_entities(layer_id);
    let total_count = entities.len();
    let cap = stream_layer_entity_cap();
    let truncated = cap > 0 && total_count > cap;
    let entities = apply_stream_entity_cap(entities, cap);
    json!({
        "type":"data",
        "pluginId":layer_id,
        "payload":{
            "source":layer_id,
            "fetchedAt":layer_fetched_at(state, layer_id),
            "items":entities,
            "totalCount":total_count,
            "itemsTruncated":truncated,
        },
    })
}

/// Maximum entities bundled into the initial `ready` snapshot, configured by
/// `WWV_STREAM_INITIAL_ENTITY_CAP` (or legacy `WWV_WS_READY_ENTITY_CAP`). At large source-package counts an unbounded dump
/// produces frames too large for clients to parse; per-layer `data`/`snapshot`
/// broadcasts backfill the remainder after connect. Unset or `0` keeps the
/// historical unbounded payload.
fn ready_entity_cap() -> usize {
    std::env::var("WWV_STREAM_INITIAL_ENTITY_CAP")
        .ok()
        .or_else(|| std::env::var("WWV_WS_READY_ENTITY_CAP").ok())
        .and_then(|raw| raw.parse::<usize>().ok())
        .unwrap_or(0)
}

async fn handle_socket(mut socket: WebSocket, state: AppState) {
    let summary = state.store.summary();
    let ready_cap = ready_entity_cap();
    let entities = if ready_cap > 0 {
        let per_layer = (ready_cap / summary.layers.len().max(1)).max(1);
        state.store.bounded_snapshot(per_layer, ready_cap)
    } else {
        state.store.all_entities()
    };
    let entities_truncated = entities.len() < summary.total_entities;
    let initial = json!({
        "type": "ready",
        "entities": entities,
        "entitiesTruncated": entities_truncated,
        "summary": summary,
    });
    if socket
        .send(Message::Text(initial.to_string().into()))
        .await
        .is_err()
    {
        return;
    }
    let plugins: Vec<String> = state.store.summary().layers.keys().cloned().collect();
    let welcome = json!({"type":"welcome","plugins":plugins});
    if socket
        .send(Message::Text(welcome.to_string().into()))
        .await
        .is_err()
    {
        return;
    }

    let mut receiver = state.bus.subscribe();
    let mut subscriptions = HashSet::<String>::new();
    let mut selective_mode = false;
    loop {
        tokio::select! {
            event = receiver.recv() => {
                match event {
                    Ok(mut event) => {
                        if let wwv_core::LayerEvent::Snapshot { entities, .. } = &mut event {
                            let cap = stream_layer_entity_cap();
                            if cap > 0 && entities.len() > cap {
                                *entities = apply_stream_entity_cap(std::mem::take(entities), cap);
                            }
                        }
                        let payload = if !selective_mode {
                            serde_json::to_string(&event).ok()
                        } else {
                            let layer = match &event {
                                wwv_core::LayerEvent::Snapshot { layer_id, .. }
                                | wwv_core::LayerEvent::Remove { layer_id, .. }
                                | wwv_core::LayerEvent::Error { layer_id, .. } => Some(layer_id.clone()),
                                wwv_core::LayerEvent::Upsert { entity, .. } => Some(entity.plugin_id.clone()),
                                wwv_core::LayerEvent::GlobeCommand { .. } => None,
                                wwv_core::LayerEvent::SeederHealth { layer_id, .. } => {
                                    Some(layer_id.clone())
                                }
                            };
                            layer.filter(|layer| subscriptions.contains(layer)).and_then(|layer| {
                                if let wwv_core::LayerEvent::SeederHealth { health, .. } = &event {
                                    return Some(json!({
                                        "type":"status",
                                        "pluginId":layer,
                                        "status":if health.last_error.is_some(){"error"}else{"ok"},
                                        "lastGood":health.last_run,
                                        "health":health,
                                    }).to_string());
                                }
                                if matches!(event, wwv_core::LayerEvent::Error { .. }) {
                                    Some(json!({
                                        "type":"status",
                                        "pluginId":layer,
                                        "status":"error",
                                    }).to_string())
                                } else {
                                    Some(data_frame(&state, &layer).to_string())
                                }
                            })
                        };
                        if let Some(payload) = payload {
                            if socket.send(Message::Text(payload.into())).await.is_err() {
                                break;
                            }
                        }
                    }
                    Err(RecvError::Lagged(skipped)) => {
                        debug!(skipped, "websocket consumer lagged");
                        continue;
                    }
                    Err(RecvError::Closed) => break,
                }
            }
            message = socket.next() => {
                match message {
                    Some(Ok(Message::Close(_))) | None => break,
                    Some(Ok(Message::Ping(bytes))) => {
                        if socket.send(Message::Pong(bytes)).await.is_err() {
                            break;
                        }
                    }
                    Some(Ok(Message::Text(text))) => {
                        if let Ok(message) = serde_json::from_str::<serde_json::Value>(&text) {
                            let action = message.get("action").and_then(serde_json::Value::as_str).unwrap_or_default();
                            if action == "selective" {
                                selective_mode = true;
                                continue;
                            }
                            let plugin_id = message.get("pluginId").and_then(serde_json::Value::as_str).unwrap_or_default().replace('_', "-");
                            if matches!(action, "subscribe" | "unsubscribe") {
                                selective_mode = true;
                            }
                            if !plugin_id.is_empty() && action == "subscribe" {
                                let newly_subscribed = subscriptions.insert(plugin_id.clone());
                                if newly_subscribed {
                                    let frame = if state.store.has_layer(&plugin_id) {
                                        data_frame(&state, &plugin_id)
                                    } else {
                                        json!({"type":"status","pluginId":plugin_id,"status":"error"})
                                    };
                                    if socket.send(Message::Text(frame.to_string().into())).await.is_err() {
                                        break;
                                    }
                                }
                                if let Some(health) = state.seeder_health_snapshot().get(&plugin_id) {
                                    let status = json!({
                                        "type":"status",
                                        "pluginId":plugin_id,
                                        "status":if health.last_error.is_some(){"error"}else{"ok"},
                                        "lastGood":health.last_run,
                                        "health":health,
                                    });
                                    if socket.send(Message::Text(status.to_string().into())).await.is_err() {
                                        break;
                                    }
                                }
                            } else if !plugin_id.is_empty() && action == "unsubscribe" {
                                subscriptions.remove(&plugin_id);
                            }
                        }
                    }
                    Some(Ok(_)) => {}
                    Some(Err(_)) => break,
                }
            }
        }
    }
}
