use crate::state::AppState;
use axum::http::{HeaderMap, Method, StatusCode};
use axum::response::Json;
use chrono::{Duration, Utc};
use hmac::{Hmac, KeyInit, Mac};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

const MAX_SIGNATURE_AGE_SECONDS: i64 = 300;

type HmacSha256 = Hmac<Sha256>;

pub fn unauthorized() -> (StatusCode, Json<Value>) {
    (
        StatusCode::UNAUTHORIZED,
        Json(json!({"error":"Unauthorized"})),
    )
}

fn parse_signature_header(header: &str) -> Option<(i64, String, String)> {
    let mut timestamp = None;
    let mut nonce = None;
    let mut signature = None;
    for part in header.split(',') {
        let (key, value) = part.split_once('=')?;
        match key {
            "t" => timestamp = value.parse::<i64>().ok(),
            "n" => nonce = Some(value.to_owned()),
            "sig" => signature = Some(value.to_owned()),
            _ => return None,
        }
    }
    if !header.ends_with(signature.as_deref()?) {
        return None;
    }
    Some((timestamp?, nonce?, signature?))
}

fn constant_time_eq_hex(left: &[u8], right_hex: &str) -> bool {
    let Ok(right) = hex::decode(right_hex) else {
        return false;
    };
    if left.len() != right.len() {
        return false;
    }
    left.iter()
        .zip(right.iter())
        .fold(0u8, |diff, (a, b)| diff | (a ^ b))
        == 0
}

fn fallback_check_and_record(state: &AppState, nonce: &str) -> bool {
    let now = Utc::now().timestamp_millis();
    let mut nonces = state
        .cross_service_nonce_fallback
        .write()
        .expect("cross-service fallback poisoned");
    nonces.retain(|_, expires_at| *expires_at > now);
    if nonces.contains_key(nonce) {
        return false;
    }
    nonces.insert(nonce.into(), now + MAX_SIGNATURE_AGE_SECONDS * 1000);
    true
}

async fn check_and_record_nonce(state: &AppState, nonce: &str) -> bool {
    let expires_at = Utc::now() + Duration::seconds(MAX_SIGNATURE_AGE_SECONDS);
    let Some(database) = state.database.as_ref() else {
        return fallback_check_and_record(state, nonce);
    };
    match wwv_persistence::insert_cross_service_nonce(database.pool(), nonce, expires_at).await {
        Ok(()) => {
            let _ = wwv_persistence::delete_expired_cross_service_nonces(database.pool()).await;
            true
        }
        Err(sqlx::Error::Database(error)) if error.code().as_deref() == Some("23505") => false,
        Err(_) => fallback_check_and_record(state, nonce),
    }
}

pub async fn verify_cross_service_request(
    state: &AppState,
    method: &Method,
    pathname: &str,
    headers: &HeaderMap,
    raw_body: &[u8],
) -> Result<(), (StatusCode, Json<Value>)> {
    let Ok(secret) = std::env::var("CROSS_SERVICE_SECRET") else {
        return Err(unauthorized());
    };
    let Some(header) = headers
        .get("x-service-signature")
        .and_then(|value| value.to_str().ok())
    else {
        return Err(unauthorized());
    };
    let Some((timestamp, nonce, provided_signature)) = parse_signature_header(header) else {
        return Err(unauthorized());
    };
    if (Utc::now().timestamp() - timestamp).abs() > MAX_SIGNATURE_AGE_SECONDS {
        return Err(unauthorized());
    }
    let body_hash = hex::encode(Sha256::digest(raw_body));
    let canonical = format!("{method}\n{pathname}\n{timestamp}\n{body_hash}");
    let mut mac = HmacSha256::new_from_slice(secret.as_bytes()).map_err(|_| unauthorized())?;
    mac.update(canonical.as_bytes());
    let expected = mac.finalize().into_bytes();
    if !constant_time_eq_hex(&expected, &provided_signature) {
        return Err(unauthorized());
    }
    if !check_and_record_nonce(state, &nonce).await {
        return Err(unauthorized());
    }
    Ok(())
}
