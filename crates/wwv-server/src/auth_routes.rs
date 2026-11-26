use crate::state::AppState;
use axum::extract::State;
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::Json;
use axum::routing::{get, post};
use axum::Router;
use chrono::{Duration, Utc};
use serde::Deserialize;
use serde_json::{json, Value};
use uuid::Uuid;
use wwv_persistence::{
    authenticate_password, create_session, create_user_with_password, get_session_user,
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

pub fn auth_router() -> Router<AppState> {
    Router::new()
        .route("/api/ba/sign-up/email", post(sign_up_email))
        .route("/api/ba/sign-in/email", post(sign_in_email))
        .route("/api/ba/get-session", get(get_session))
        .route("/api/ba/session", get(get_session))
}
