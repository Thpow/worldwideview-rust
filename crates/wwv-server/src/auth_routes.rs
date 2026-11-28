use crate::marketplace_routes::{marketplace_cors, marketplace_plugin_ticket};
use crate::rate_limit::{enforce_rate_limit, key_verify_limiter};
use crate::state::AppState;
use axum::extract::State;
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::Json;
use axum::routing::{get, post};
use axum::{middleware, Router};
use chrono::{Duration, Utc};
use serde::Deserialize;
use serde_json::{json, Value};
use uuid::Uuid;
use wwv_persistence::{
    authenticate_password, create_session, create_user_with_password, delete_session_by_token,
    get_session_user,
};

#[derive(Debug, Deserialize)]
struct EmailCredentials {
    email: String,
    password: String,
    name: Option<String>,
}

fn error(status: StatusCode, code: &str, message: &str) -> (StatusCode, Json<Value>) {
    (status, Json(json!({ "code": code, "message": message })))
}

fn database(state: &AppState) -> Result<&wwv_persistence::Database, (StatusCode, Json<Value>)> {
    state.database.as_ref().ok_or_else(|| {
        error(
            StatusCode::SERVICE_UNAVAILABLE,
            "DATABASE_UNAVAILABLE",
            "PostgreSQL persistence is not configured",
        )
    })
}

fn session_cookie(token: &str, secure: bool) -> String {
    format!(
        "better-auth.session_token={token}; Path=/; HttpOnly; SameSite=Lax{}",
        if secure { "; Secure" } else { "" }
    )
}

fn random_session_token() -> String {
    format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple())
}

async fn sign_up_email(
    State(state): State<AppState>,
    Json(body): Json<EmailCredentials>,
) -> Result<(StatusCode, [(header::HeaderName, String); 1], Json<Value>), (StatusCode, Json<Value>)>
{
    let db = database(&state)?;
    let name = body
        .name
        .as_deref()
        .unwrap_or_else(|| body.email.split('@').next().unwrap_or("user"));
    let user = create_user_with_password(db.pool(), name, &body.email, &body.password)
        .await
        .map_err(|err| error(StatusCode::BAD_REQUEST, "SIGN_UP_FAILED", &err.to_string()))?;
    let token = random_session_token();
    create_session(db.pool(), &user.id, &token, Utc::now() + Duration::days(7))
        .await
        .map_err(|err| {
            error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "SESSION_CREATE_FAILED",
                &err.to_string(),
            )
        })?;
    Ok((
        StatusCode::OK,
        [(
            header::SET_COOKIE,
            session_cookie(&token, state.secure_cookies),
        )],
        Json(json!({ "token": token, "user": user })),
    ))
}

async fn sign_in_email(
    State(state): State<AppState>,
    Json(body): Json<EmailCredentials>,
) -> Result<(StatusCode, [(header::HeaderName, String); 1], Json<Value>), (StatusCode, Json<Value>)>
{
    let db = database(&state)?;
    let user_id = authenticate_password(db.pool(), &body.email, &body.password)
        .await
        .map_err(|_| {
            error(
                StatusCode::UNAUTHORIZED,
                "INVALID_EMAIL_OR_PASSWORD",
                "Invalid email or password",
            )
        })?;
    let token = random_session_token();
    create_session(db.pool(), &user_id, &token, Utc::now() + Duration::days(7))
        .await
        .map_err(|err| {
            error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "SESSION_CREATE_FAILED",
                &err.to_string(),
            )
        })?;
    let user = get_session_user(db.pool(), &token)
        .await
        .ok()
        .flatten()
        .ok_or_else(|| {
            error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "SESSION_USER_FAILED",
                "Session user lookup failed",
            )
        })?;
    Ok((
        StatusCode::OK,
        [(
            header::SET_COOKIE,
            session_cookie(&token, state.secure_cookies),
        )],
        Json(json!({ "token": token, "user": user })),
    ))
}

fn cookie_value(headers: &HeaderMap, name: &str) -> Option<String> {
    headers
        .get(header::COOKIE)?
        .to_str()
        .ok()?
        .split(';')
        .find_map(|part| {
            let (key, value) = part.trim().split_once('=')?;
            (key == name).then(|| value.to_owned())
        })
}

async fn get_session(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let db = database(&state)?;
    let Some(token) = cookie_value(&headers, "better-auth.session_token") else {
        return Ok(Json(Value::Null));
    };
    let Some(user) = get_session_user(db.pool(), &token).await.ok().flatten() else {
        return Ok(Json(Value::Null));
    };
    Ok(Json(json!({
        "session": { "token": token },
        "user": user,
    })))
}

async fn sign_out(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<([(header::HeaderName, String); 1], Json<Value>), (StatusCode, Json<Value>)> {
    let db = database(&state)?;
    if let Some(token) = cookie_value(&headers, "better-auth.session_token") {
        delete_session_by_token(db.pool(), &token)
            .await
            .map_err(|err| {
                error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "SESSION_DELETE_FAILED",
                    &err.to_string(),
                )
            })?;
    }
    let clear = format!(
        "better-auth.session_token=; Path=/; HttpOnly; SameSite=Lax; Max-Age=0{}",
        if state.secure_cookies { "; Secure" } else { "" }
    );
    Ok(([(header::SET_COOKIE, clear)], Json(json!({"success":true}))))
}

pub async fn authenticate_session(state: &AppState, headers: &HeaderMap) -> Option<String> {
    let db = state.database.as_ref()?;
    let token = cookie_value(headers, "better-auth.session_token")?;
    get_session_user(db.pool(), &token)
        .await
        .ok()
        .flatten()
        .map(|user| user.id)
}

/// Resolve the request user using upstream entity-route precedence: active
/// session first, then Bearer API-key fallback. Returns `(user_id, key_id)`.
pub async fn authenticate_request(
    state: &AppState,
    headers: &HeaderMap,
) -> Option<(String, Option<String>)> {
    let db = state.database.as_ref()?;
    if let Some(token) = cookie_value(headers, "better-auth.session_token") {
        if let Ok(Some(user)) = get_session_user(db.pool(), &token).await {
            return Some((user.id, None));
        }
    }
    let authorization = headers.get(header::AUTHORIZATION)?.to_str().ok()?;
    let key = state.api_key_signer.as_ref()?;
    wwv_persistence::ApiKeySigner::authenticate_api_key(key, db.pool(), Some(authorization))
        .await
        .map(|auth| (auth.user_id, Some(auth.key_id)))
}

async fn setup_status(
    State(state): State<AppState>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let edition = std::env::var("WWV_EDITION").unwrap_or_else(|_| "local".into());
    let needs_setup = if state.demo_mode {
        false
    } else {
        let Some(db) = state.database.as_ref() else {
            return Err((
                StatusCode::SERVICE_UNAVAILABLE,
                Json(json!({"error":"database_unavailable","edition":edition})),
            ));
        };
        wwv_persistence::count_users(db.pool()).await.map_err(|_| {
            (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(json!({"error":"database_unavailable","edition":edition})),
            )
        })? == 0
    };
    Ok(Json(json!({
        "needsSetup": needs_setup,
        "edition": edition,
        "pluginManagementEnabled": !state.demo_mode,
    })))
}

async fn revoke_sessions(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let Some(user_id) = authenticate_session(&state, &headers).await else {
        return Err((
            StatusCode::UNAUTHORIZED,
            Json(json!({"error":"Unauthorized"})),
        ));
    };
    if let Some(db) = state.database.as_ref() {
        let _ = wwv_persistence::delete_user_sessions(db.pool(), &user_id).await;
    }
    Ok(Json(json!({"ok":true})))
}

async fn verify_key(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    if authenticate_session(&state, &headers).await.is_none() {
        return Err((
            StatusCode::UNAUTHORIZED,
            Json(json!({"error":"Unauthorized"})),
        ));
    }
    let service = body
        .get("service")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let key = body.get("key").and_then(Value::as_str).unwrap_or_default();
    if service.is_empty() || key.is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({"error":"service and key are required"})),
        ));
    }
    if key.len() < 20 {
        return Ok(Json(json!({"valid":false,"error":"Key is too short"})));
    }
    let result = match service {
        "google_maps" => {
            let url = format!(
                "https://maps.googleapis.com/maps/api/place/autocomplete/json?input=a&key={key}"
            );
            let probe = state.http_client.get(url).send().await.map_err(|_| {
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(json!({"error":"Verification request failed"})),
                )
            })?;
            let payload = probe.json::<Value>().await.map_err(|_| {
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(json!({"error":"Verification request failed"})),
                )
            })?;
            let status = payload
                .get("status")
                .and_then(Value::as_str)
                .unwrap_or_default();
            if status == "OK" || status == "ZERO_RESULTS" {
                json!({"valid":true})
            } else {
                json!({"valid":false,"error":payload.get("error_message").and_then(Value::as_str).unwrap_or(status)})
            }
        }
        "nasa_firms" => {
            let url = format!(
                "https://firms.modaps.eosdis.nasa.gov/api/area/csv/{key}/VIIRS_SNPP_NRT/world/1"
            );
            let probe = state.http_client.get(url).send().await.map_err(|_| {
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(json!({"error":"Verification request failed"})),
                )
            })?;
            let text = probe.text().await.map_err(|_| {
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(json!({"error":"Verification request failed"})),
                )
            })?;
            if text.trim_start().starts_with("Invalid MAP_KEY") {
                json!({"valid":false,"error":"Invalid MAP_KEY"})
            } else {
                json!({"valid":true})
            }
        }
        _ => {
            return Err((
                StatusCode::BAD_REQUEST,
                Json(json!({"error":format!("Unknown service: {service}")})),
            ))
        }
    };
    Ok(Json(result))
}

async fn plugin_ticket(
    State(state): State<AppState>,
    headers: HeaderMap,
    axum::extract::Query(query): axum::extract::Query<std::collections::HashMap<String, String>>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    if authenticate_session(&state, &headers).await.is_none() {
        return Err((
            StatusCode::UNAUTHORIZED,
            Json(json!({"error":"Unauthorized"})),
        ));
    }
    if query.get("pluginId").is_none_or(|id| id.is_empty()) {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({"error":"Missing pluginId"})),
        ));
    }
    let plugin_id = query.get("pluginId").expect("checked").as_str();
    match marketplace_plugin_ticket(&state, plugin_id).await {
        Ok(Some(token)) => Ok(Json(json!({"token":token}))),
        Ok(None) => Ok(Json(json!({"noCredential":true}))),
        Err(message) if message.contains("rejected (401)") => Err((
            StatusCode::BAD_GATEWAY,
            Json(
                json!({"error":"Credential rejected by marketplace","errorCode":"credential_rejected"}),
            ),
        )),
        Err(_) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"error":"Failed to obtain plugin ticket"})),
        )),
    }
}

pub fn auth_router() -> Router<AppState> {
    Router::new()
        .route("/api/ba/sign-up/email", post(sign_up_email))
        .route("/api/ba/sign-in/email", post(sign_in_email))
        .route("/api/ba/get-session", get(get_session))
        .route("/api/ba/sign-out", post(sign_out))
        .route("/api/ba/session", get(get_session))
        .route(
            "/api/auth/setup-status",
            get(setup_status)
                .options(|| async { StatusCode::NO_CONTENT })
                .route_layer(middleware::from_fn(marketplace_cors)),
        )
        .route("/api/auth/revoke", post(revoke_sessions))
        .route(
            "/api/keys/verify",
            post(verify_key).route_layer(axum::middleware::from_fn_with_state(
                key_verify_limiter(),
                enforce_rate_limit,
            )),
        )
        .route("/api/auth/ticket", get(plugin_ticket))
}
