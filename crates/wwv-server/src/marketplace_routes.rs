use crate::auth_routes::{
    authenticate_session, authenticate_session_user, configured_admin_password,
};
use crate::rate_limit::{
    enforce_rate_limit, grant_token_limiter, install_limiter, marketplace_api_limiter,
};
use crate::state::AppState;
use aes_gcm::aead::Aead;
use aes_gcm::{Aes256Gcm, KeyInit, Nonce};
use axum::extract::Request;
use axum::extract::{Query, State};
use axum::http::HeaderValue;
use axum::http::{header, HeaderMap, Method, StatusCode};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Json, Response};
use axum::routing::{get, post};
use axum::Router;
use base64::engine::general_purpose::{STANDARD as BASE64, URL_SAFE_NO_PAD as BASE64URL};
use base64::Engine;
use hmac::{Hmac, Mac};
use rand::RngCore;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::sync::{LazyLock, Mutex};
use url::Url;
use wwv_core::validate_manifest_value;
use wwv_persistence::{
    list_installed_plugins, marketplace_enabled_plugins, marketplace_set_enabled,
    marketplace_uninstall_plugin, marketplace_upsert_plugin, upsert_setting,
};

const REGISTRY_PUBLIC_KEY: &str = "MCowBQYDK2VwAyEAk7T+s8Us85H4pR9pJt78pG2H17bUYqLSGi6ngbDvGo8=";
const REGISTRY_CACHE_TTL_SECONDS: i64 = 5 * 60;
static REGISTRY_CACHE: LazyLock<Mutex<Option<(Vec<(String, bool)>, HashSet<String>, i64)>>> =
    LazyLock::new(|| Mutex::new(None));

fn unix_seconds() -> i64 {
    chrono::Utc::now().timestamp()
}

fn cached_registry_plugins() -> Option<(Vec<(String, bool)>, HashSet<String>)> {
    REGISTRY_CACHE.lock().ok().and_then(|cache| {
        cache
            .as_ref()
            .map(|(plugins, ids, _)| (plugins.clone(), ids.clone()))
    })
}

fn verify_registry_signature(data: &str, signature_b64: &str) -> bool {
    use ed25519_dalek::Verifier;
    let Ok(der) = BASE64.decode(REGISTRY_PUBLIC_KEY) else {
        return false;
    };
    let Some(key_tail) = der.get(der.len().saturating_sub(32)..) else {
        return false;
    };
    let Ok(key_bytes) = <&[u8; 32]>::try_from(key_tail) else {
        return false;
    };
    let Ok(public_key) = ed25519_dalek::VerifyingKey::from_bytes(key_bytes) else {
        return false;
    };
    let Ok(signature_bytes) = BASE64.decode(signature_b64) else {
        return false;
    };
    let Ok(signature_array) = <&[u8; 64]>::try_from(signature_bytes.as_slice()) else {
        return false;
    };
    let signature = ed25519_dalek::Signature::from_bytes(signature_array);
    public_key.verify(data.as_bytes(), &signature).is_ok()
}

fn normalize_registry_plugins(raw: Option<&Value>) -> (Vec<(String, bool)>, HashSet<String>) {
    let mut plugins = Vec::new();
    let mut ids = HashSet::new();
    for entry in raw.and_then(Value::as_array).into_iter().flatten() {
        let (id, auto_seed) = if let Some(id) = entry.as_str() {
            (id.to_owned(), true)
        } else if let Some(id) = entry.get("id").and_then(Value::as_str) {
            (
                id.to_owned(),
                entry
                    .get("autoSeed")
                    .and_then(Value::as_bool)
                    .unwrap_or(true),
            )
        } else {
            continue;
        };
        if ids.insert(id.clone()) {
            plugins.push((id, auto_seed));
        }
    }
    (plugins, ids)
}

async fn registry_plugin_list() -> Vec<(String, bool)> {
    if let Some((plugins, _, expires)) = REGISTRY_CACHE
        .lock()
        .ok()
        .and_then(|cache| cache.as_ref().cloned())
    {
        if unix_seconds() < expires {
            return plugins;
        }
    }
    let url = std::env::var("WWV_REGISTRY_URL")
        .unwrap_or_else(|_| "https://marketplace.worldwideview.dev/api/registry".into());
    let result = async {
        let body = reqwest::get(&url).await.ok()?.json::<Value>().await.ok()?;
        let signature = body.get("signature").and_then(Value::as_str)?.to_owned();
        let mut payload = body.clone();
        payload.as_object_mut()?.shift_remove("signature");
        if !verify_registry_signature(&payload.to_string(), &signature) {
            return None;
        }
        Some(normalize_registry_plugins(payload.get("plugins")))
    }
    .await;
    if let Some((plugins, ids)) = result {
        if let Ok(mut cache) = REGISTRY_CACHE.lock() {
            *cache = Some((
                plugins.clone(),
                ids,
                unix_seconds() + REGISTRY_CACHE_TTL_SECONDS,
            ));
        }
        return plugins;
    }
    cached_registry_plugins()
        .map(|(plugins, _)| plugins)
        .unwrap_or_default()
}

async fn verified_plugin_ids() -> HashSet<String> {
    registry_plugin_list()
        .await
        .into_iter()
        .map(|(id, _)| id)
        .collect()
}

fn error(status: StatusCode, message: &str) -> (StatusCode, Json<Value>) {
    (status, Json(json!({"error": message})))
}

fn db(state: &AppState) -> Result<&wwv_persistence::Database, (StatusCode, Json<Value>)> {
    state
        .database
        .as_ref()
        .ok_or_else(|| error(StatusCode::SERVICE_UNAVAILABLE, "Database unavailable"))
}

async fn is_demo_admin_session(state: &AppState, headers: &HeaderMap) -> bool {
    if !state.demo_mode {
        return false;
    }
    authenticate_session_user(state, headers)
        .await
        .is_some_and(|user| matches!(user.role.as_str(), "demo-admin" | "admin"))
}

fn verify_marketplace_token(token: &str) -> Option<String> {
    let secret = std::env::var("BETTER_AUTH_SECRET").ok()?;
    let (header, payload, signature) = {
        let mut parts = token.split('.');
        (
            parts.next()?.to_owned(),
            parts.next()?.to_owned(),
            parts.next()?.to_owned(),
        )
    };
    let signing_input = format!("{header}.{payload}");
    let mut mac = <HmacSha256 as Mac>::new_from_slice(secret.as_bytes()).ok()?;
    mac.update(signing_input.as_bytes());
    let signature = BASE64URL.decode(signature).ok()?;
    mac.verify_slice(&signature).ok()?;
    let payload: Value = serde_json::from_slice(&BASE64URL.decode(payload).ok()?).ok()?;
    if payload.get("iss").and_then(Value::as_str) != Some("worldwideview")
        || payload.get("aud").and_then(Value::as_str) != Some("worldwideview-marketplace")
        || payload.get("scope").and_then(Value::as_str) != Some("marketplace")
    {
        return None;
    }
    let exp = payload.get("exp").and_then(Value::as_i64)?;
    if exp <= chrono::Utc::now().timestamp() {
        return None;
    }
    payload
        .get("sub")
        .and_then(Value::as_str)
        .filter(|sub| !sub.is_empty())
        .map(str::to_owned)
}

async fn require_marketplace_user(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<String, (StatusCode, Json<Value>)> {
    if let Some(user) = authenticate_session_user(state, headers).await {
        if state.demo_mode && !matches!(user.role.as_str(), "demo-admin" | "admin") {
            return Err(error(StatusCode::FORBIDDEN, "Admin access required"));
        }
        return Ok(user.id);
    }
    if let Some(token) = headers
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "))
    {
        if let Some(user) = verify_marketplace_token(token) {
            return Ok(user);
        }
    }
    Err(error(
        StatusCode::UNAUTHORIZED,
        "Unauthorized — sign in to WWV or provide a valid token",
    ))
}

fn plugin_install_enabled(state: &AppState) -> bool {
    !state.demo_mode || configured_admin_password().is_some()
}

type HmacSha256 = Hmac<Sha256>;
static GRANT_TOKEN_LIMITER: LazyLock<Mutex<HashMap<String, (i64, u32)>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

fn base64url(data: &[u8]) -> String {
    BASE64URL.encode(data)
}

fn random_urlsafe(byte_len: usize) -> String {
    let mut bytes = vec![0u8; byte_len];
    rand::rng().fill_bytes(&mut bytes);
    base64url(&bytes)
}

fn marketplace_base_url() -> String {
    std::env::var("NEXT_PUBLIC_WWV_MARKETPLACE_URL")
        .unwrap_or_else(|_| "https://marketplace.worldwideview.dev".into())
        .trim_end_matches('/')
        .to_owned()
}

fn request_is_https(headers: &HeaderMap) -> bool {
    headers
        .get("x-forwarded-proto")
        .and_then(|value| value.to_str().ok())
        .is_some_and(|proto| {
            proto
                .split(',')
                .next()
                .is_some_and(|value| value.trim() == "https")
        })
}

fn request_origin(headers: &HeaderMap) -> String {
    let host = headers
        .get("host")
        .and_then(|value| value.to_str().ok())
        .unwrap_or("localhost:3000");
    let scheme = if request_is_https(headers) {
        "https"
    } else {
        "http"
    };
    format!("{scheme}://{host}")
}

fn pkce_cookie_names(headers: &HeaderMap) -> (&'static str, &'static str) {
    if request_is_https(headers) {
        ("__Host-pkce_state", "__Host-pkce_verifier")
    } else {
        ("pkce_state", "pkce_verifier")
    }
}

fn cookie_value(headers: &HeaderMap, name: &str) -> Option<String> {
    headers
        .get(axum::http::header::COOKIE)?
        .to_str()
        .ok()?
        .split(';')
        .filter_map(|part| part.trim().split_once('='))
        .find(|(key, _)| *key == name)
        .map(|(_, value)| value.to_owned())
}

fn pkce_cookie(name: &str, value: &str, https: bool, max_age: i64) -> HeaderValue {
    let secure = if https { "; Secure" } else { "" };
    HeaderValue::from_str(&format!(
        "{name}={value}; HttpOnly; SameSite=Lax; Path=/; Max-Age={max_age}{secure}"
    ))
    .expect("valid cookie")
}

fn found_redirect(location: &str) -> Response {
    (
        StatusCode::FOUND,
        [(
            axum::http::header::LOCATION,
            HeaderValue::from_str(location).unwrap_or_else(|_| HeaderValue::from_static("/")),
        )],
    )
        .into_response()
}

fn redirect_home_with(params: &[(&str, &str)], headers: &HeaderMap) -> Response {
    let query = params
        .iter()
        .map(|(key, value)| {
            format!(
                "{}={}",
                urlencoding::encode(key),
                urlencoding::encode(value)
            )
        })
        .collect::<Vec<_>>()
        .join("&");
    let mut response = found_redirect(&format!("/?{query}"));
    let https = request_is_https(headers);
    let (state_name, verifier_name) = pkce_cookie_names(headers);
    for name in [state_name, verifier_name] {
        response.headers_mut().append(
            axum::http::header::SET_COOKIE,
            pkce_cookie(name, "", https, 0),
        );
    }
    response
}

pub(crate) fn encrypt_credential(
    plain_text: &str,
) -> Result<(String, String, String, String), String> {
    let master = std::env::var("ENCRYPTION_MASTER_KEY")
        .map_err(|_| "ENCRYPTION_MASTER_KEY env var is required".to_owned())?;
    let mut salt = [0u8; 16];
    let mut nonce_bytes = [0u8; 12];
    rand::rng().fill_bytes(&mut salt);
    rand::rng().fill_bytes(&mut nonce_bytes);
    let mut key = [0u8; 32];
    pbkdf2::pbkdf2_hmac::<Sha256>(master.as_bytes(), &salt, 100_000, &mut key);
    let cipher = Aes256Gcm::new_from_slice(&key).map_err(|_| "invalid encryption key")?;
    let encrypted = cipher
        .encrypt(Nonce::from_slice(&nonce_bytes), plain_text.as_bytes())
        .map_err(|_| "credential encryption failed")?;
    if encrypted.len() < 16 {
        return Err("credential encryption failed".into());
    }
    let (ciphertext, tag) = encrypted.split_at(encrypted.len() - 16);
    Ok((
        "v1".into(),
        BASE64.encode(salt),
        BASE64.encode(nonce_bytes),
        format!("{}.{}", BASE64.encode(ciphertext), BASE64.encode(tag)),
    ))
}

pub(crate) fn decrypt_credential(
    salt_b64: &str,
    nonce_b64: &str,
    ciphertext_payload: &str,
) -> Result<String, String> {
    let master = std::env::var("ENCRYPTION_MASTER_KEY")
        .map_err(|_| "ENCRYPTION_MASTER_KEY env var is required".to_owned())?;
    let salt = BASE64.decode(salt_b64).map_err(|_| "invalid salt")?;
    let nonce = BASE64.decode(nonce_b64).map_err(|_| "invalid nonce")?;
    let (ciphertext_b64, tag_b64) = ciphertext_payload
        .split_once('.')
        .ok_or_else(|| "Invalid ciphertext payload".to_owned())?;
    let mut encrypted = BASE64
        .decode(ciphertext_b64)
        .map_err(|_| "invalid ciphertext")?;
    encrypted.extend(BASE64.decode(tag_b64).map_err(|_| "invalid auth tag")?);
    let mut key = [0u8; 32];
    pbkdf2::pbkdf2_hmac::<Sha256>(master.as_bytes(), &salt, 100_000, &mut key);
    let cipher = Aes256Gcm::new_from_slice(&key).map_err(|_| "invalid encryption key")?;
    let plain = cipher
        .decrypt(Nonce::from_slice(&nonce), encrypted.as_ref())
        .map_err(|_| "credential decryption failed")?;
    String::from_utf8(plain).map_err(|_| "credential is not utf-8".into())
}

static PLUGIN_TICKET_CACHE: LazyLock<Mutex<Option<(String, i64)>>> =
    LazyLock::new(|| Mutex::new(None));

async fn marketplace_api_key(state: &AppState) -> Result<Option<String>, String> {
    if let Ok(key) = std::env::var("MARKETPLACE_API_KEY") {
        let key = key.trim();
        if !key.is_empty() {
            return Ok(Some(key.to_owned()));
        }
    }
    let Some(database) = state.database.as_ref() else {
        return Ok(None);
    };
    let row: Option<(String, String, String)> = sqlx::query_as(
        r#"SELECT salt,nonce,ciphertext FROM marketplace_credentials WHERE "tenantId"='local'"#,
    )
    .fetch_optional(database.pool())
    .await
    .map_err(|_| "failed to load marketplace credential".to_owned())?;
    let Some((salt, nonce, ciphertext)) = row else {
        return Ok(None);
    };
    decrypt_credential(&salt, &nonce, &ciphertext).map(Some)
}

pub(crate) async fn marketplace_plugin_ticket(
    state: &AppState,
    plugin_id: &str,
) -> Result<Option<String>, String> {
    let now = chrono::Utc::now().timestamp();
    if let Some((ticket, expires)) = PLUGIN_TICKET_CACHE.lock().expect("ticket cache").clone() {
        if expires > now {
            return Ok(Some(ticket));
        }
    }
    let Some(api_key) = marketplace_api_key(state).await? else {
        return Ok(None);
    };
    let base = std::env::var("MARKETPLACE_URL")
        .ok()
        .or_else(|| std::env::var("NEXT_PUBLIC_WWV_MARKETPLACE_URL").ok())
        .unwrap_or_else(|| "https://marketplace.worldwideview.dev".into());
    let response = state
        .http_client
        .post(format!("{}/api/auth/exchange", base.trim_end_matches('/')))
        .json(&serde_json::json!({"apiKey":api_key,"audience":"wwv-data-engine","plugin_id":plugin_id}))
        .send()
        .await
        .map_err(|_| "Token exchange failed".to_owned())?;
    if response.status() == reqwest::StatusCode::UNAUTHORIZED {
        return Err("Token exchange rejected (401): credential rejected by marketplace".into());
    }
    if !response.status().is_success() {
        return Err(format!("Token exchange failed ({})", response.status()));
    }
    let payload = response
        .json::<Value>()
        .await
        .map_err(|_| "Token exchange response missing 'token' field".to_owned())?;
    let token = payload
        .get("token")
        .and_then(Value::as_str)
        .ok_or_else(|| "Token exchange response missing 'token' field".to_owned())?
        .to_owned();
    *PLUGIN_TICKET_CACHE.lock().expect("ticket cache") = Some((token.clone(), now + 270));
    Ok(Some(token))
}

async fn marketplace_connect(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Response, (StatusCode, Json<Value>)> {
    if state.demo_mode && !is_demo_admin_session(&state, &headers).await {
        return Err(error(
            StatusCode::FORBIDDEN,
            "Admin access required on Demo edition",
        ));
    }
    let state_value = random_urlsafe(32);
    let verifier = random_urlsafe(64);
    let challenge = base64url(&Sha256::digest(verifier.as_bytes()));
    let origin = request_origin(&headers);
    let mut url = Url::parse(&format!("{}/oauth/authorize", marketplace_base_url()))
        .map_err(|_| error(StatusCode::INTERNAL_SERVER_ERROR, "Invalid marketplace URL"))?;
    url.query_pairs_mut()
        .append_pair("client_id", "local-app")
        .append_pair("response_type", "code")
        .append_pair("code_challenge", &challenge)
        .append_pair("code_challenge_method", "S256")
        .append_pair("state", &state_value)
        .append_pair(
            "redirect_uri",
            &format!("{origin}/api/marketplace/callback"),
        )
        .append_pair("scope", "plugins:read");
    let mut response = found_redirect(url.as_str());
    let https = request_is_https(&headers);
    let (state_name, verifier_name) = pkce_cookie_names(&headers);
    response.headers_mut().append(
        axum::http::header::SET_COOKIE,
        pkce_cookie(state_name, &state_value, https, 600),
    );
    response.headers_mut().append(
        axum::http::header::SET_COOKIE,
        pkce_cookie(verifier_name, &verifier, https, 600),
    );
    Ok(response)
}

async fn marketplace_callback(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> Result<Response, (StatusCode, Json<Value>)> {
    if state.demo_mode && !is_demo_admin_session(&state, &headers).await {
        return Ok(redirect_home_with(&[("error", "admin_required")], &headers));
    }
    let (state_name, verifier_name) = pkce_cookie_names(&headers);
    let state_cookie = cookie_value(&headers, state_name);
    let verifier = cookie_value(&headers, verifier_name);
    let url_state = query.get("state").cloned().unwrap_or_default();
    if state_cookie.is_none() || state_cookie.as_deref() != Some(url_state.as_str()) {
        return Ok(redirect_home_with(&[("error", "state_mismatch")], &headers));
    }
    let Some(verifier) = verifier else {
        return Ok(redirect_home_with(
            &[("error", "missing_verifier")],
            &headers,
        ));
    };
    let Some(code) = query.get("code").cloned().filter(|value| !value.is_empty()) else {
        return Ok(redirect_home_with(
            &[("error", "token_exchange_failed")],
            &headers,
        ));
    };
    let base = marketplace_base_url();
    let redirect_uri = format!("{}/api/marketplace/callback", request_origin(&headers));
    let token_response = state
        .http_client
        .post(format!("{base}/api/oauth/token"))
        .form(&[
            ("grant_type", "authorization_code"),
            ("code", code.as_str()),
            ("redirect_uri", redirect_uri.as_str()),
            ("client_id", "local-app"),
            ("code_verifier", verifier.as_str()),
        ])
        .send()
        .await;
    let Ok(response) = token_response else {
        return Ok(redirect_home_with(
            &[("error", "token_exchange_failed")],
            &headers,
        ));
    };
    if !response.status().is_success() {
        return Ok(redirect_home_with(
            &[("error", "token_exchange_failed")],
            &headers,
        ));
    }
    let Ok(payload) = response.json::<Value>().await else {
        return Ok(redirect_home_with(
            &[("error", "token_exchange_failed")],
            &headers,
        ));
    };
    let Some(access_token) = payload.get("access_token").and_then(Value::as_str) else {
        return Ok(redirect_home_with(
            &[("error", "token_exchange_failed")],
            &headers,
        ));
    };
    let encrypted = match encrypt_credential(access_token) {
        Ok(value) => value,
        Err(message) => {
            let key = if message.contains("ENCRYPTION_MASTER_KEY") {
                "encryption_failed"
            } else {
                "token_exchange_failed"
            };
            return Ok(redirect_home_with(&[("error", key)], &headers));
        }
    };
    let result = sqlx::query(
        r#"INSERT INTO marketplace_credentials (id,"tenantId",version,salt,nonce,ciphertext)
           VALUES ($1,'local',$2,$3,$4,$5)
           ON CONFLICT ("tenantId") DO UPDATE SET version=$2,salt=$3,nonce=$4,ciphertext=$5,"updatedAt"=now()"#,
    )
    .bind(uuid::Uuid::new_v4().to_string())
    .bind(&encrypted.0)
    .bind(&encrypted.1)
    .bind(&encrypted.2)
    .bind(&encrypted.3)
    .execute(db(&state)?.pool())
    .await;
    if result.is_err() {
        return Ok(redirect_home_with(
            &[("error", "encryption_failed")],
            &headers,
        ));
    }
    Ok(redirect_home_with(&[("connected", "true")], &headers))
}

fn issue_marketplace_token(user_id: &str) -> Result<String, String> {
    let secret = std::env::var("BETTER_AUTH_SECRET")
        .map_err(|_| "BETTER_AUTH_SECRET is not set".to_owned())?;
    let now = chrono::Utc::now().timestamp();
    let header = base64url(br#"{"alg":"HS256","typ":"JWT"}"#);
    let payload = base64url(
        serde_json::json!({
            "scope":"marketplace",
            "sub":user_id,
            "iss":"worldwideview",
            "aud":"worldwideview-marketplace",
            "jti":uuid::Uuid::new_v4().to_string(),
            "iat":now,
            "exp":now + 4 * 60 * 60,
        })
        .to_string()
        .as_bytes(),
    );
    let signing_input = format!("{header}.{payload}");
    let mut mac =
        <HmacSha256 as Mac>::new_from_slice(secret.as_bytes()).map_err(|_| "invalid secret")?;
    mac.update(signing_input.as_bytes());
    Ok(format!(
        "{signing_input}.{}",
        base64url(&mac.finalize().into_bytes())
    ))
}

fn request_ip(headers: &HeaderMap) -> String {
    headers
        .get("x-forwarded-for")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split(',').next())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("unknown")
        .to_owned()
}

fn grant_rate_limited(headers: &HeaderMap) -> bool {
    let ip = request_ip(headers);
    let minute = chrono::Utc::now().timestamp() / 60;
    let mut limiter = GRANT_TOKEN_LIMITER.lock().expect("limiter lock");
    limiter.retain(|_, (window, _)| *window >= minute - 1);
    let entry = limiter.entry(ip).or_insert((minute, 0));
    if entry.0 != minute {
        *entry = (minute, 0);
    }
    entry.1 += 1;
    entry.1 > 10
}

fn safe_redirect_host(url: &str) -> bool {
    let Ok(parsed) = Url::parse(url) else {
        return false;
    };
    if parsed.scheme() != "http" && parsed.scheme() != "https" {
        return false;
    }
    let host = parsed.host_str().unwrap_or_default().to_ascii_lowercase();
    let mut allowed = ["localhost", "127.0.0.1", "worldwideview.dev"] // lint-url: allow
        .into_iter()
        .map(str::to_owned)
        .collect::<Vec<_>>();
    for key in [
        "NEXT_PUBLIC_MARKETPLACE_URL",
        "NEXT_PUBLIC_WWV_MARKETPLACE_URL",
        "MARKETPLACE_URL",
    ] {
        if let Ok(value) = std::env::var(key) {
            if let Ok(parsed) = Url::parse(&value) {
                if let Some(host) = parsed.host_str() {
                    allowed.push(host.to_ascii_lowercase());
                }
            }
        }
    }
    allowed.iter().any(|candidate| host == *candidate) || host.ends_with(".worldwideview.dev")
}

fn redirect_back_with_error(redirect_to: &str, key: &str, value: &str) -> Response {
    if let Ok(mut url) = Url::parse(redirect_to) {
        url.query_pairs_mut().append_pair(key, value);
        found_redirect(url.as_str())
    } else {
        found_redirect("/")
    }
}

fn redirect_to_login(path_and_query: &str) -> Response {
    let encoded = urlencoding::encode(path_and_query);
    found_redirect(&format!("/login?next={encoded}"))
}

async fn authenticated_or_redirect(
    state: &AppState,
    headers: &HeaderMap,
    path_and_query: &str,
) -> Result<String, Response> {
    authenticate_session(state, headers)
        .await
        .ok_or_else(|| redirect_to_login(path_and_query))
}

async fn grant_token(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> Result<Response, (StatusCode, Json<Value>)> {
    if !plugin_install_enabled(&state) {
        return Err(error(
            StatusCode::FORBIDDEN,
            "Marketplace tokens are not available on this instance",
        ));
    }
    if grant_rate_limited(&headers) {
        return Err((
            StatusCode::TOO_MANY_REQUESTS,
            Json(json!({"error":"Too many requests"})),
        ));
    }
    let redirect_to = query.get("redirectTo").cloned().unwrap_or_default();
    let path_and_query = format!(
        "/api/marketplace/grant-token{}",
        if redirect_to.is_empty() {
            String::new()
        } else {
            format!("?redirectTo={}", urlencoding::encode(&redirect_to))
        }
    );
    let user_id = match authenticated_or_redirect(&state, &headers, &path_and_query).await {
        Ok(user) => user,
        Err(redirect) => return Ok(redirect),
    };
    if state.demo_mode && !is_demo_admin_session(&state, &headers).await {
        return Err(error(
            StatusCode::FORBIDDEN,
            "Admin access required on Demo edition",
        ));
    }
    if redirect_to.is_empty() || !safe_redirect_host(&redirect_to) {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "Invalid or missing redirectTo",
        ));
    }
    let token = issue_marketplace_token(&user_id)
        .map_err(|message| error(StatusCode::INTERNAL_SERVER_ERROR, &message))?;
    Ok(found_redirect(&format!("{redirect_to}#token={token}")))
}

async fn mark_default_plugins_seeded(pool: &sqlx::PgPool) {
    let _ = upsert_setting(pool, None, "defaults_seeded", "true").await;
}

async fn fetch_marketplace_manifest(state: &AppState, plugin_id: &str) -> Option<Value> {
    let base = std::env::var("NEXT_PUBLIC_MARKETPLACE_URL")
        .unwrap_or_else(|_| "https://marketplace.worldwideview.dev".into());
    let response = state
        .http_client
        .get(format!("{base}/api/plugins/{plugin_id}"))
        .send()
        .await
        .ok()?;
    if !response.status().is_success() {
        return None;
    }
    let mut manifest = response.json::<Value>().await.ok()?;
    if manifest.get("id").is_none() {
        manifest["id"] = plugin_id.into();
    }
    Some(manifest)
}

async fn seed_default_plugins(state: &AppState) {
    if state.demo_mode {
        return;
    }
    let Some(database) = state.database.as_ref() else {
        return;
    };
    let pool = database.pool();
    if std::env::var("WWV_SKIP_DEFAULT_PLUGINS").is_ok_and(|value| value == "true") {
        mark_default_plugins_seeded(pool).await;
        return;
    }
    let guard_exists = sqlx::query_scalar::<_, bool>(
        r#"SELECT EXISTS(SELECT 1 FROM settings WHERE "tenantId" IS NULL AND key='defaults_seeded')"#,
    )
    .fetch_one(pool)
    .await
    .unwrap_or(false);
    if guard_exists {
        return;
    }
    let existing = sqlx::query_scalar::<_, i64>("SELECT count(*) FROM installed_plugins")
        .fetch_one(pool)
        .await
        .unwrap_or(0);
    if existing > 0 {
        mark_default_plugins_seeded(pool).await;
        return;
    }
    let all_auto_seed = registry_plugin_list()
        .await
        .into_iter()
        .filter(|(_, auto_seed)| *auto_seed)
        .collect::<Vec<_>>();
    if all_auto_seed.is_empty() {
        return;
    }
    let curated = std::env::var("DEFAULT_PLUGINS")
        .ok()
        .filter(|value| !value.is_empty());
    let auto_seed_plugins = if let Some(curated) = curated.as_deref() {
        let allowed = curated
            .split(',')
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .collect::<HashSet<_>>();
        all_auto_seed
            .iter()
            .filter(|(id, _)| allowed.contains(id.as_str()))
            .cloned()
            .collect::<Vec<_>>()
    } else {
        all_auto_seed.clone()
    };
    if auto_seed_plugins.is_empty() {
        return;
    }
    for (plugin_id, _) in auto_seed_plugins {
        let Some(mut manifest) = fetch_marketplace_manifest(state, &plugin_id).await else {
            continue;
        };
        manifest["trust"] = "verified".into();
        if let Some(package) = manifest
            .get("npmPackage")
            .and_then(Value::as_str)
            .map(str::to_owned)
        {
            let version = manifest
                .get("version")
                .and_then(Value::as_str)
                .unwrap_or("1.0.0")
                .to_owned();
            manifest["format"] = "bundle".into();
            manifest["entry"] =
                format!("https://cdn.jsdelivr.net/npm/{package}@{version}/+esm").into();
        }
        if !validate_manifest_value(&manifest).valid {
            continue;
        }
        let version = manifest
            .get("version")
            .and_then(Value::as_str)
            .unwrap_or("1.0.0");
        let _ =
            marketplace_upsert_plugin(pool, &plugin_id, version, Some(&manifest.to_string())).await;
    }
    mark_default_plugins_seeded(pool).await;
}

async fn install_redirect(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> Result<Response, (StatusCode, Json<Value>)> {
    if !plugin_install_enabled(&state) {
        return Err(error(
            StatusCode::FORBIDDEN,
            "Plugin installation is disabled on this instance",
        ));
    }
    if grant_rate_limited(&headers) {
        return Err((
            StatusCode::TOO_MANY_REQUESTS,
            Json(json!({"error":"Too many requests"})),
        ));
    }
    let redirect_to = query.get("redirectTo").cloned().unwrap_or_default();
    let original_query = query
        .iter()
        .map(|(key, value)| {
            format!(
                "{}={}",
                urlencoding::encode(key),
                urlencoding::encode(value)
            )
        })
        .collect::<Vec<_>>()
        .join("&");
    let path_and_query = format!("/api/marketplace/install-redirect?{original_query}");
    let user_id = match authenticated_or_redirect(&state, &headers, &path_and_query).await {
        Ok(user) => user,
        Err(redirect) => return Ok(redirect),
    };
    if state.demo_mode && !is_demo_admin_session(&state, &headers).await {
        return Err(error(
            StatusCode::FORBIDDEN,
            "Admin access required on Demo edition",
        ));
    }
    let Some(plugin_id) = query
        .get("pluginId")
        .cloned()
        .filter(|value| !value.is_empty())
    else {
        return Err(error(StatusCode::BAD_REQUEST, "Missing required params"));
    };
    let Some(manifest_b64) = query
        .get("manifest")
        .cloned()
        .filter(|value| !value.is_empty())
    else {
        return Err(error(StatusCode::BAD_REQUEST, "Missing required params"));
    };
    if redirect_to.is_empty() {
        return Err(error(StatusCode::BAD_REQUEST, "Missing required params"));
    }
    if !safe_redirect_host(&redirect_to) {
        return Err(error(StatusCode::BAD_REQUEST, "Invalid redirectTo domain"));
    }
    let decoded = BASE64
        .decode(manifest_b64)
        .map_err(|_| error(StatusCode::BAD_REQUEST, "Invalid manifest encoding"))?;
    let mut manifest = serde_json::from_slice::<Value>(&decoded)
        .map_err(|_| error(StatusCode::BAD_REQUEST, "Invalid manifest encoding"))?;
    let validation = validate_manifest_value(&manifest);
    if !validation.valid {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({"error":"Invalid manifest","details":validation.errors})),
        ));
    }
    let verified = verified_plugin_ids().await;
    manifest["trust"] = if verified.contains(&plugin_id) {
        "verified".into()
    } else {
        "unverified".into()
    };
    let version = query
        .get("version")
        .cloned()
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "1.0.0".into());
    if marketplace_upsert_plugin(
        db(&state)?.pool(),
        &plugin_id,
        &version,
        Some(&manifest.to_string()),
    )
    .await
    .is_err()
    {
        return Ok(redirect_back_with_error(
            &redirect_to,
            "install_error",
            &plugin_id,
        ));
    }
    let token = issue_marketplace_token(&user_id)
        .map_err(|message| error(StatusCode::INTERNAL_SERVER_ERROR, &message))?;
    let mut success = Url::parse(&redirect_to)
        .map_err(|_| error(StatusCode::BAD_REQUEST, "Invalid redirectTo domain"))?;
    success.query_pairs_mut().append_pair("pending", &plugin_id);
    Ok(found_redirect(&format!("{success}#token={token}")))
}

async fn install(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    if !plugin_install_enabled(&state) {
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
        let verified = verified_plugin_ids().await;
        manifest["trust"] = if verified.contains(plugin_id) {
            "verified".into()
        } else {
            "unverified".into()
        };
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
    if !plugin_install_enabled(&state) {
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
    seed_default_plugins(&state).await;
    if !state.demo_mode && authenticate_session(&state, &headers).await.is_none() {
        return Json(json!({"manifests":[]}));
    }
    let Some(database) = state.database.as_ref() else {
        return Json(json!({"manifests":[]}));
    };
    let mut records = marketplace_enabled_plugins(database.pool())
        .await
        .unwrap_or_default();
    if cfg!(debug_assertions)
        || std::env::var("WWV_PLUGIN_DEV").is_ok_and(|value| value == "true" || value == "1")
    {
        let local_root = std::path::PathBuf::from("web/plugins-local");
        if let Ok(entries) = std::fs::read_dir(local_root) {
            for entry in entries.flatten() {
                let plugin_id = entry.file_name().to_string_lossy().to_string();
                let manifest_path = entry.path().join("plugin.json");
                let Ok(config) = std::fs::read_to_string(manifest_path) else {
                    continue;
                };
                records.push(wwv_persistence::InstalledPlugin {
                    id: format!("local-{plugin_id}"),
                    tenant_id: None,
                    plugin_id,
                    version: "local".into(),
                    config,
                    enabled: true,
                    installed_at: chrono::Utc::now(),
                    updated_at: chrono::Utc::now(),
                });
            }
        }
    }
    let mut manifests = vec![];
    let verified = verified_plugin_ids().await;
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
        manifest["trust"] = if verified.contains(&record.plugin_id) {
            "verified".into()
        } else {
            "unverified".into()
        };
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
    let can_manage = !state.demo_mode || is_demo_admin_session(&state, &headers).await;
    let plugins = if let Some(database) = state.database.as_ref() {
        list_installed_plugins(database.pool(), None)
            .await
            .unwrap_or_default()
    } else {
        vec![]
    };
    let credential = if let Some(database) = state.database.as_ref() {
        sqlx::query_as::<_, (chrono::DateTime<chrono::Utc>, chrono::DateTime<chrono::Utc>)>(
            r#"SELECT "createdAt","updatedAt" FROM marketplace_credentials WHERE "tenantId"='local'"#,
        )
        .fetch_optional(database.pool())
        .await
        .ok()
        .flatten()
    } else {
        None
    };
    let mut response = json!({
        "connected": credential.is_some(),
        "plugins": plugins,
        "canManagePlugins": can_manage,
        "encryptionMasterKeyConfigured": std::env::var("ENCRYPTION_MASTER_KEY").is_ok(),
    });
    if let Some((created, updated)) = credential {
        response["connectedAt"] = wwv_core::format_js_timestamp(&created).into();
        response["lastUpdated"] = wwv_core::format_js_timestamp(&updated).into();
    }
    Json(response)
}

async fn set_enabled(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
    enabled: bool,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    if !plugin_install_enabled(&state) {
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

async fn disabled_builtins(State(state): State<AppState>) -> Json<Value> {
    let disabled_ids = if let Some(database) = state.database.as_ref() {
        list_installed_plugins(database.pool(), None)
            .await
            .unwrap_or_default()
            .into_iter()
            .filter(|plugin| plugin.version == "built-in" && !plugin.enabled)
            .map(|plugin| plugin.plugin_id)
            .collect::<Vec<_>>()
    } else {
        vec![]
    };
    Json(json!({"disabledIds":disabled_ids}))
}

async fn check_updates(
    State(state): State<AppState>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    if !plugin_install_enabled(&state) {
        return Err(error(
            StatusCode::FORBIDDEN,
            "Plugin management is disabled on this instance",
        ));
    }
    let installed = if let Some(database) = state.database.as_ref() {
        list_installed_plugins(database.pool(), None)
            .await
            .map_err(|_| {
                error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Failed to check for updates",
                )
            })?
    } else {
        vec![]
    };
    let updatable = installed
        .into_iter()
        .filter(|plugin| plugin.version != "built-in")
        .collect::<Vec<_>>();
    if updatable.is_empty() {
        return Ok(Json(json!({"updates":{}})));
    }
    let base = std::env::var("NEXT_PUBLIC_MARKETPLACE_URL")
        .unwrap_or_else(|_| "https://marketplace.worldwideview.dev".into());
    let response = state
        .http_client
        .get(format!("{base}/api/plugins"))
        .send()
        .await
        .map_err(|_| {
            error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Failed to check for updates",
            )
        })?;
    if !response.status().is_success() {
        return Err(error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Failed to check for updates",
        ));
    }
    let marketplace_plugins = response.json::<Vec<Value>>().await.map_err(|_| {
        error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Failed to check for updates",
        )
    })?;
    let mut updates = serde_json::Map::new();
    for local in updatable {
        if let Some(version) = marketplace_plugins
            .iter()
            .find(|plugin| {
                plugin.get("id").and_then(Value::as_str) == Some(local.plugin_id.as_str())
            })
            .and_then(|plugin| plugin.get("version"))
            .and_then(Value::as_str)
        {
            if version != "0.0.0" && version != local.version {
                updates.insert(local.plugin_id, version.into());
            }
        }
    }
    Ok(Json(json!({"updates":updates})))
}

async fn sideload(
    Json(mut manifest): Json<Value>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let development = cfg!(debug_assertions)
        || std::env::var("WWV_ENABLE_SIDELOAD").is_ok_and(|v| v == "true" || v == "1");
    if !development {
        return Err(error(
            StatusCode::FORBIDDEN,
            "Sideloading is only available in development mode",
        ));
    }
    let validation = validate_manifest_value(&manifest);
    if !validation.valid {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({"error":"Invalid manifest","details":validation.errors})),
        ));
    }
    manifest["trust"] = "unverified".into();
    Ok(Json(json!({"status":"sideloaded","manifest":manifest})))
}

fn apply_marketplace_cors(response: &mut Response, origin: &HeaderValue) {
    response
        .headers_mut()
        .insert(header::ACCESS_CONTROL_ALLOW_ORIGIN, origin.clone());
    response.headers_mut().insert(
        header::ACCESS_CONTROL_ALLOW_METHODS,
        HeaderValue::from_static("GET, POST, OPTIONS"),
    );
    response.headers_mut().insert(
        header::ACCESS_CONTROL_ALLOW_HEADERS,
        HeaderValue::from_static("Content-Type, Authorization, x-marketplace-ping"),
    );
    response.headers_mut().insert(
        "access-control-allow-private-network",
        HeaderValue::from_static("true"),
    );
    response.headers_mut().insert(
        header::ACCESS_CONTROL_MAX_AGE,
        HeaderValue::from_static("86400"),
    );
}

pub(crate) async fn marketplace_cors(request: Request, next: Next) -> Response {
    let origin = request.headers().get(header::ORIGIN).cloned();
    if request.method() == Method::OPTIONS {
        let mut response = StatusCode::NO_CONTENT.into_response();
        if let Some(origin) = origin {
            apply_marketplace_cors(&mut response, &origin);
        }
        return response;
    }
    let mut response = next.run(request).await;
    if let Some(origin) = origin {
        apply_marketplace_cors(&mut response, &origin);
    }
    response
}

pub fn marketplace_router() -> Router<AppState> {
    let bridge = Router::new()
        .route(
            "/api/marketplace/install",
            post(install).route_layer(middleware::from_fn_with_state(
                marketplace_api_limiter(),
                enforce_rate_limit,
            )),
        )
        .route(
            "/api/marketplace/uninstall",
            post(uninstall).route_layer(middleware::from_fn_with_state(
                marketplace_api_limiter(),
                enforce_rate_limit,
            )),
        )
        .route("/api/marketplace/load", get(load))
        .route(
            "/api/marketplace/enable",
            post(enable).route_layer(middleware::from_fn_with_state(
                marketplace_api_limiter(),
                enforce_rate_limit,
            )),
        )
        .route(
            "/api/marketplace/disable",
            post(disable).route_layer(middleware::from_fn_with_state(
                marketplace_api_limiter(),
                enforce_rate_limit,
            )),
        )
        .route(
            "/api/marketplace/disabled-builtins",
            get(disabled_builtins).route_layer(middleware::from_fn_with_state(
                marketplace_api_limiter(),
                enforce_rate_limit,
            )),
        )
        .layer(middleware::from_fn(marketplace_cors));
    Router::new()
        .merge(bridge)
        .route("/api/marketplace/connect", get(marketplace_connect))
        .route("/api/marketplace/callback", get(marketplace_callback))
        .route(
            "/api/marketplace/grant-token",
            get(grant_token).route_layer(middleware::from_fn_with_state(
                grant_token_limiter(),
                enforce_rate_limit,
            )),
        )
        .route(
            "/api/marketplace/install-redirect",
            get(install_redirect).route_layer(middleware::from_fn_with_state(
                install_limiter(),
                enforce_rate_limit,
            )),
        )
        .route(
            "/api/marketplace/status",
            get(status).route_layer(middleware::from_fn_with_state(
                marketplace_api_limiter(),
                enforce_rate_limit,
            )),
        )
        .route(
            "/api/marketplace/check-updates",
            get(check_updates).route_layer(middleware::from_fn_with_state(
                marketplace_api_limiter(),
                enforce_rate_limit,
            )),
        )
        .route("/api/marketplace/sideload", post(sideload))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marketplace_cors_reflects_origin() {
        let mut response = StatusCode::OK.into_response();
        let origin = HeaderValue::from_static("http://marketplace.local");
        apply_marketplace_cors(&mut response, &origin);
        assert_eq!(
            response.headers().get(header::ACCESS_CONTROL_ALLOW_ORIGIN),
            Some(&origin)
        );
        assert_eq!(
            response
                .headers()
                .get("access-control-allow-private-network")
                .and_then(|value| value.to_str().ok()),
            Some("true")
        );
    }

    #[test]
    fn registry_plugins_normalize_legacy_and_structured_entries() {
        let (plugins, ids) = normalize_registry_plugins(Some(&json!(["one", "two"])));
        assert_eq!(plugins, vec![("one".into(), true), ("two".into(), true)]);
        assert!(ids.contains("one"));
        let (plugins, ids) = normalize_registry_plugins(Some(&json!([
            {"id":"one","autoSeed":true},
            {"id":"two","autoSeed":false}
        ])));
        assert_eq!(plugins, vec![("one".into(), true), ("two".into(), false)]);
        assert!(ids.contains("two"));
    }

    #[test]
    fn registry_payload_order_is_preserved_for_signature_verification() {
        let payload = json!({"plugins":["one"],"issuedAt":"2026-01-01T00:00:00Z"});
        assert_eq!(
            payload.to_string(),
            r#"{"plugins":["one"],"issuedAt":"2026-01-01T00:00:00Z"}"#
        );
        assert!(!verify_registry_signature(&payload.to_string(), "AAAA"));
    }

    #[test]
    fn marketplace_token_is_signed_hs256_jwt() {
        std::env::set_var("BETTER_AUTH_SECRET", "test-marketplace-secret");
        let token = issue_marketplace_token("user-123").expect("token");
        let parts = token.split('.').collect::<Vec<_>>();
        assert_eq!(parts.len(), 3);
        let payload = BASE64URL.decode(parts[1]).expect("payload");
        let payload: Value = serde_json::from_slice(&payload).expect("json");
        assert_eq!(payload["scope"], "marketplace");
        assert_eq!(payload["sub"], "user-123");
        assert_eq!(payload["iss"], "worldwideview");
        assert_eq!(payload["aud"], "worldwideview-marketplace");
        assert!(payload["exp"].as_i64().unwrap() - payload["iat"].as_i64().unwrap() == 14_400);
    }

    #[test]
    fn credential_encryption_round_trips() {
        std::env::set_var("ENCRYPTION_MASTER_KEY", "test-master-key");
        let (version, salt, nonce, ciphertext) =
            encrypt_credential("secret-api-key").expect("encrypt");
        assert_eq!(version, "v1");
        assert_ne!(ciphertext, "secret-api-key");
        assert_eq!(
            decrypt_credential(&salt, &nonce, &ciphertext).expect("decrypt"),
            "secret-api-key"
        );
    }

    #[test]
    fn marketplace_redirect_hosts_are_allowlisted() {
        assert!(safe_redirect_host("http://localhost:3000/callback"));
        assert!(safe_redirect_host(
            "https://marketplace.worldwideview.dev/plugins"
        ));
        assert!(!safe_redirect_host("https://evil.example/callback"));
        assert!(!safe_redirect_host("javascript:alert(1)"));
    }

    // Mirrors upstream src/app/api/marketplace/pkce.spec.ts: __Host- prefixed
    // cookie names only in a secure (https-forwarded) context.
    #[test]
    fn pkce_cookie_names_use_host_prefix_only_over_https() {
        let plain = HeaderMap::new();
        let (state_name, verifier_name) = pkce_cookie_names(&plain);
        assert_eq!(state_name, "pkce_state");
        assert_eq!(verifier_name, "pkce_verifier");

        let mut https = HeaderMap::new();
        https.insert("x-forwarded-proto", HeaderValue::from_static("https"));
        let (state_name, verifier_name) = pkce_cookie_names(&https);
        assert_eq!(state_name, "__Host-pkce_state");
        assert_eq!(verifier_name, "__Host-pkce_verifier");
    }

    // Mirrors upstream pkce.spec.ts: secure cookie attributes on the PKCE
    // state/verifier cookies.
    #[test]
    fn pkce_cookie_sets_httponly_samesite_and_secure_flags() {
        let plain = pkce_cookie("pkce_state", "abc", false, 600)
            .to_str()
            .unwrap()
            .to_owned();
        assert!(plain.contains("HttpOnly"));
        assert!(plain.contains("SameSite=Lax"));
        assert!(plain.contains("Max-Age=600"));
        assert!(!plain.contains("Secure"));

        let secure = pkce_cookie("__Host-pkce_state", "abc", true, 600)
            .to_str()
            .unwrap()
            .to_owned();
        assert!(secure.contains("Secure"));
        assert!(secure.contains("HttpOnly"));
        assert!(secure.contains("SameSite=Lax"));
    }

    // Mirrors upstream pkce.spec.ts callback assertions: every redirect clears
    // both PKCE cookies (Max-Age=0) so state/verifier cannot be replayed, and
    // carries the expected query param.
    #[test]
    fn redirect_home_with_clears_both_pkce_cookies() {
        let mut headers = HeaderMap::new();
        headers.insert("x-forwarded-proto", HeaderValue::from_static("https"));
        let response = redirect_home_with(&[("error", "state_mismatch")], &headers);
        assert_eq!(response.status(), StatusCode::FOUND);
        let location = response
            .headers()
            .get(axum::http::header::LOCATION)
            .and_then(|v| v.to_str().ok())
            .unwrap_or_default()
            .to_owned();
        assert_eq!(location, "/?error=state_mismatch");
        let cookies = response
            .headers()
            .get_all(axum::http::header::SET_COOKIE)
            .iter()
            .map(|v| v.to_str().unwrap_or_default().to_owned())
            .collect::<Vec<_>>();
        assert_eq!(cookies.len(), 2);
        assert!(cookies
            .iter()
            .any(|c| c.starts_with("__Host-pkce_state=") && c.contains("Max-Age=0")));
        assert!(cookies
            .iter()
            .any(|c| c.starts_with("__Host-pkce_verifier=") && c.contains("Max-Age=0")));
    }

    // Mirrors upstream pkce.spec.ts connect assertions: PKCE parameters are
    // URL-safe random strings of the expected size, and the S256 challenge is
    // a base64url SHA-256 of the verifier.
    #[test]
    fn pkce_parameters_and_s256_challenge_shape() {
        let state = random_urlsafe(32);
        let verifier = random_urlsafe(64);
        assert_eq!(state.len(), 43); // 32 bytes -> 43 base64url chars (no padding)
        assert_eq!(verifier.len(), 86);
        assert!(state
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'));
        assert_ne!(state, random_urlsafe(32));
        let challenge = base64url(&Sha256::digest(verifier.as_bytes()));
        assert_eq!(challenge.len(), 43);
        assert!(challenge
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'));
    }

    // Mirrors upstream pkce.spec.ts callback cookie handling.
    #[test]
    fn cookie_value_parses_named_cookie() {
        let mut headers = HeaderMap::new();
        headers.insert(
            axum::http::header::COOKIE,
            HeaderValue::from_static("pkce_state=s1; other=x; pkce_verifier=v1"),
        );
        assert_eq!(cookie_value(&headers, "pkce_state"), Some("s1".into()));
        assert_eq!(cookie_value(&headers, "pkce_verifier"), Some("v1".into()));
        assert_eq!(cookie_value(&headers, "missing"), None);
    }

    // Mirrors upstream src/lib/marketplace/cors.test.ts: ANY origin is
    // reflected verbatim (wide-open for marketplace APIs), and the required
    // methods/headers/private-network/max-age values are set.
    #[test]
    fn marketplace_cors_reflects_any_origin_with_full_headers() {
        for origin in [
            "http://localhost:3001",
            "https://marketplace.worldwideview.dev",
            "http://192.0.2.53:3001",
            "http://10.0.0.5:8080",
            "http://evil.example",
        ] {
            let mut response = StatusCode::OK.into_response();
            apply_marketplace_cors(&mut response, &HeaderValue::from_str(origin).unwrap());
            let h = response.headers();
            assert_eq!(h.get(header::ACCESS_CONTROL_ALLOW_ORIGIN).unwrap(), origin);
            assert!(h
                .get(header::ACCESS_CONTROL_ALLOW_METHODS)
                .unwrap()
                .to_str()
                .unwrap()
                .contains("POST"));
            assert!(h
                .get(header::ACCESS_CONTROL_ALLOW_HEADERS)
                .unwrap()
                .to_str()
                .unwrap()
                .contains("Authorization"));
            assert_eq!(
                h.get("access-control-allow-private-network").unwrap(),
                "true"
            );
            assert_eq!(h.get(header::ACCESS_CONTROL_MAX_AGE).unwrap(), "86400");
        }
    }
}
