//! Rust translation of upstream `packages/wwv-ci-probe/src/ws.ts`.
//!
//! Connects to the data-engine's /stream WebSocket and resolves when a
//! `{ type: "data", pluginId: <name>, payload: ... }` message arrives for the
//! given plugin id (see docs/upstream/data-engine-architecture.md §7).
//!
//! Returns false when no matching payload arrives within the timeout — the
//! signature of an upstream ADR-0002 id mismatch or a silently-dropped object payload.

use crate::payload_shape::{validate_payload_value, PayloadValidation};
use futures_util::{SinkExt, StreamExt};
use serde_json::Value;
use std::time::Duration;
use tokio_tungstenite::connect_async;
use tokio_tungstenite::tungstenite::Message;

pub async fn probe_ws(name: &str, ws_url: &str, timeout_ms: u64) -> Result<bool, String> {
    let (mut stream, _response) = match connect_async(ws_url).await {
        Ok(connected) => connected,
        Err(err) => {
            eprintln!("[ws] connection error: {err}");
            return Ok(false);
        }
    };

    // The engine is subscribe-required: it only broadcasts a plugin's data to
    // connections that have subscribed to it (websocket.ts broadcastPluginData).
    // Auth is bypassed in CI via WWV_SKIP_WS_AUTH=true, so no auth frame is sent.
    let subscribe = serde_json::json!({ "action": "subscribe", "pluginId": name }).to_string();
    if let Err(err) = stream.send(Message::Text(subscribe.into())).await {
        eprintln!("[ws] connection error: {err}");
        return Ok(false);
    }
    println!("[ws] connected to {ws_url}, subscribed to pluginId=\"{name}\"");

    let wait_for_data = async {
        loop {
            let Some(incoming) = stream.next().await else {
                // Upstream does not handle `close` — the socket closing just
                // means no more messages, so keep waiting until the deadline.
                std::future::pending::<()>().await;
                unreachable!()
            };
            let message = match incoming {
                Ok(message) => message,
                Err(err) => {
                    eprintln!("[ws] connection error: {err}");
                    return Ok(false);
                }
            };
            let Ok(text) = message.to_text() else {
                continue;
            };
            let Ok(msg) = serde_json::from_str::<Value>(text) else {
                continue;
            };
            if msg.get("type").and_then(Value::as_str) != Some("data")
                || msg.get("pluginId").and_then(Value::as_str) != Some(name)
            {
                continue;
            }
            match validate_payload_value(&msg["payload"]) {
                PayloadValidation::Err(reason) => {
                    // Keep waiting — a later message might be valid.
                    eprintln!("[ws] received message for \"{name}\" but payload invalid: {reason}");
                }
                PayloadValidation::Ok(shape) => {
                    println!(
                        "[ws] OK — received valid payload for \"{name}\" (shape: {})",
                        shape.as_str()
                    );
                    return Ok(true);
                }
            }
        }
    };

    match tokio::time::timeout(Duration::from_millis(timeout_ms), wait_for_data).await {
        Ok(result) => result,
        Err(_) => {
            eprintln!(
                "[ws] timed out — no data message with pluginId=\"{name}\" in {timeout_ms}ms \
                 (check ADR-0002 seeder.name vs plugin id, and that the seeder is producing data)"
            );
            Ok(false)
        }
    }
}
