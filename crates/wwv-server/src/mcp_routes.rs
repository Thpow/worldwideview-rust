use crate::state::AppState;
use axum::extract::State;
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::Json;
use axum::routing::post;
use axum::Router;
use serde_json::{json, Value};
use wwv_core::BoundingBox;

fn rpc_error(id: Value, code: i64, message: &str) -> Json<Value> {
    Json(json!({"jsonrpc":"2.0","error":{"code":code,"message":message},"id":id}))
}
fn gate_error(status: StatusCode, message: &str) -> (StatusCode, Json<Value>) {
    (
        status,
        Json(json!({"jsonrpc":"2.0","error":{"code":-32600,"message":message},"id":null})),
    )
}
fn text_result(id: Value, value: Value) -> Json<Value> {
    Json(
        json!({"jsonrpc":"2.0","id":id,"result":{"content":[{"type":"text","text":value.to_string()}]}}),
    )
}
fn tool(name: &str, description: &str, schema: Value) -> Value {
    json!({"name":name,"description":description,"inputSchema":schema})
}

async fn authenticate(state: &AppState, headers: &HeaderMap) -> Option<String> {
    let (Some(db), Some(signer)) = (state.database.as_ref(), state.api_key_signer.as_ref()) else {
        return None;
    };
    let authorization = headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok());
    wwv_persistence::ApiKeySigner::authenticate_api_key(signer, db.pool(), authorization)
        .await
        .map(|auth| auth.user_id)
}

async fn mcp_post(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    if state.demo_mode {
        return Err(gate_error(
            StatusCode::FORBIDDEN,
            "MCP is not available in demo mode",
        ));
    }
    let Some(user_id) = authenticate(&state, &headers).await else {
        return Err(gate_error(StatusCode::UNAUTHORIZED, "Unauthorized"));
    };
    let id = body.get("id").cloned().unwrap_or(Value::Null);
    let Some(method) = body.get("method").and_then(Value::as_str) else {
        return Ok(rpc_error(id, -32600, "Invalid Request"));
    };
    match method {
        "initialize" => Ok(Json(json!({"jsonrpc":"2.0","id":id,"result":{
            "protocolVersion":"2025-03-26",
            "capabilities":{"tools":{"listChanged":false},"resources":{},"prompts":{}},
            "serverInfo":{"name":"worldwideview","version":"1.3.0"},
            "instructions":"WorldWideView geospatial intelligence MCP server translation. Data query tools are implemented server-side; browser relay tools are pending full parity."
        }}))),
        "ping" => Ok(Json(json!({"jsonrpc":"2.0","id":id,"result":{}}))),
        "notifications/initialized" => Ok(Json(json!({"jsonrpc":"2.0","id":id,"result":{}}))),
        "tools/list" => Ok(Json(json!({"jsonrpc":"2.0","id":id,"result":{"tools":[
            tool("search_entities","Search globally streamed entities by text",json!({"type":"object","properties":{"query":{"type":"string"},"pluginId":{"type":"string"},"limit":{"type":"number"}},"required":["query"]})),
            tool("get_entities_in_region","Get streamed entities inside a WGS84 bounding box",json!({"type":"object","properties":{"north":{"type":"number"},"south":{"type":"number"},"east":{"type":"number"},"west":{"type":"number"},"pluginId":{"type":"string"},"limit":{"type":"number"}},"required":["north","south","east","west"]})),
            tool("list_available_plugins","List plugin channels currently streaming on this globe",json!({"type":"object","properties":{}})),
            tool("pan_globe","Fly the active globe browser camera to coordinates",json!({"type":"object","properties":{"lat":{"type":"number"},"lon":{"type":"number"},"alt":{"type":"number"},"heading":{"type":"number"},"pitch":{"type":"number"},"duration":{"type":"number"},"sessionId":{"type":"string"}},"required":["lat","lon","alt"]})),
        ]}}))),
        "resources/list" => Ok(Json(json!({"jsonrpc":"2.0","id":id,"result":{"resources":[
            {"uri":"globe://layers","name":"Loaded layers","mimeType":"application/json"},
            {"uri":"globe://sessions","name":"Active globe browser sessions","mimeType":"application/json"}
        ]}}))),
        "resources/read" => {
            let uri = body
                .pointer("/params/uri")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let text = if uri == "globe://layers" {
                serde_json::to_string(&state.store.summary()).unwrap_or_else(|_| "{}".into())
            } else if uri == "globe://sessions" {
                let sessions = state.active_sessions(&user_id).into_iter().map(|(session_id,last_seen)|json!({"sessionId":session_id,"lastSeen":last_seen})).collect::<Vec<_>>();
                serde_json::to_string(&json!({"sessions":sessions})).unwrap_or_else(|_| "{}".into())
            } else {
                return Ok(rpc_error(id, -32602, "Unknown resource"));
            };
            Ok(Json(
                json!({"jsonrpc":"2.0","id":id,"result":{"contents":[{"uri":uri,"mimeType":"application/json","text":text}]}}),
            ))
        }
        "tools/call" => {
            let name = body
                .pointer("/params/name")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let args = body
                .pointer("/params/arguments")
                .cloned()
                .unwrap_or_else(|| json!({}));
            match name {
                "search_entities" => {
                    let query = args
                        .get("query")
                        .or_else(|| args.get("q"))
                        .and_then(Value::as_str)
                        .unwrap_or_default();
                    let plugin = args.get("pluginId").and_then(Value::as_str);
                    let limit = args
                        .get("limit")
                        .and_then(Value::as_u64)
                        .unwrap_or(20)
                        .min(100) as usize;
                    let entities=state.store.search(query,plugin).iter().take(limit).map(|e|json!({"id":e.id,"pluginId":e.plugin_id,"name":e.label.clone().unwrap_or_else(||e.id.clone()),"latitude":e.latitude,"longitude":e.longitude})).collect::<Vec<_>>();
                    Ok(text_result(
                        id,
                        json!({"success":true,"entities":entities,"count":entities.len()}),
                    ))
                }
                "get_entities_in_region" => {
                    let vals = ["north", "south", "east", "west"]
                        .map(|k| args.get(k).and_then(Value::as_f64));
                    let (Some(north), Some(south), Some(east), Some(west)) =
                        (vals[0], vals[1], vals[2], vals[3])
                    else {
                        return Ok(text_result(
                            id,
                            json!({"success":false,"error":"Missing bounding box"}),
                        ));
                    };
                    let plugin = args.get("pluginId").and_then(Value::as_str);
                    let limit = args
                        .get("limit")
                        .and_then(Value::as_u64)
                        .unwrap_or(100)
                        .min(1000) as usize;
                    let bbox = BoundingBox {
                        min_latitude: south,
                        min_longitude: west,
                        max_latitude: north,
                        max_longitude: east,
                    };
                    let all = state.store.region(bbox, plugin);
                    let total = all.len();
                    let entities=all.iter().take(limit).map(|e|json!({"id":e.id,"pluginId":e.plugin_id,"name":e.label.clone().unwrap_or_else(||e.id.clone()),"latitude":e.latitude,"longitude":e.longitude})).collect::<Vec<_>>();
                    Ok(text_result(
                        id,
                        json!({"success":true,"entities":entities,"count":entities.len(),"truncated":total>limit,"totalMatched":total}),
                    ))
                }
                "pan_globe" => {
                    let lat = args.get("lat").and_then(Value::as_f64);
                    let lon = args.get("lon").and_then(Value::as_f64);
                    let alt = args.get("alt").and_then(Value::as_f64);
                    let (Some(lat), Some(lon), Some(alt)) = (lat, lon, alt) else {
                        return Ok(text_result(
                            id,
                            json!({"success":false,"error":"lat, lon, and alt are required"}),
                        ));
                    };
                    if !(-90.0..=90.0).contains(&lat)
                        || !(-180.0..=180.0).contains(&lon)
                        || alt <= 0.0
                    {
                        return Ok(text_result(
                            id,
                            json!({"success":false,"error":"coordinates out of range"}),
                        ));
                    }
                    let session = args
                        .get("sessionId")
                        .and_then(Value::as_str)
                        .map(str::to_owned)
                        .or_else(|| state.resolve_active_session_id(&user_id));
                    let Some(session_id) = session else {
                        return Ok(text_result(id, json!("no active globe session to control")));
                    };
                    let mut command = json!({"type":"pan","lat":lat,"lon":lon,"alt":alt});
                    for key in ["heading", "pitch", "duration"] {
                        if let Some(value) = args.get(key).and_then(Value::as_f64) {
                            command[key] = json!(value);
                        }
                    }
                    state.enqueue_globe_command(&user_id, &session_id, command);
                    Ok(text_result(
                        id,
                        json!(format!("Camera panning to lat={lat}, lon={lon}, alt={alt}")),
                    ))
                }
                "list_available_plugins" => {
                    let plugins=state.manifests.iter().map(|m|json!({"id":m.id,"name":m.name,"streaming":state.store.has_layer(&m.id)})).collect::<Vec<_>>();
                    Ok(text_result(id, json!({"plugins":plugins})))
                }
                _ => Ok(rpc_error(id, -32601, "Tool not found")),
            }
        }
        _ => Ok(rpc_error(id, -32601, "Method not found")),
    }
}

pub fn mcp_router() -> Router<AppState> {
    Router::new().route("/api/mcp", post(mcp_post))
}
