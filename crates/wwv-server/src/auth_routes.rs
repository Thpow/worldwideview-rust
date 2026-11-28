use crate::marketplace_routes::{marketplace_cors, marketplace_plugin_ticket};
use crate::rate_limit::{enforce_rate_limit, key_verify_limiter};
use crate::state::AppState;
use aes_gcm::{aead::Aead, Aes256Gcm, KeyInit, Nonce};
use axum::extract::State;
use axum::http::{header, HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Json, Response};
use axum::routing::{get, post};
use axum::{middleware, Router};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use chrono::{Duration, Utc};
use ed25519_dalek::{Signer, SigningKey};
use rand::RngCore;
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

fn session_cookie_name(secure: bool) -> &'static str {
    if secure {
        "__Secure-better-auth.session_token"
    } else {
        "better-auth.session_token"
    }
}

fn session_cookie(token: &str, secure: bool) -> String {
    format!(
        "{}={token}; Path=/; HttpOnly; SameSite=Lax{}",
        session_cookie_name(secure),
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

async fn issue_session_jwt(
    db: &wwv_persistence::Database,
    user: &wwv_persistence::User,
) -> Result<String, (StatusCode, Json<Value>)> {
    let (kid, _public, signing_key) = ensure_jwks_key(db.pool()).await?;
    let now = Utc::now().timestamp();
    let base = jwt_base_url();
    let mut payload = serde_json::to_value(user).unwrap_or_else(|_| json!({}));
    payload["iat"] = json!(now);
    payload["sub"] = json!(user.id);
    payload["exp"] = json!(now + 15 * 60);
    if !base.is_empty() {
        payload["iss"] = json!(base);
        payload["aud"] = json!(base);
    }
    sign_eddsa_jwt(&signing_key, &kid, payload)
        .map_err(|err| error(StatusCode::INTERNAL_SERVER_ERROR, "JWT_SIGN_FAILED", &err))
}

async fn get_session(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Response, (StatusCode, Json<Value>)> {
    let db = database(&state)?;
    let Some(token) = cookie_value(&headers, session_cookie_name(state.secure_cookies)) else {
        return Ok(Json(Value::Null).into_response());
    };
    let Some(user) = get_session_user(db.pool(), &token).await.ok().flatten() else {
        return Ok(Json(Value::Null).into_response());
    };
    let jwt = issue_session_jwt(db, &user).await?;
    let mut response = Json(json!({
        "session": { "token": token },
        "user": user,
    }))
    .into_response();
    if let Ok(value) = HeaderValue::from_str(&jwt) {
        response.headers_mut().insert("set-auth-jwt", value);
        response.headers_mut().insert(
            "access-control-expose-headers",
            HeaderValue::from_static("set-auth-jwt"),
        );
    }
    Ok(response)
}

async fn sign_out(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<([(header::HeaderName, String); 1], Json<Value>), (StatusCode, Json<Value>)> {
    let db = database(&state)?;
    if let Some(token) = cookie_value(&headers, session_cookie_name(state.secure_cookies)) {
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
        "{}=; Path=/; HttpOnly; SameSite=Lax; Max-Age=0{}",
        session_cookie_name(state.secure_cookies),
        if state.secure_cookies { "; Secure" } else { "" }
    );
    Ok(([(header::SET_COOKIE, clear)], Json(json!({"success":true}))))
}

pub async fn authenticate_session(state: &AppState, headers: &HeaderMap) -> Option<String> {
    let db = state.database.as_ref()?;
    let token = cookie_value(headers, session_cookie_name(state.secure_cookies))?;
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
    if let Some(token) = cookie_value(headers, session_cookie_name(state.secure_cookies)) {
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

fn base64url(data: &[u8]) -> String {
    URL_SAFE_NO_PAD.encode(data)
}

fn jwt_encryption_keys() -> Result<Vec<String>, String> {
    let mut keys = Vec::new();
    if let Ok(secret) = std::env::var("BETTER_AUTH_SECRET") {
        keys.push(secret);
    }
    if let Ok(secret) = std::env::var("ENCRYPTION_MASTER_KEY") {
        if !keys.contains(&secret) {
            keys.push(secret);
        }
    }
    if keys.is_empty() {
        return Err("BETTER_AUTH_SECRET env var is required".to_owned());
    }
    Ok(keys)
}

fn encrypt_jwk_private(plaintext: &str) -> Result<String, String> {
    let master = jwt_encryption_keys()?
        .into_iter()
        .next()
        .expect("encryption key checked");
    let mut salt = [0u8; 16];
    let mut nonce_bytes = [0u8; 12];
    rand::rng().fill_bytes(&mut salt);
    rand::rng().fill_bytes(&mut nonce_bytes);
    let mut key = [0u8; 32];
    pbkdf2::pbkdf2_hmac::<sha2::Sha256>(master.as_bytes(), &salt, 100_000, &mut key);
    let cipher = Aes256Gcm::new_from_slice(&key).map_err(|_| "invalid encryption key")?;
    let ciphertext = cipher
        .encrypt(Nonce::from_slice(&nonce_bytes), plaintext.as_bytes())
        .map_err(|_| "encryption failed")?;
    Ok(json!({
        "salt":base64url(&salt),
        "nonce":base64url(&nonce_bytes),
        "ciphertext":base64url(&ciphertext),
    })
    .to_string())
}

fn decrypt_jwk_private(stored: &str) -> Result<String, String> {
    let envelope: Value =
        serde_json::from_str(stored).map_err(|_| "invalid private key envelope")?;
    let masters = jwt_encryption_keys()?;
    let salt = URL_SAFE_NO_PAD
        .decode(
            envelope
                .get("salt")
                .and_then(Value::as_str)
                .unwrap_or_default(),
        )
        .map_err(|_| "invalid salt")?;
    let nonce_bytes = URL_SAFE_NO_PAD
        .decode(
            envelope
                .get("nonce")
                .and_then(Value::as_str)
                .unwrap_or_default(),
        )
        .map_err(|_| "invalid nonce")?;
    let ciphertext = URL_SAFE_NO_PAD
        .decode(
            envelope
                .get("ciphertext")
                .and_then(Value::as_str)
                .unwrap_or_default(),
        )
        .map_err(|_| "invalid ciphertext")?;
    let mut plaintext = None;
    for master in masters {
        let mut key = [0u8; 32];
        pbkdf2::pbkdf2_hmac::<sha2::Sha256>(master.as_bytes(), &salt, 100_000, &mut key);
        if let Ok(cipher) = Aes256Gcm::new_from_slice(&key) {
            if let Ok(decrypted) =
                cipher.decrypt(Nonce::from_slice(&nonce_bytes), ciphertext.as_ref())
            {
                plaintext = Some(decrypted);
                break;
            }
        }
    }
    let plaintext = plaintext.ok_or_else(|| "decryption failed".to_owned())?;
    String::from_utf8(plaintext).map_err(|_| "invalid utf8".to_owned())
}

async fn ensure_jwks_key(
    pool: &sqlx::PgPool,
) -> Result<(String, Value, SigningKey), (StatusCode, Json<Value>)> {
    let row: Option<(String, String, String)> = sqlx::query_as(
        r#"SELECT id,"publicKey","privateKey" FROM jwks WHERE "expiresAt" IS NULL OR "expiresAt" > now() ORDER BY "createdAt" DESC LIMIT 1"#,
    )
    .fetch_optional(pool)
    .await
    .map_err(|err| error(StatusCode::INTERNAL_SERVER_ERROR, "JWKS_LOOKUP_FAILED", &err.to_string()))?;
    let (kid, public_text, private_text) = if let Some(row) = row {
        row
    } else {
        let mut seed = [0u8; 32];
        rand::rng().fill_bytes(&mut seed);
        let signing = SigningKey::from_bytes(&seed);
        let verifying = signing.verifying_key();
        let kid = Uuid::new_v4().to_string();
        let x = base64url(&verifying.to_bytes());
        let d = base64url(&seed);
        let public_jwk =
            json!({"kty":"OKP","kid":kid,"use":"sig","alg":"EdDSA","crv":"Ed25519","x":x});
        let private_jwk =
            json!({"kty":"OKP","kid":kid,"use":"sig","alg":"EdDSA","crv":"Ed25519","x":x,"d":d});
        let encrypted = encrypt_jwk_private(&private_jwk.to_string()).map_err(|err| {
            error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "JWKS_ENCRYPTION_FAILED",
                &err,
            )
        })?;
        sqlx::query(r#"INSERT INTO jwks (id,"publicKey","privateKey") VALUES ($1,$2,$3)"#)
            .bind(&kid)
            .bind(public_jwk.to_string())
            .bind(encrypted.clone())
            .execute(pool)
            .await
            .map_err(|err| {
                error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "JWKS_CREATE_FAILED",
                    &err.to_string(),
                )
            })?;
        (kid, public_jwk.to_string(), encrypted)
    };
    let public: Value = serde_json::from_str(&public_text).map_err(|_| {
        error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "JWKS_INVALID",
            "invalid public key",
        )
    })?;
    let private_text = decrypt_jwk_private(&private_text).map_err(|err| {
        error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "JWKS_DECRYPTION_FAILED",
            &err,
        )
    })?;
    let private: Value = serde_json::from_str(&private_text).map_err(|_| {
        error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "JWKS_INVALID",
            "invalid private key",
        )
    })?;
    let private_bytes = URL_SAFE_NO_PAD
        .decode(private.get("d").and_then(Value::as_str).unwrap_or_default())
        .map_err(|_| {
            error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "JWKS_INVALID",
                "invalid private key bytes",
            )
        })?;
    let seed: [u8; 32] = private_bytes.try_into().map_err(|_| {
        error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "JWKS_INVALID",
            "invalid private key length",
        )
    })?;
    Ok((kid, public, SigningKey::from_bytes(&seed)))
}

fn sign_eddsa_jwt(signing_key: &SigningKey, kid: &str, payload: Value) -> Result<String, String> {
    let header = json!({"alg":"EdDSA","kid":kid,"typ":"JWT"});
    let input = format!(
        "{}.{}",
        base64url(header.to_string().as_bytes()),
        base64url(payload.to_string().as_bytes())
    );
    let signature = signing_key.sign(input.as_bytes());
    Ok(format!("{}.{}", input, base64url(&signature.to_bytes())))
}

fn jwt_base_url() -> String {
    std::env::var("NEXT_PUBLIC_APP_URL")
        .or_else(|_| std::env::var("BETTER_AUTH_URL"))
        .unwrap_or_default()
}

async fn get_jwks(State(state): State<AppState>) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let db = database(&state)?;
    ensure_jwks_key(db.pool()).await?;
    let rows: Vec<(String,)> = sqlx::query_as(
        r#"SELECT "publicKey" FROM jwks WHERE "expiresAt" IS NULL OR "expiresAt" > now() ORDER BY "createdAt" DESC"#,
    )
    .fetch_all(db.pool())
    .await
    .map_err(|err| error(StatusCode::INTERNAL_SERVER_ERROR, "JWKS_LOOKUP_FAILED", &err.to_string()))?;
    let keys = rows
        .into_iter()
        .filter_map(|(public,)| serde_json::from_str::<Value>(&public).ok())
        .collect::<Vec<_>>();
    Ok(Json(json!({"keys":keys})))
}

async fn get_auth_jwt(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let db = database(&state)?;
    let Some(token) = cookie_value(&headers, session_cookie_name(state.secure_cookies)) else {
        return Err(error(
            StatusCode::UNAUTHORIZED,
            "UNAUTHORIZED",
            "Unauthorized",
        ));
    };
    let Some(user) = get_session_user(db.pool(), &token).await.ok().flatten() else {
        return Err(error(
            StatusCode::UNAUTHORIZED,
            "UNAUTHORIZED",
            "Unauthorized",
        ));
    };
    let token = issue_session_jwt(db, &user).await?;
    Ok(Json(json!({"token":token})))
}

fn random_one_time_token() -> String {
    const CHARSET: &[u8] = b"abcdefghijklmnopqrstuvwxyz0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ-_";
    let mut bytes = [0u8; 32];
    rand::rng().fill_bytes(&mut bytes);
    bytes
        .iter()
        .map(|byte| CHARSET[(*byte as usize) % CHARSET.len()] as char)
        .collect()
}

async fn generate_one_time_token(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let db = database(&state)?;
    let Some(session_token) = cookie_value(&headers, session_cookie_name(state.secure_cookies))
    else {
        return Err(error(
            StatusCode::UNAUTHORIZED,
            "UNAUTHORIZED",
            "Unauthorized",
        ));
    };
    if get_session_user(db.pool(), &session_token)
        .await
        .ok()
        .flatten()
        .is_none()
    {
        return Err(error(
            StatusCode::UNAUTHORIZED,
            "UNAUTHORIZED",
            "Unauthorized",
        ));
    }
    let token = random_one_time_token();
    // Upstream better-auth 1.6.x interprets expiresIn as minutes; the configured
    // value of 3600 therefore produces a sixty-hour verification row.
    let expires = Utc::now() + Duration::minutes(3600);
    sqlx::query(
        r#"INSERT INTO verification (id,identifier,value,"expiresAt") VALUES ($1,$2,$3,$4)"#,
    )
    .bind(Uuid::new_v4().to_string())
    .bind(format!("one-time-token:{token}"))
    .bind(&session_token)
    .bind(expires)
    .execute(db.pool())
    .await
    .map_err(|err| {
        error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "FAILED_TO_CREATE_VERIFICATION",
            &err.to_string(),
        )
    })?;
    Ok(Json(json!({"token":token})))
}

async fn verify_one_time_token(
    State(state): State<AppState>,
    Json(body): Json<Value>,
) -> Result<([(header::HeaderName, String); 1], Json<Value>), (StatusCode, Json<Value>)> {
    let db = database(&state)?;
    let Some(token) = body.get("token").and_then(Value::as_str) else {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "BAD_REQUEST",
            "Invalid token",
        ));
    };
    let identifier = format!("one-time-token:{token}");
    let consumed: Option<(String,)> = sqlx::query_as(
        r#"DELETE FROM verification WHERE identifier=$1 AND "expiresAt" > now() RETURNING value"#,
    )
    .bind(identifier)
    .fetch_optional(db.pool())
    .await
    .map_err(|err| {
        error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "VERIFICATION_LOOKUP_FAILED",
            &err.to_string(),
        )
    })?;
    let Some((session_token,)) = consumed else {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "BAD_REQUEST",
            "Invalid token",
        ));
    };
    let session: Option<wwv_persistence::Session> =
        sqlx::query_as(r#"SELECT id,"userId",token,"expiresAt" FROM session WHERE token=$1"#)
            .bind(&session_token)
            .fetch_optional(db.pool())
            .await
            .map_err(|err| {
                error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "SESSION_LOOKUP_FAILED",
                    &err.to_string(),
                )
            })?;
    let Some(session) = session else {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "BAD_REQUEST",
            "Session not found",
        ));
    };
    if session.expires_at < Utc::now() {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "BAD_REQUEST",
            "Session expired",
        ));
    }
    let user = get_session_user(db.pool(), &session_token)
        .await
        .ok()
        .flatten()
        .ok_or_else(|| error(StatusCode::BAD_REQUEST, "BAD_REQUEST", "Session not found"))?;
    Ok((
        [(
            header::SET_COOKIE,
            session_cookie(&session_token, state.secure_cookies),
        )],
        Json(json!({"session":session,"user":user})),
    ))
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
        .route("/api/ba/jwks", get(get_jwks))
        .route("/api/ba/token", get(get_auth_jwt))
        .route(
            "/api/ba/one-time-token/generate",
            get(generate_one_time_token),
        )
        .route("/api/ba/one-time-token/verify", post(verify_one_time_token))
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

#[cfg(test)]
mod tests {
    use super::session_cookie;

    #[test]
    fn secure_session_cookie_uses_better_auth_prefix() {
        let cookie = session_cookie("token", true);
        assert!(cookie.starts_with("__Secure-better-auth.session_token=token;"));
        assert!(cookie.contains("; Secure"));
    }

    #[test]
    fn insecure_session_cookie_uses_plain_prefix() {
        let cookie = session_cookie("token", false);
        assert!(cookie.starts_with("better-auth.session_token=token;"));
        assert!(!cookie.contains("; Secure"));
    }
}
