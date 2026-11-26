use crate::auth_routes::authenticate_session;
use crate::state::AppState;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::response::Json;
use axum::routing::{get, post};
use axum::Router;
use serde_json::{json, Value};
use wwv_core::validate_manifest_value;
use wwv_persistence::{
    list_installed_plugins, marketplace_enabled_plugins, marketplace_set_enabled,
    marketplace_uninstall_plugin, marketplace_upsert_plugin,
};

fn error(status: StatusCode, message: &str) -> (StatusCode, Json<Value>) {
    (status, Json(json!({"error": message})))
}

fn db(state: &AppState) -> Result<&wwv_persistence::Database, (StatusCode, Json<Value>)> {
    state
        .database
        .as_ref()
        .ok_or_else(|| error(StatusCode::SERVICE_UNAVAILABLE, "Database unavailable"))
}

async fn require_marketplace_user(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<String, (StatusCode, Json<Value>)> {
    authenticate_session(state, headers).await.ok_or_else(|| {
        error(
            StatusCode::UNAUTHORIZED,
            "Unauthorized — sign in to WWV or provide a valid token",
        )
    })
}

async fn install(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    if state.demo_mode {
        return Err(error(
            StatusCode::FORBIDDEN,
            "Plugin installation is disabled on this instance",
        ));
    }
    require_marketplace_user(&state, &headers).await?;
    let Some(plugin_id) = body.get("pluginId").and_then(Value::as_str) else {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "Missing required field: pluginId",
        ));
    };
    let version = body
        .get("version")
        .and_then(Value::as_str)
        .unwrap_or("1.0.0");
    let mut manifest = body.get("manifest").cloned();
    if manifest.is_none() {
        let base = std::env::var("NEXT_PUBLIC_MARKETPLACE_URL")
            .unwrap_or_else(|_| "https://marketplace.worldwideview.dev".into());
        if let Ok(response) = state
            .http_client
            .get(format!("{base}/api/plugins/{plugin_id}"))
            .send()
            .await
        {
            if response.status().is_success() {
                if let Ok(mut card) = response.json::<Value>().await {
                    if let Some(package) = card
                        .get("npmPackage")
                        .and_then(Value::as_str)
                        .map(str::to_owned)
                    {
                        card["format"] = "bundle".into();
                        card["entry"] =
                            format!("https://cdn.jsdelivr.net/npm/{package}@{version}/+esm").into();
                    }
                    manifest = Some(card);
                }
            }
        }
    }
    if let Some(manifest) = manifest.as_mut() {
        let validation = validate_manifest_value(manifest);
        if !validation.valid {
            return Err((
                StatusCode::BAD_REQUEST,
                Json(json!({"error":"Invalid manifest","details":validation.errors})),
            ));
        }
        manifest["trust"] = "unverified".into();
    }
    let config = manifest
        .as_ref()
        .map(|m| m.to_string())
        .unwrap_or_else(|| "{}".into());
    let record = marketplace_upsert_plugin(db(&state)?.pool(), plugin_id, version, Some(&config))
        .await
        .map_err(|_| error(StatusCode::INTERNAL_SERVER_ERROR, "Install failed"))?;
    Ok(Json(
        json!({"status":"installed","pluginId":record.plugin_id,"version":record.version,"installedAt":record.installed_at}),
    ))
}

async fn uninstall(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    if state.demo_mode {
        return Err(error(
            StatusCode::FORBIDDEN,
            "Plugin management is disabled on this instance",
        ));
    }
    require_marketplace_user(&state, &headers).await?;
    let Some(plugin_id) = body.get("pluginId").and_then(Value::as_str) else {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "Missing required field: pluginId",
        ));
    };
    let rows = marketplace_uninstall_plugin(db(&state)?.pool(), plugin_id)
        .await
        .map_err(|_| error(StatusCode::INTERNAL_SERVER_ERROR, "Uninstall failed"))?;
    if rows == 0 {
        return Err((
            StatusCode::NOT_FOUND,
            Json(
                json!({"error":format!("Plugin \"{plugin_id}\" is not installed"),"pluginId":plugin_id}),
            ),
        ));
    }
    Ok(Json(json!({"status":"uninstalled","pluginId":plugin_id})))
}

async fn load(State(state): State<AppState>, headers: HeaderMap) -> Json<Value> {
    if !state.demo_mode && authenticate_session(&state, &headers).await.is_none() {
        return Json(json!({"manifests":[]}));
    }
    let Some(database) = state.database.as_ref() else {
        return Json(json!({"manifests":[]}));
    };
    let records = marketplace_enabled_plugins(database.pool())
        .await
        .unwrap_or_default();
    let mut manifests = vec![];
    for record in records {
        let Ok(mut manifest) = serde_json::from_str::<Value>(&record.config) else {
            continue;
        };
        if manifest.get("id").is_none() {
            manifest["id"] = record.plugin_id.clone().into()
        }
        if manifest.get("trust").and_then(Value::as_str) == Some("built-in") {
            continue;
        }
        if manifest.get("entry").is_none()
            || manifest.get("name").is_none()
            || manifest.get("version").is_none()
        {
            continue;
        }
        let validation = validate_manifest_value(&manifest);
        if !validation.valid {
            continue;
        }
        manifest["trust"] = "unverified".into();
        if state.demo_mode {
            if let Some(headers) = manifest.pointer_mut("/dataSource/headers") {
                *headers = json!({})
            }
        }
        manifests.push(manifest);
    }
    Json(json!({"manifests":manifests}))
}

async fn status(State(state): State<AppState>, headers: HeaderMap) -> Json<Value> {
    let authenticated = authenticate_session(&state, &headers).await.is_some();
    let can_manage = !state.demo_mode || authenticated;
    let plugins = if let Some(database) = state.database.as_ref() {
        list_installed_plugins(database.pool(), None)
            .await
            .unwrap_or_default()
    } else {
        vec![]
    };
    Json(json!({
        "connected": false,
        "plugins": plugins,
        "canManagePlugins": can_manage,
        "encryptionMasterKeyConfigured": std::env::var("ENCRYPTION_MASTER_KEY").is_ok(),
    }))
}

async fn set_enabled(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
    enabled: bool,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    if state.demo_mode {
        return Err(error(
            StatusCode::FORBIDDEN,
            "Plugin management is disabled on this instance",
        ));
    }
    require_marketplace_user(&state, &headers).await?;
    let Some(plugin_id) = body.get("pluginId").and_then(Value::as_str) else {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "Missing required field: pluginId",
        ));
    };
    marketplace_set_enabled(db(&state)?.pool(), plugin_id, enabled, true)
        .await
        .map_err(|_| error(StatusCode::INTERNAL_SERVER_ERROR, "Plugin update failed"))?;
    Ok(Json(
        json!({"status":if enabled{"enabled"}else{"disabled"},"pluginId":plugin_id}),
    ))
}

async fn enable(
    s: State<AppState>,
    h: HeaderMap,
    b: Json<Value>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    set_enabled(s, h, b, true).await
}
async fn disable(
    s: State<AppState>,
    h: HeaderMap,
    b: Json<Value>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    set_enabled(s, h, b, false).await
}

pub fn marketplace_router() -> Router<AppState> {
    Router::new()
        .route("/api/marketplace/install", post(install))
        .route("/api/marketplace/uninstall", post(uninstall))
        .route("/api/marketplace/load", get(load))
        .route("/api/marketplace/status", get(status))
        .route("/api/marketplace/enable", post(enable))
        .route("/api/marketplace/disable", post(disable))
}
