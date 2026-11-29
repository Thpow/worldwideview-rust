//! Integration test for `probe_ws`, mirroring upstream `ws.test.ts`:
//! a subscribe-required engine only emits a plugin's `data` message after the
//! probe sends its `{"action":"subscribe","pluginId":...}` frame.

use futures_util::{SinkExt, StreamExt};
use serde_json::Value;
use tokio::net::TcpListener;
use tokio_tungstenite::accept_async;
use tokio_tungstenite::tungstenite::Message;

/// Start a stub data engine on an ephemeral port. Mirrors the upstream helper:
/// sends a welcome frame, then (when `require_subscribe`) waits for the
/// subscribe frame before emitting one `data` message for `plugin_id`.
async fn start_engine(plugin_id: &str, require_subscribe: bool) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let plugin_id = plugin_id.to_string();
    tokio::spawn(async move {
        let Ok((tcp, _)) = listener.accept().await else {
            return;
        };
        let Ok(mut socket) = accept_async(tcp).await else {
            return;
        };
        let welcome = serde_json::json!({
            "type": "welcome",
            "engine": "test",
            "plugins": [plugin_id],
        })
        .to_string();
        if socket.send(Message::Text(welcome.into())).await.is_err() {
            return;
        }
        if !require_subscribe {
            let data = serde_json::json!({
                "type": "data",
                "pluginId": plugin_id,
                "payload": [{"id": "x"}],
            })
            .to_string();
            let _ = socket.send(Message::Text(data.into())).await;
            return;
        }
        while let Some(Ok(message)) = socket.next().await {
            let Ok(text) = message.to_text() else {
                continue;
            };
            let Ok(msg) = serde_json::from_str::<Value>(text) else {
                continue;
            };
            if msg.get("action").and_then(Value::as_str) == Some("subscribe")
                && msg.get("pluginId").and_then(Value::as_str) == Some(plugin_id.as_str())
            {
                let data = serde_json::json!({
                    "type": "data",
                    "pluginId": plugin_id,
                    "payload": [{"id": "x"}],
                })
                .to_string();
                let _ = socket.send(Message::Text(data.into())).await;
                return;
            }
        }
    });
    format!("ws://127.0.0.1:{port}/stream")
}

#[tokio::test]
async fn receives_data_from_subscribe_required_engine() {
    let url = start_engine("stub", true).await;
    let ok = wwv_ci_probe::probe_ws("stub", &url, 3000).await.unwrap();
    assert!(ok);
}

#[tokio::test]
async fn times_out_when_plugin_never_produces_data() {
    let url = start_engine("other", true).await;
    let ok = wwv_ci_probe::probe_ws("stub", &url, 800).await.unwrap();
    assert!(!ok);
}
