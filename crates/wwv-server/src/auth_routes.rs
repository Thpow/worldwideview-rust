use crate::marketplace_routes::{marketplace_cors, marketplace_plugin_ticket};
use crate::rate_limit::{enforce_rate_limit, key_verify_limiter};
use crate::resolve_server_edition;
use crate::state::AppState;
use aes_gcm::{aead::Aead, Aes256Gcm, KeyInit, Nonce};
use axum::extract::{Request, State};
use axum::http::{header, HeaderMap, HeaderValue, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Json, Response};
use axum::routing::{get, post};
use axum::{middleware, Router};
use base64::{
    engine::general_purpose::{STANDARD as BASE64_STANDARD, URL_SAFE_NO_PAD},
    Engine as _,
};
use chrono::{Duration, Utc};
use ed25519_dalek::{Signer, SigningKey};
use hmac::{Hmac, Mac};
use rand::RngCore;
use serde::Deserialize;
use serde_json::{json, Value};
use sha2::Sha256;
use std::collections::HashMap;
use wwv_persistence::{
    authenticate_password, create_session_with_metadata, create_user_with_password,
    delete_session_by_token, generate_better_auth_id, get_session_user, hash_password,
    hash_password_unchecked, verify_password,
};

#[derive(Debug)]
struct EmailCredentials {
    email: String,
    password: String,
    name: Option<String>,
    image: Option<String>,
    callback_url: Option<String>,
    remember_me: Option<bool>,
}

fn js_string_length(value: &str) -> usize {
    value.encode_utf16().count()
}

fn zod_type(value: &Value) -> &'static str {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
    }
}

fn validation_error(messages: Vec<String>) -> (StatusCode, Json<Value>) {
    error(
        StatusCode::BAD_REQUEST,
        "VALIDATION_ERROR",
        &messages.join("; "),
    )
}

fn admin_role_union_issue(object: &serde_json::Map<String, Value>, issues: &mut Vec<String>) {
    if let Some(role) = object.get("role") {
        let valid = role.is_string()
            || role
                .as_array()
                .is_some_and(|items| items.iter().all(Value::is_string));
        if !valid {
            issues.push("[body.role] Invalid input".to_owned());
        }
    } else {
        issues.push("[body.role] Invalid input".to_owned());
    }
}

fn js_coerce_number(text: &str) -> Option<f64> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Some(0.0);
    }
    if let Some(hex) = trimmed
        .strip_prefix("0x")
        .or_else(|| trimmed.strip_prefix("0X"))
    {
        return i64::from_str_radix(hex, 16).ok().map(|value| value as f64);
    }
    match trimmed {
        "Infinity" | "+Infinity" => return Some(f64::INFINITY),
        "-Infinity" => return Some(-f64::INFINITY),
        _ => {}
    }
    trimmed.parse::<f64>().ok().filter(|value| !value.is_nan())
}

fn js_coerce_string(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        Value::Number(number) => number.to_string(),
        Value::Bool(flag) => flag.to_string(),
        Value::Null => "null".to_owned(),
        Value::Array(items) => items
            .iter()
            .map(js_coerce_string)
            .collect::<Vec<_>>()
            .join(","),
        Value::Object(_) => "[object Object]".to_owned(),
    }
}

fn plain_message_error(status: StatusCode, message: &str) -> (StatusCode, Json<Value>) {
    (status, Json(json!({"message":message})))
}

fn js_date(value: chrono::DateTime<Utc>) -> Value {
    Value::String(wwv_persistence::format_js_timestamp(&value))
}

fn js_date_option(value: Option<chrono::DateTime<Utc>>) -> Value {
    value.map(js_date).unwrap_or(Value::Null)
}

fn optional_string(
    body: &serde_json::Map<String, Value>,
    key: &str,
    issues: &mut Vec<String>,
) -> Option<String> {
    match body.get(key) {
        None => None,
        Some(Value::String(value)) => Some(value.clone()),
        Some(value) => {
            issues.push(format!(
                "[body.{key}] Invalid input: expected string, received {}",
                zod_type(value)
            ));
            None
        }
    }
}

fn optional_bool(
    body: &serde_json::Map<String, Value>,
    key: &str,
    issues: &mut Vec<String>,
) -> Option<bool> {
    match body.get(key) {
        None => None,
        Some(Value::Bool(value)) => Some(*value),
        Some(value) => {
            issues.push(format!(
                "[body.{key}] Invalid input: expected boolean, received {}",
                zod_type(value)
            ));
            None
        }
    }
}

fn required_string_field(
    object: &serde_json::Map<String, Value>,
    key: &str,
    issues: &mut Vec<String>,
) -> Option<String> {
    match object.get(key) {
        None => {
            issues.push(format!(
                "[body.{key}] Invalid input: expected string, received undefined"
            ));
            None
        }
        Some(Value::String(value)) => Some(value.clone()),
        Some(value) => {
            issues.push(format!(
                "[body.{key}] Invalid input: expected string, received {}",
                zod_type(value)
            ));
            None
        }
    }
}

fn json_body_object(
    body: &Value,
) -> Result<&serde_json::Map<String, Value>, (StatusCode, Json<Value>)> {
    body.as_object().ok_or_else(|| {
        validation_error(vec![format!(
            "[body] Invalid input: expected object, received {}",
            zod_type(body)
        )])
    })
}

fn parse_email_credentials(
    body: &Option<Value>,
    sign_up: bool,
) -> Result<EmailCredentials, (StatusCode, Json<Value>)> {
    let Some(body) = body else {
        return Err(validation_error(vec![
            "[body] Invalid input: expected object, received undefined".to_owned(),
        ]));
    };
    let Some(object) = body.as_object() else {
        return Err(validation_error(vec![format!(
            "[body] Invalid input: expected object, received {}",
            zod_type(body)
        )]));
    };
    let mut issues = Vec::new();

    let name = if sign_up {
        if let Some(Value::String(value)) = object.get("name") {
            Some(value.clone())
        } else if let Some(value) = object.get("name") {
            if !value.is_null() {
                issues.push(format!(
                    "[body.name] Invalid input: expected string, received {}",
                    zod_type(value)
                ));
            }
            None
        } else {
            issues
                .push("[body.name] Invalid input: expected string, received undefined".to_owned());
            None
        }
    } else {
        None
    };
    let email = required_string_field(object, "email", &mut issues);
    if sign_up {
        if let Some(email) = email.as_deref() {
            if !valid_email(email) {
                issues.push("[body.email] Invalid email address".to_owned());
            }
        }
    }
    let password = required_string_field(object, "password", &mut issues);
    if sign_up {
        if let Some(password) = password.as_deref() {
            if password.is_empty() {
                issues.push(
                    "[body.password] Too small: expected string to have >=1 characters".to_owned(),
                );
            }
        }
    }
    let image = if sign_up {
        optional_string(object, "image", &mut issues)
    } else {
        None
    };
    let callback_url = optional_string(object, "callbackURL", &mut issues);
    let remember_me = optional_bool(object, "rememberMe", &mut issues);
    if !issues.is_empty() {
        return Err(validation_error(issues));
    }
    Ok(EmailCredentials {
        email: email.unwrap_or_default(),
        password: password.unwrap_or_default(),
        name,
        image,
        callback_url,
        remember_me,
    })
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

fn dont_remember_cookie_name(secure: bool) -> &'static str {
    if secure {
        "__Secure-better-auth.dont_remember"
    } else {
        "better-auth.dont_remember"
    }
}

fn better_auth_secret() -> String {
    std::env::var("BETTER_AUTH_SECRET").unwrap_or_else(|_| "dev-secret".to_owned())
}

fn sign_cookie_value(value: &str) -> String {
    type HmacSha256 = Hmac<Sha256>;
    let mut mac = <HmacSha256 as Mac>::new_from_slice(better_auth_secret().as_bytes())
        .expect("HMAC accepts arbitrary key lengths");
    mac.update(value.as_bytes());
    let signature = BASE64_STANDARD.encode(mac.finalize().into_bytes());
    format!("{value}.{signature}")
}

fn verify_cookie_value(value: &str) -> Option<String> {
    type HmacSha256 = Hmac<Sha256>;
    let (raw, signature) = value.rsplit_once('.')?;
    let expected = BASE64_STANDARD.decode(signature).ok()?;
    let mut mac = <HmacSha256 as Mac>::new_from_slice(better_auth_secret().as_bytes())
        .expect("HMAC accepts arbitrary key lengths");
    mac.update(raw.as_bytes());
    mac.verify_slice(&expected).ok()?;
    Some(raw.to_owned())
}

fn session_cookie_with_memory(token: &str, secure: bool, remember: bool) -> String {
    let signed = sign_cookie_value(token);
    format!(
        "{}={signed}; Path=/; HttpOnly; SameSite=Lax{}{}",
        session_cookie_name(secure),
        if remember { "; Max-Age=604800" } else { "" },
        if secure { "; Secure" } else { "" }
    )
}

fn session_cookie(token: &str, secure: bool) -> String {
    session_cookie_with_memory(token, secure, true)
}

fn dont_remember_cookie(secure: bool) -> String {
    format!(
        "{}={}; Path=/; HttpOnly; SameSite=Lax{}",
        dont_remember_cookie_name(secure),
        sign_cookie_value("true"),
        if secure { "; Secure" } else { "" }
    )
}

fn expired_dont_remember_cookie(secure: bool) -> String {
    format!(
        "{}=; Path=/; HttpOnly; SameSite=Lax; Max-Age=0{}",
        dont_remember_cookie_name(secure),
        if secure { "; Secure" } else { "" }
    )
}

fn wildcard_segment_match(pattern: &str, value: &str) -> bool {
    let pattern = pattern.as_bytes();
    let value = value.as_bytes();
    let (mut pattern_index, mut value_index) = (0usize, 0usize);
    let mut star = None;
    let mut star_value = 0usize;
    while value_index < value.len() {
        if pattern_index < pattern.len()
            && (pattern[pattern_index] == b'?' || pattern[pattern_index] == value[value_index])
        {
            pattern_index += 1;
            value_index += 1;
        } else if pattern_index < pattern.len() && pattern[pattern_index] == b'*' {
            star = Some(pattern_index);
            pattern_index += 1;
            star_value = value_index;
        } else if let Some(star_index) = star {
            pattern_index = star_index + 1;
            star_value += 1;
            value_index = star_value;
        } else {
            return false;
        }
    }
    while pattern_index < pattern.len() && pattern[pattern_index] == b'*' {
        pattern_index += 1;
    }
    pattern_index == pattern.len()
}

fn wildcard_segments_match(pattern: &[&str], value: &[&str]) -> bool {
    if pattern.is_empty() {
        return value.is_empty();
    }
    if pattern[0] == "**" {
        return (0..=value.len())
            .any(|skip| wildcard_segments_match(&pattern[1..], &value[skip..]));
    }
    !value.is_empty()
        && wildcard_segment_match(pattern[0], value[0])
        && wildcard_segments_match(&pattern[1..], &value[1..])
}

fn wildcard_match(pattern: &str, value: &str) -> bool {
    let pattern_segments: Vec<&str> = pattern.split('/').collect();
    let value_segments: Vec<&str> = value.split('/').collect();
    wildcard_segments_match(&pattern_segments, &value_segments)
}

fn normalized_origin(url: &str) -> Option<String> {
    let parsed = url::Url::parse(url).ok()?;
    let scheme = parsed.scheme();
    if scheme != "http" && scheme != "https" {
        return None;
    }
    let host = parsed.host_str()?;
    let mut origin = format!("{scheme}://{host}");
    if let Some(port) = parsed.port() {
        origin.push_str(&format!(":{port}"));
    }
    Some(origin)
}

fn url_parts(url: &str) -> Option<(String, Option<String>, Option<String>)> {
    let parsed = url::Url::parse(url).ok()?;
    let scheme = format!("{}:", parsed.scheme());
    let host = parsed.host_str().map(|host| {
        let mut host = host.to_owned();
        if let Some(port) = parsed.port() {
            host.push_str(&format!(":{port}"));
        }
        host
    });
    let origin = if parsed.scheme() == "http" || parsed.scheme() == "https" {
        host.as_ref().map(|host| format!("{}//{}", scheme, host))
    } else {
        None
    };
    Some((scheme, host, origin))
}

fn matches_origin_pattern(url: &str, pattern: &str) -> bool {
    if pattern.contains('*') || pattern.contains('?') {
        let Some((_, host, origin)) = url_parts(url) else {
            return false;
        };
        if pattern.contains("://") {
            return wildcard_match(pattern, origin.as_deref().unwrap_or(url));
        }
        return host.is_some_and(|host| wildcard_match(pattern, &host));
    }
    let Some((protocol, _, origin)) = url_parts(url) else {
        return false;
    };
    if protocol == "http:" || protocol == "https:" {
        return origin.as_deref() == Some(pattern);
    }
    url.starts_with(pattern)
}

fn configured_trusted_origins() -> Vec<String> {
    let mut origins = Vec::new();
    for key in [
        "NEXT_PUBLIC_APP_URL",
        "NEXT_PUBLIC_WEB_APP_URL",
        "NEXT_PUBLIC_MARKETPLACE_URL",
    ] {
        if let Ok(value) = std::env::var(key) {
            if !value.trim().is_empty() {
                origins.push(value);
            }
        }
    }
    let production = std::env::var("NODE_ENV").is_ok_and(|value| value == "production");
    let hosts = if production {
        vec!["localhost"]
    } else {
        vec!["localhost", "127.0.0.1"]
    };
    for host in hosts {
        for port in [3000, 3001, 3002] {
            origins.push(format!("http://{host}:{port}"));
        }
    }
    if let Ok(extra) = std::env::var("BETTER_AUTH_TRUSTED_ORIGINS") {
        origins.extend(
            extra
                .split(',')
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(str::to_owned),
        );
    }
    origins.sort();
    origins.dedup();
    origins
}

pub(crate) fn trusted_origin(headers: &HeaderMap, origin: &str) -> bool {
    let edition = resolve_server_edition();
    if edition == wwv_core::Edition::Local {
        return true;
    }
    let mut trusted = configured_trusted_origins();
    if let Some(host) = headers
        .get(header::HOST)
        .and_then(|value| value.to_str().ok())
    {
        if let Ok(url) = url::Url::parse(origin) {
            let mut origin_host = url.host_str().unwrap_or_default().to_owned();
            if let Some(port) = url.port() {
                origin_host.push_str(&format!(":{port}"));
            }
            if origin_host == host {
                trusted.push(origin.to_owned());
            }
        }
    }
    trusted
        .iter()
        .any(|pattern| matches_origin_pattern(origin, pattern))
}

fn auth_error_response(status: StatusCode, code: &str, message: &str) -> Response {
    error(status, code, message).into_response()
}

fn validate_better_auth_origin(headers: &HeaderMap) -> Result<(), (StatusCode, Json<Value>)> {
    let origin = headers
        .get(header::ORIGIN)
        .and_then(|value| value.to_str().ok())
        .filter(|value| !value.is_empty())
        .or_else(|| {
            headers
                .get(header::REFERER)
                .and_then(|value| value.to_str().ok())
        })
        .unwrap_or_default();
    if origin.is_empty() || origin == "null" {
        return Err(error(
            StatusCode::FORBIDDEN,
            "MISSING_OR_NULL_ORIGIN",
            "Missing or null Origin",
        ));
    }
    if !trusted_origin(headers, origin) {
        return Err(error(
            StatusCode::FORBIDDEN,
            "INVALID_ORIGIN",
            "Invalid origin",
        ));
    }
    Ok(())
}

fn enforce_form_csrf(headers: &HeaderMap) -> Result<(), (StatusCode, Json<Value>)> {
    if headers.contains_key(header::COOKIE) {
        return validate_better_auth_origin(headers);
    }
    let fetch_value = |name| {
        headers
            .get(name)
            .and_then(|value| value.to_str().ok())
            .unwrap_or_default()
    };
    let fetch_site = fetch_value("sec-fetch-site");
    let fetch_mode = fetch_value("sec-fetch-mode");
    let fetch_dest = fetch_value("sec-fetch-dest");
    if !fetch_site.trim().is_empty()
        || !fetch_mode.trim().is_empty()
        || !fetch_dest.trim().is_empty()
    {
        if fetch_site == "cross-site" && fetch_mode == "navigate" {
            return Err(error(
                StatusCode::FORBIDDEN,
                "CROSS_SITE_NAVIGATION_LOGIN_BLOCKED",
                "Cross-site navigation login blocked",
            ));
        }
        return validate_better_auth_origin(headers);
    }
    if headers.contains_key(header::ORIGIN) || headers.contains_key(header::REFERER) {
        return validate_better_auth_origin(headers);
    }
    Ok(())
}

fn js_truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(value) => *value,
        Value::Number(value) => value.as_f64().is_some_and(|number| number != 0.0),
        Value::String(value) => !value.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    }
}

fn invalid_trusted_url_response(label: &str) -> Response {
    let code = match label {
        "callbackURL" => "INVALID_CALLBACK_URL",
        "redirectURL" => "INVALID_REDIRECT_URL",
        "errorCallbackURL" => "INVALID_ERROR_CALLBACK_URL",
        "newUserCallbackURL" => "INVALID_NEW_USER_CALLBACK_URL",
        _ => "INVALID_URL",
    };
    auth_error_response(StatusCode::FORBIDDEN, code, &format!("Invalid {label}"))
}

fn validate_trusted_url_value(
    headers: &HeaderMap,
    value: &Value,
    label: &str,
) -> Result<(), Response> {
    if !js_truthy(value) {
        return Ok(());
    }
    let Value::String(url) = value else {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({
                "message": format!("Invalid {label}: expected a string")
            })),
        )
            .into_response());
    };
    if !trusted_callback_url(headers, url) {
        return Err(invalid_trusted_url_response(label));
    }
    Ok(())
}

fn query_values(query: &str) -> HashMap<String, Value> {
    let mut grouped: HashMap<String, Vec<String>> = HashMap::new();
    for (key, value) in url::form_urlencoded::parse(query.as_bytes()) {
        grouped
            .entry(key.into_owned())
            .or_default()
            .push(value.into_owned());
    }
    grouped
        .into_iter()
        .map(|(key, mut values)| {
            let value = if values.len() == 1 {
                Value::String(values.remove(0))
            } else {
                Value::Array(values.into_iter().map(Value::String).collect())
            };
            (key, value)
        })
        .collect()
}

fn raw_query_object(raw_query: &Option<String>) -> serde_json::Map<String, Value> {
    query_values(raw_query.as_deref().unwrap_or_default())
        .into_iter()
        .collect()
}

fn validate_query_string_field(
    query: &serde_json::Map<String, Value>,
    key: &str,
    required: bool,
) -> Result<Option<String>, (StatusCode, Json<Value>)> {
    match query.get(key) {
        None if required => Err(validation_error(vec![format!(
            "[query.{key}] Invalid input: expected string, received undefined"
        )])),
        None => Ok(None),
        Some(Value::String(value)) => Ok(Some(value.clone())),
        Some(value) => Err(validation_error(vec![format!(
            "[query.{key}] Invalid input: expected string, received {}",
            zod_type(value)
        )])),
    }
}

fn better_auth_dynamic_route(path: &str, prefix: &str) -> bool {
    path.strip_prefix(prefix)
        .is_some_and(|segment| !segment.is_empty() && !segment.contains('/'))
}

fn better_auth_get_route(path: &str) -> bool {
    matches!(
        path,
        "/api/ba/get-session"
            | "/api/ba/verify-email"
            | "/api/ba/list-sessions"
            | "/api/ba/delete-user/callback"
            | "/api/ba/list-accounts"
            | "/api/ba/ok"
            | "/api/ba/session"
            | "/api/ba/jwks"
            | "/api/ba/token"
            | "/api/ba/one-time-token/generate"
            | "/api/ba/organization/list"
            | "/api/ba/organization/get-full-organization"
            | "/api/ba/organization/list-members"
            | "/api/ba/organization/get-invitation"
            | "/api/ba/organization/list-invitations"
            | "/api/ba/organization/list-user-invitations"
            | "/api/ba/organization/get-active-member"
            | "/api/ba/organization/get-active-member-role"
            | "/api/ba/error"
            | "/api/ba/account-info"
            | "/api/ba/admin/list-users"
            | "/api/ba/admin/get-user"
            | "/api/ba/api-key/get"
            | "/api/ba/api-key/list"
    ) || better_auth_dynamic_route(path, "/api/ba/reset-password/")
        || better_auth_dynamic_route(path, "/api/ba/callback/")
}

fn better_auth_post_route_on_get_path(path: &str) -> bool {
    path == "/api/ba/get-session" || better_auth_dynamic_route(path, "/api/ba/callback/")
}

// better-call resolves exact methods before body parsing; unlike axum, GET does not imply HEAD.
fn better_auth_method_allowed(path: &str, method: &axum::http::Method) -> bool {
    let get_route = better_auth_get_route(path);
    match *method {
        axum::http::Method::GET => get_route,
        axum::http::Method::POST => !get_route || better_auth_post_route_on_get_path(path),
        _ => false,
    }
}

pub(crate) async fn better_auth_origin_guard(request: Request, next: Next) -> Response {
    if !request.uri().path().starts_with("/api/ba/") {
        return next.run(request).await;
    }
    if !better_auth_method_allowed(request.uri().path(), request.method()) {
        return StatusCode::NOT_FOUND.into_response();
    }
    let (parts, body) = request.into_parts();
    let path = parts.uri.path().to_owned();
    let method = parts.method.clone();
    let headers = parts.headers.clone();
    let query_string = parts.uri.query().unwrap_or_default().to_owned();
    let bytes = match axum::body::to_bytes(body, crate::routes::max_body_bytes()).await {
        Ok(bytes) => bytes,
        Err(_) => {
            return auth_error_response(
                StatusCode::INTERNAL_SERVER_ERROR,
                "INTERNAL_SERVER_ERROR",
                "Failed to read request body",
            )
        }
    };
    let parsed_body = match parse_better_auth_media_body(
        &headers,
        &bytes,
        better_auth_allows_form_media(&path),
    ) {
        Ok(body) => body,
        Err(err) => return err.into_response(),
    };
    let safe_method = matches!(
        method,
        axum::http::Method::GET | axum::http::Method::OPTIONS | axum::http::Method::HEAD
    );
    if !safe_method {
        if headers.contains_key(header::COOKIE) {
            if let Err(err) = validate_better_auth_origin(&headers) {
                return err.into_response();
            }
        }

        let query = query_values(&query_string);
        let body_callback = parsed_body
            .as_ref()
            .and_then(|body| body.get("callbackURL"))
            .filter(|value| js_truthy(value))
            .cloned();
        let callback_url = body_callback.or_else(|| query.get("callbackURL").cloned());
        if let Some(value) = callback_url {
            if let Err(response) = validate_trusted_url_value(&headers, &value, "callbackURL") {
                return response;
            }
        }
        for (field, label) in [
            ("redirectTo", "redirectURL"),
            ("errorCallbackURL", "errorCallbackURL"),
            ("newUserCallbackURL", "newUserCallbackURL"),
        ] {
            if let Some(value) = parsed_body
                .as_ref()
                .and_then(|body| body.get(field))
                .filter(|value| js_truthy(value))
            {
                if let Err(response) = validate_trusted_url_value(&headers, value, label) {
                    return response;
                }
            }
        }
    }
    next.run(Request::from_parts(parts, axum::body::Body::from(bytes)))
        .await
}

fn valid_relative_callback(url: &str) -> bool {
    if !url.starts_with('/')
        || url.starts_with("//")
        || url.starts_with("/\\")
        || url.starts_with("/%2f")
        || url.starts_with("/%5c")
    {
        return false;
    }
    let (path, query) = url.split_once('?').unwrap_or((url, ""));
    fn valid_chars(value: &str, extra: &str) -> bool {
        value.chars().all(|ch| {
            ch.is_ascii_alphanumeric()
                || matches!(ch, '_' | '-' | '.' | '+' | '/' | '@')
                || extra.contains(ch)
        })
    }
    valid_chars(path, "") && valid_chars(query, "=&%")
}

fn trusted_callback_url(headers: &HeaderMap, url: &str) -> bool {
    if valid_relative_callback(url) {
        return true;
    }
    if normalized_origin(url).is_none() {
        return false;
    }
    let mut trusted = configured_trusted_origins();
    if let Some(host) = headers
        .get(header::HOST)
        .and_then(|value| value.to_str().ok())
        .filter(|value| !value.is_empty())
    {
        let proto = headers
            .get("x-forwarded-proto")
            .and_then(|value| value.to_str().ok())
            .unwrap_or("http");
        trusted.push(format!("{proto}://{host}"));
    }
    if resolve_server_edition() == wwv_core::Edition::Local {
        if let Some(origin) = headers
            .get(header::ORIGIN)
            .and_then(|value| value.to_str().ok())
            .filter(|value| !value.is_empty() && *value != "null")
        {
            trusted.push(origin.to_owned());
        }
    } else if let Some(host) = headers
        .get(header::HOST)
        .and_then(|value| value.to_str().ok())
    {
        if let Ok(parsed) = url::Url::parse(url) {
            let mut url_host = parsed.host_str().unwrap_or_default().to_owned();
            if let Some(port) = parsed.port() {
                url_host.push_str(&format!(":{port}"));
            }
            if url_host == host {
                trusted.push(normalized_origin(url).unwrap_or_else(|| url.to_owned()));
            }
        }
    }
    trusted
        .iter()
        .any(|pattern| matches_origin_pattern(url, pattern))
}

fn invalid_callback_error() -> (StatusCode, Json<Value>) {
    error(
        StatusCode::FORBIDDEN,
        "INVALID_CALLBACK_URL",
        "Invalid callbackURL",
    )
}

fn valid_email(email: &str) -> bool {
    let Some((local, domain)) = email.split_once('@') else {
        return false;
    };
    if local.is_empty()
        || local.starts_with('.')
        || local.contains("..")
        || domain.is_empty()
        || email.matches('@').count() != 1
    {
        return false;
    }
    let mut local_chars = local.chars();
    let Some(last) = local_chars.next_back() else {
        return false;
    };
    if !(last.is_ascii_alphanumeric() || matches!(last, '_' | '+' | '-')) {
        return false;
    }
    if !local_chars
        .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '_' | '\'' | '+' | '-' | '.'))
    {
        return false;
    }
    let Some((labels, tld)) = domain.rsplit_once('.') else {
        return false;
    };
    if tld.len() < 2 || !tld.chars().all(|ch| ch.is_ascii_alphabetic()) {
        return false;
    }
    labels.split('.').all(|label| {
        let mut chars = label.chars();
        chars
            .next()
            .is_some_and(|first| first.is_ascii_alphanumeric())
            && chars.all(|ch| ch.is_ascii_alphanumeric() || ch == '-')
    })
}

fn request_session_metadata(headers: &HeaderMap) -> (Option<String>, Option<String>) {
    let forwarded = headers
        .get("x-forwarded-for")
        .and_then(|value| value.to_str().ok())
        .map(|value| {
            value
                .split(',')
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let mut ip = (forwarded.len() == 1)
        .then(|| {
            forwarded[0]
                .parse::<std::net::IpAddr>()
                .ok()
                .map(|ip| ip.to_string())
        })
        .flatten();
    if ip.is_none() && std::env::var("NODE_ENV").is_ok_and(|value| value != "production") {
        ip = Some("127.0.0.1".to_owned());
    }
    let user_agent = headers
        .get(header::USER_AGENT)
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    (ip, user_agent)
}

fn random_session_token() -> String {
    const CHARSET: &[u8] = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
    let mut rng = rand::rng();
    (0..32)
        .map(|_| {
            let index = rand::Rng::random_range(&mut rng, 0..CHARSET.len());
            CHARSET[index] as char
        })
        .collect()
}

fn better_auth_allows_form_media(path: &str) -> bool {
    path == "/api/ba/sign-in/email"
        || path == "/api/ba/sign-up/email"
        || path.starts_with("/api/ba/callback/")
}

fn parse_better_auth_media_body(
    headers: &HeaderMap,
    bytes: &axum::body::Bytes,
    allow_form: bool,
) -> Result<Option<Value>, (StatusCode, Json<Value>)> {
    let allowed = if allow_form {
        "application/x-www-form-urlencoded, application/json"
    } else {
        "application/json"
    };
    let content_type = headers
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default();
    let media_type = content_type
        .split(';')
        .next()
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase();
    if media_type.is_empty() {
        if bytes.is_empty() {
            return Ok(None);
        }
        return Err(error(
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
            "UNSUPPORTED_MEDIA_TYPE",
            &format!("Content-Type is required. Allowed types: {allowed}"),
        ));
    }
    let form_allowed = allow_form && media_type == "application/x-www-form-urlencoded";
    if media_type != "application/json" && !form_allowed {
        return Err(error(
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
            "UNSUPPORTED_MEDIA_TYPE",
            &format!("Content-Type \"{content_type}\" is not allowed. Allowed types: {allowed}"),
        ));
    }
    if bytes.is_empty() {
        return Ok(None);
    }
    if media_type == "application/json" {
        return serde_json::from_slice::<Value>(bytes)
            .map(Some)
            .map_err(|_| {
                error(
                    StatusCode::BAD_REQUEST,
                    "BAD_REQUEST",
                    "Invalid JSON in request body",
                )
            });
    }
    let mut object = serde_json::Map::new();
    for (key, value) in url::form_urlencoded::parse(bytes) {
        object.insert(key.into_owned(), Value::String(value.into_owned()));
    }
    Ok(Some(Value::Object(object)))
}

async fn sign_up_email(
    State(state): State<AppState>,
    headers: HeaderMap,
    body_bytes: axum::body::Bytes,
) -> Result<Response, (StatusCode, Json<Value>)> {
    let raw_body = parse_better_auth_media_body(&headers, &body_bytes, true)?;
    let body = parse_email_credentials(&raw_body, true)?;
    enforce_form_csrf(&headers)?;
    if resolve_server_edition() == wwv_core::Edition::Demo {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "EMAIL_PASSWORD_SIGN_UP_DISABLED",
            "Email and password sign up is not enabled",
        ));
    }
    if !valid_email(&body.email) {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "INVALID_EMAIL",
            "Invalid email",
        ));
    }
    if body.password.is_empty() {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "INVALID_PASSWORD",
            "Invalid password",
        ));
    }
    if js_string_length(&body.password) < 8 {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "PASSWORD_TOO_SHORT",
            "Password too short",
        ));
    }
    if js_string_length(&body.password) > 128 {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "PASSWORD_TOO_LONG",
            "Password too long",
        ));
    }
    let db = database(&state)?;
    let normalized_email = body.email.to_lowercase();
    let existing: Option<(String,)> = sqlx::query_as(r#"SELECT id FROM "user" WHERE email=$1"#)
        .bind(&normalized_email)
        .fetch_optional(db.pool())
        .await
        .map_err(|err| {
            error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "USER_LOOKUP_FAILED",
                &err.to_string(),
            )
        })?;
    if existing.is_some() {
        return Err(error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "USER_ALREADY_EXISTS_USE_ANOTHER_EMAIL",
            "User already exists. Use another email.",
        ));
    }
    let name = body
        .name
        .as_deref()
        .unwrap_or_else(|| normalized_email.split('@').next().unwrap_or("user"));
    let user = create_user_with_password(
        db.pool(),
        name,
        &normalized_email,
        &body.password,
        body.image.as_deref(),
    )
    .await
    .map_err(|err| error(StatusCode::BAD_REQUEST, "SIGN_UP_FAILED", &err.to_string()))?;
    let token = random_session_token();
    let remember = body.remember_me != Some(false);
    let (ip_address, user_agent) = request_session_metadata(&headers);
    create_session_with_metadata(
        db.pool(),
        &user.id,
        &token,
        Utc::now() + Duration::days(if remember { 7 } else { 1 }),
        ip_address.as_deref(),
        user_agent.as_deref(),
    )
    .await
    .map_err(|err| {
        error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "SESSION_CREATE_FAILED",
            &err.to_string(),
        )
    })?;
    let mut response = (
        StatusCode::OK,
        Json(json!({ "token": token, "user": user })),
    )
        .into_response();
    if let Ok(value) = HeaderValue::from_str(&session_cookie_with_memory(
        &token,
        state.secure_cookies,
        remember,
    )) {
        response.headers_mut().append(header::SET_COOKIE, value);
    }
    if !remember {
        if let Ok(value) = HeaderValue::from_str(&dont_remember_cookie(state.secure_cookies)) {
            response.headers_mut().append(header::SET_COOKIE, value);
        }
    }
    Ok(response)
}

async fn sign_in_email(
    State(state): State<AppState>,
    headers: HeaderMap,
    body_bytes: axum::body::Bytes,
) -> Result<Response, (StatusCode, Json<Value>)> {
    let raw_body = parse_better_auth_media_body(&headers, &body_bytes, true)?;
    let body = parse_email_credentials(&raw_body, false)?;
    enforce_form_csrf(&headers)?;
    if !valid_email(&body.email) {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "INVALID_EMAIL",
            "Invalid email",
        ));
    }
    let db = database(&state)?;
    if resolve_server_edition() == wwv_core::Edition::Demo {
        if let Some(secret) = std::env::var("WWV_DEMO_ADMIN_SECRET")
            .ok()
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty())
        {
            if let Err(error) = wwv_persistence::seed_demo_admin_if_needed(db.pool(), &secret).await
            {
                tracing::warn!(%error, "demo admin seeding failed");
            }
        }
    }
    let user_id = authenticate_password(db.pool(), &body.email, &body.password)
        .await
        .map_err(|_| {
            error(
                StatusCode::UNAUTHORIZED,
                "INVALID_EMAIL_OR_PASSWORD",
                "Invalid email or password",
            )
        })?;
    let banned: Option<(bool, Option<chrono::DateTime<Utc>>)> =
        sqlx::query_as(r#"SELECT banned,"banExpires" FROM "user" WHERE id=$1"#)
            .bind(&user_id)
            .fetch_optional(db.pool())
            .await
            .map_err(|err| {
                error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "USER_LOOKUP_FAILED",
                    &err.to_string(),
                )
            })?;
    if let Some((true, expires)) = banned {
        if expires.is_some_and(|expires| expires <= Utc::now()) {
            sqlx::query(r#"UPDATE "user" SET banned=FALSE,"banReason"=NULL,"banExpires"=NULL,"updatedAt"=now() WHERE id=$1"#)
                .bind(&user_id)
                .execute(db.pool())
                .await
                .ok();
        } else {
            return Err(error(
                StatusCode::FORBIDDEN,
                "BANNED_USER",
                "You have been banned from this application. Please contact support if you believe this is an error.",
            ));
        }
    }
    let token = random_session_token();
    let remember = body.remember_me != Some(false);
    let (ip_address, user_agent) = request_session_metadata(&headers);
    create_session_with_metadata(
        db.pool(),
        &user_id,
        &token,
        Utc::now() + Duration::days(if remember { 7 } else { 1 }),
        ip_address.as_deref(),
        user_agent.as_deref(),
    )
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
    let mut payload = json!({
        "redirect": body.callback_url.is_some(),
        "token": token,
        "user": user,
    });
    if let Some(callback_url) = body.callback_url.as_deref() {
        payload["url"] = json!(callback_url);
    }
    let mut response = (StatusCode::OK, Json(payload)).into_response();
    if let Ok(value) = HeaderValue::from_str(&session_cookie_with_memory(
        &token,
        state.secure_cookies,
        remember,
    )) {
        response.headers_mut().append(header::SET_COOKIE, value);
    }
    if !remember {
        if let Ok(value) = HeaderValue::from_str(&dont_remember_cookie(state.secure_cookies)) {
            response.headers_mut().append(header::SET_COOKIE, value);
        }
    }
    if let Some(callback_url) = body.callback_url.as_deref() {
        if let Ok(value) = HeaderValue::from_str(callback_url) {
            response.headers_mut().insert(header::LOCATION, value);
        }
    }
    Ok(response)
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

#[derive(sqlx::FromRow)]
struct SessionDetails {
    id: String,
    #[sqlx(rename = "userId")]
    user_id: String,
    token: String,
    #[sqlx(rename = "expiresAt")]
    expires_at: chrono::DateTime<Utc>,
    #[sqlx(rename = "ipAddress")]
    ip_address: Option<String>,
    #[sqlx(rename = "userAgent")]
    user_agent: Option<String>,
    #[sqlx(rename = "activeOrganizationId")]
    active_organization_id: Option<String>,
    #[sqlx(rename = "createdAt")]
    created_at: chrono::DateTime<Utc>,
    #[sqlx(rename = "updatedAt")]
    updated_at: chrono::DateTime<Utc>,
}

async fn get_session(
    State(state): State<AppState>,
    headers: HeaderMap,
    axum::extract::RawQuery(raw_query): axum::extract::RawQuery,
) -> Result<Response, (StatusCode, Json<Value>)> {
    let db = database(&state)?;
    let Some(token) = session_token_from_headers(&headers, state.secure_cookies) else {
        return Ok(Json(Value::Null).into_response());
    };
    let Some(user) = get_session_user(db.pool(), &token).await.ok().flatten() else {
        return Ok(Json(Value::Null).into_response());
    };
    let details: Option<SessionDetails> = sqlx::query_as(
        r#"SELECT id,"userId",token,"expiresAt","ipAddress","userAgent","activeOrganizationId","createdAt","updatedAt" FROM session WHERE token=$1"#,
    )
    .bind(&token)
    .fetch_optional(db.pool())
    .await
    .map_err(|err| {
        error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "SESSION_LOOKUP_FAILED",
            &err.to_string(),
        )
    })?;
    let Some(mut details) = details else {
        return Ok(Json(Value::Null).into_response());
    };
    let dont_remember = has_dont_remember_cookie(&headers, state.secure_cookies);
    let query = raw_query_object(&raw_query);
    let disable_refresh = query.get("disableRefresh").is_some_and(js_truthy);
    let session_expires_in = Duration::days(7);
    let update_age = Duration::days(1);
    let should_refresh = details.expires_at - session_expires_in + update_age <= Utc::now();
    if should_refresh && !dont_remember && !disable_refresh {
        sqlx::query(r#"UPDATE session SET "expiresAt"=$2,"updatedAt"=now() WHERE token=$1"#)
            .bind(&token)
            .bind(Utc::now() + session_expires_in)
            .execute(db.pool())
            .await
            .map_err(|err| {
                error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "SESSION_UPDATE_FAILED",
                    &err.to_string(),
                )
            })?;
        details = sqlx::query_as(
            r#"SELECT id,"userId",token,"expiresAt","ipAddress","userAgent","activeOrganizationId","createdAt","updatedAt" FROM session WHERE token=$1"#,
        )
        .bind(&token)
        .fetch_one(db.pool())
        .await
        .map_err(|err| {
            error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "SESSION_LOOKUP_FAILED",
                &err.to_string(),
            )
        })?;
    }
    let jwt = issue_session_jwt(db, &user).await?;
    let mut response = Json(json!({
        "session": {
            "id": details.id,
            "userId": details.user_id,
            "token": details.token,
            "expiresAt": js_date(details.expires_at),
            "ipAddress": details.ip_address,
            "userAgent": details.user_agent,
            "activeOrganizationId": details.active_organization_id,
            "createdAt": js_date(details.created_at),
            "updatedAt": js_date(details.updated_at),
        },
        "user": user,
    }))
    .into_response();
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
        .headers_mut()
        .insert(header::PRAGMA, HeaderValue::from_static("no-cache"));
    if should_refresh && !dont_remember && !disable_refresh {
        if let Ok(value) = HeaderValue::from_str(&session_cookie_with_memory(
            &token,
            state.secure_cookies,
            true,
        )) {
            response.headers_mut().append(header::SET_COOKIE, value);
        }
    }
    if let Ok(value) = HeaderValue::from_str(&jwt) {
        response.headers_mut().insert("set-auth-jwt", value);
        response.headers_mut().insert(
            "access-control-expose-headers",
            HeaderValue::from_static("set-auth-jwt"),
        );
    }
    Ok(response)
}

async fn post_get_session_without_defer() -> (StatusCode, Json<Value>) {
    error(
        StatusCode::METHOD_NOT_ALLOWED,
        "METHOD_NOT_ALLOWED_DEFER_SESSION_REQUIRED",
        "POST method requires deferSessionRefresh to be enabled in session config",
    )
}

async fn sign_out(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Response, (StatusCode, Json<Value>)> {
    let db = database(&state)?;
    if let Some(token) = session_token_from_headers(&headers, state.secure_cookies) {
        delete_session_by_token(db.pool(), &token).await.ok();
    }
    let clear = format!(
        "{}=; Path=/; HttpOnly; SameSite=Lax; Max-Age=0{}",
        session_cookie_name(state.secure_cookies),
        if state.secure_cookies { "; Secure" } else { "" }
    );
    let mut response = (StatusCode::OK, Json(json!({"success":true}))).into_response();
    if let Ok(value) = HeaderValue::from_str(&clear) {
        response.headers_mut().append(header::SET_COOKIE, value);
    }
    if let Ok(value) = HeaderValue::from_str(&expired_dont_remember_cookie(state.secure_cookies)) {
        response.headers_mut().append(header::SET_COOKIE, value);
    }
    Ok(response)
}

pub async fn authenticate_session_user(
    state: &AppState,
    headers: &HeaderMap,
) -> Option<wwv_persistence::User> {
    let db = state.database.as_ref()?;
    let token = session_token_from_headers(headers, state.secure_cookies)?;
    get_session_user(db.pool(), &token).await.ok().flatten()
}

pub async fn authenticate_session(state: &AppState, headers: &HeaderMap) -> Option<String> {
    authenticate_session_user(state, headers)
        .await
        .map(|user| user.id)
}

/// Resolve the request user using upstream entity-route precedence: active
/// session first, then Bearer API-key fallback. Returns `(user_id, key_id)`.
pub async fn authenticate_request(
    state: &AppState,
    headers: &HeaderMap,
) -> Option<(String, Option<String>)> {
    let db = state.database.as_ref()?;
    if let Some(token) = session_token_from_headers(headers, state.secure_cookies) {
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
        let kid = generate_better_auth_id();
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
    let Some(token) = session_token_from_headers(&headers, state.secure_cookies) else {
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

#[derive(sqlx::FromRow)]
struct BetterAuthApiKey {
    id: String,
    #[sqlx(rename = "userId")]
    user_id: Option<String>,
    #[sqlx(rename = "organizationId")]
    organization_id: Option<String>,
    #[sqlx(rename = "configId")]
    config_id: String,
    name: Option<String>,
    key: String,
    start: Option<String>,
    prefix: Option<String>,
    metadata: Option<String>,
    #[sqlx(rename = "expiresAt")]
    expires_at: Option<chrono::DateTime<Utc>>,
    remaining: Option<i32>,
    #[sqlx(rename = "refillAmount")]
    refill_amount: Option<i32>,
    #[sqlx(rename = "refillInterval")]
    refill_interval: Option<i32>,
    #[sqlx(rename = "rateLimitEnabled")]
    rate_limit_enabled: bool,
    #[sqlx(rename = "rateLimitTimeWindow")]
    rate_limit_time_window: Option<i32>,
    #[sqlx(rename = "rateLimitMax")]
    rate_limit_max: Option<i32>,
    permissions: Option<String>,
    enabled: bool,
    #[sqlx(rename = "createdAt")]
    created_at: chrono::DateTime<Utc>,
    #[sqlx(rename = "updatedAt")]
    updated_at: chrono::DateTime<Utc>,
    #[sqlx(rename = "lastUsedAt")]
    last_used_at: Option<chrono::DateTime<Utc>>,
    #[sqlx(rename = "referenceId")]
    reference_id: Option<String>,
    #[sqlx(rename = "lastRefillAt")]
    last_refill_at: Option<chrono::DateTime<Utc>>,
    #[sqlx(rename = "lastRequest")]
    last_request: Option<chrono::DateTime<Utc>>,
    #[sqlx(rename = "requestCount")]
    request_count: i32,
}

impl std::fmt::Debug for BetterAuthApiKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BetterAuthApiKey")
            .field("id", &self.id)
            .field("user_id", &self.user_id)
            .field("organization_id", &self.organization_id)
            .field("key", &"[redacted]")
            .finish_non_exhaustive()
    }
}

const API_KEY_SELECT: &str = r#"SELECT id,"userId","organizationId","configId",name,key,start,prefix,metadata,"expiresAt",remaining,"refillAmount","refillInterval","rateLimitEnabled","rateLimitTimeWindow","rateLimitMax",permissions,enabled,"createdAt","updatedAt","lastUsedAt","referenceId","lastRefillAt","lastRequest","requestCount" FROM "apiKey""#;

fn api_key_error(status: StatusCode, code: &str) -> (StatusCode, Json<Value>) {
    let message = match code {
        "INVALID_METADATA_TYPE" => "metadata must be an object or undefined",
        "REFILL_AMOUNT_AND_INTERVAL_REQUIRED" => {
            "refillAmount is required when refillInterval is provided"
        }
        "REFILL_INTERVAL_AND_AMOUNT_REQUIRED" => {
            "refillInterval is required when refillAmount is provided"
        }
        "UNAUTHORIZED_SESSION" => "Unauthorized or invalid session",
        "KEY_NOT_FOUND" => "API Key not found",
        "KEY_DISABLED" => "API Key is disabled",
        "KEY_EXPIRED" => "API Key has expired",
        "USAGE_EXCEEDED" => "API Key has reached its usage limit",
        "EXPIRES_IN_IS_TOO_SMALL" => "The expiresIn is smaller than the predefined minimum value.",
        "EXPIRES_IN_IS_TOO_LARGE" => "The expiresIn is larger than the predefined maximum value.",
        "INVALID_PREFIX_LENGTH" => "The prefix length is either too large or too small.",
        "INVALID_NAME_LENGTH" => "The name length is either too large or too small.",
        "METADATA_DISABLED" => "Metadata is disabled.",
        "RATE_LIMIT_EXCEEDED" => "Rate limit exceeded.",
        "NO_VALUES_TO_UPDATE" => "No values to update.",
        "INVALID_API_KEY" => "Invalid API key.",
        "SERVER_ONLY_PROPERTY" => {
            "The property you're trying to set can only be set from the server auth instance only."
        }
        _ => "API key request failed",
    };
    (status, Json(json!({"code":code,"message":message})))
}

fn parse_json_field(raw: Option<&str>) -> Value {
    raw.and_then(|value| serde_json::from_str(value).ok())
        .unwrap_or(Value::Null)
}

fn api_key_json(row: &BetterAuthApiKey, plaintext_key: Option<&str>) -> Value {
    let mut value = json!({
        "id": row.id,
        "configId": row.config_id,
        "createdAt": js_date(row.created_at),
        "updatedAt": js_date(row.updated_at),
        "name": row.name,
        "prefix": row.prefix,
        "start": row.start,
        "enabled": row.enabled,
        "expiresAt": js_date_option(row.expires_at),
        "referenceId": row.reference_id.clone().or_else(|| row.user_id.clone()).or_else(|| row.organization_id.clone()),
        "lastRefillAt": js_date_option(row.last_refill_at),
        "lastRequest": js_date_option(row.last_request.or(row.last_used_at)),
        "metadata": parse_json_field(row.metadata.as_deref()),
        "rateLimitMax": row.rate_limit_max,
        "rateLimitTimeWindow": row.rate_limit_time_window,
        "remaining": row.remaining,
        "refillAmount": row.refill_amount,
        "refillInterval": row.refill_interval,
        "rateLimitEnabled": row.rate_limit_enabled,
        "requestCount": row.request_count,
        "permissions": parse_json_field(row.permissions.as_deref())
    });
    if let Some(key) = plaintext_key {
        value["key"] = json!(key);
    }
    value
}

fn random_api_key(prefix: Option<&str>) -> String {
    const LETTERS: &[u8] = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";
    let mut bytes = [0u8; 64];
    rand::rng().fill_bytes(&mut bytes);
    let body: String = bytes
        .iter()
        .map(|byte| LETTERS[(*byte as usize) % LETTERS.len()] as char)
        .collect();
    format!("{}{}", prefix.unwrap_or_default(), body)
}

fn hash_api_key(key: &str) -> String {
    use sha2::{Digest, Sha256};
    URL_SAFE_NO_PAD.encode(Sha256::digest(key.as_bytes()))
}

async fn require_api_key_session(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<String, (StatusCode, Json<Value>)> {
    authenticate_session(state, headers)
        .await
        .ok_or_else(|| api_key_error(StatusCode::UNAUTHORIZED, "UNAUTHORIZED_SESSION"))
}

async fn require_standard_session(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<String, (StatusCode, Json<Value>)> {
    authenticate_session(state, headers)
        .await
        .ok_or_else(|| error(StatusCode::UNAUTHORIZED, "UNAUTHORIZED", "Unauthorized"))
}

async fn fetch_api_key_by_id(
    pool: &sqlx::PgPool,
    id: &str,
) -> Result<Option<BetterAuthApiKey>, sqlx::Error> {
    sqlx::query_as::<_, BetterAuthApiKey>(&format!("{API_KEY_SELECT} WHERE id=$1"))
        .bind(id)
        .fetch_optional(pool)
        .await
}

async fn fetch_api_key_by_hash(
    pool: &sqlx::PgPool,
    hash: &str,
) -> Result<Option<BetterAuthApiKey>, sqlx::Error> {
    sqlx::query_as::<_, BetterAuthApiKey>(&format!("{API_KEY_SELECT} WHERE key=$1"))
        .bind(hash)
        .fetch_optional(pool)
        .await
}

async fn delete_expired_api_keys(pool: &sqlx::PgPool) {
    let _ = sqlx::query(
        r#"DELETE FROM "apiKey" WHERE "expiresAt" IS NOT NULL AND "expiresAt" < now()"#,
    )
    .execute(pool)
    .await;
}

fn validate_create_api_key_schema(body: &Value) -> Vec<String> {
    let mut issues = Vec::new();
    for key in ["configId", "name"] {
        if let Some(value) = body.get(key) {
            if !value.is_string() {
                issues.push(format!(
                    "[body.{key}] Invalid input: expected string, received {}",
                    zod_type(value)
                ));
            }
        }
    }
    if let Some(value) = body.get("expiresIn") {
        if !value.is_null() {
            if !value.is_number() {
                issues.push(format!(
                    "[body.expiresIn] Invalid input: expected number, received {}",
                    zod_type(value)
                ));
            } else if value.as_f64().is_some_and(|number| number < 1.0) {
                issues.push("[body.expiresIn] Too small: expected number to be >=1".to_owned());
            }
        }
    }
    if let Some(value) = body.get("prefix") {
        if !value.is_string() {
            issues.push(format!(
                "[body.prefix] Invalid input: expected string, received {}",
                zod_type(value)
            ));
        } else if !value
            .as_str()
            .unwrap_or_default()
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '-')
        {
            issues.push(
                "[body.prefix] Invalid prefix format, must be alphanumeric and contain only underscores and hyphens."
                    .to_owned(),
            );
        }
    }
    if let Some(value) = body.get("remaining") {
        if !value.is_null() {
            if !value.is_number() {
                issues.push(format!(
                    "[body.remaining] Invalid input: expected number, received {}",
                    zod_type(value)
                ));
            } else if value.as_f64().is_some_and(|number| number < 0.0) {
                issues.push("[body.remaining] Too small: expected number to be >=0".to_owned());
            }
        }
    }
    for (key, minimum) in [
        ("refillAmount", Some(1.0)),
        ("refillInterval", None),
        ("rateLimitTimeWindow", None),
        ("rateLimitMax", None),
    ] {
        if let Some(value) = body.get(key) {
            if !value.is_number() {
                issues.push(format!(
                    "[body.{key}] Invalid input: expected number, received {}",
                    zod_type(value)
                ));
            } else if minimum
                .is_some_and(|minimum| value.as_f64().is_some_and(|number| number < minimum))
            {
                let minimum = minimum.unwrap_or_default();
                issues.push(format!(
                    "[body.{key}] Too small: expected number to be >={minimum}"
                ));
            }
        }
    }
    if let Some(value) = body.get("rateLimitEnabled") {
        if !value.is_boolean() {
            issues.push(format!(
                "[body.rateLimitEnabled] Invalid input: expected boolean, received {}",
                zod_type(value)
            ));
        }
    }
    if let Some(value) = body.get("permissions") {
        if !value.is_object() {
            issues.push(format!(
                "[body.permissions] Invalid input: expected record, received {}",
                zod_type(value)
            ));
        } else {
            for (permission, actions) in value.as_object().into_iter().flatten() {
                if !actions.is_array() {
                    issues.push(format!(
                        "[body.permissions.{permission}] Invalid input: expected array, received {}",
                        zod_type(actions)
                    ));
                } else {
                    for (index, action) in actions.as_array().into_iter().flatten().enumerate() {
                        if !action.is_string() {
                            issues.push(format!(
                                "[body.permissions.{permission}.{index}] Invalid input: expected string, received {}",
                                zod_type(action)
                            ));
                        }
                    }
                }
            }
        }
    }
    issues
}

fn validate_key_lifetime(
    body: &Value,
) -> Result<Option<chrono::DateTime<Utc>>, (StatusCode, Json<Value>)> {
    let Some(expires_in) = body.get("expiresIn") else {
        return Ok(None);
    };
    if expires_in.is_null() {
        return Ok(None);
    }
    let seconds = expires_in
        .as_f64()
        .ok_or_else(|| api_key_error(StatusCode::BAD_REQUEST, "EXPIRES_IN_IS_TOO_SMALL"))?;
    let days = seconds / 86_400.0;
    if days < 1.0 {
        return Err(api_key_error(
            StatusCode::BAD_REQUEST,
            "EXPIRES_IN_IS_TOO_SMALL",
        ));
    }
    if days > 365.0 {
        return Err(api_key_error(
            StatusCode::BAD_REQUEST,
            "EXPIRES_IN_IS_TOO_LARGE",
        ));
    }
    Ok(Some(
        Utc::now() + Duration::milliseconds((seconds * 1000.0) as i64),
    ))
}

fn server_only_property_present(body: &Value) -> bool {
    [
        "refillAmount",
        "refillInterval",
        "rateLimitMax",
        "rateLimitTimeWindow",
        "rateLimitEnabled",
        "permissions",
    ]
    .iter()
    .any(|field| body.get(*field).is_some())
        || body.get("remaining").is_some_and(|value| !value.is_null())
}

async fn create_better_auth_api_key(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let schema_issues = validate_create_api_key_schema(&body);
    if !schema_issues.is_empty() {
        return Err(validation_error(schema_issues));
    }
    if server_only_property_present(&body) {
        return Err(api_key_error(
            StatusCode::BAD_REQUEST,
            "SERVER_ONLY_PROPERTY",
        ));
    }
    if body.get("userId").is_some() {
        return Err(api_key_error(
            StatusCode::UNAUTHORIZED,
            "UNAUTHORIZED_SESSION",
        ));
    }
    let db = database(&state)?;
    let user_id = require_api_key_session(&state, &headers).await?;
    if body.get("metadata").is_some_and(|value| !value.is_null()) {
        return Err(api_key_error(StatusCode::BAD_REQUEST, "METADATA_DISABLED"));
    }
    let name = body.get("name").and_then(Value::as_str);
    if let Some(name) = name {
        if js_string_length(name) < 1 || js_string_length(name) > 32 {
            return Err(api_key_error(
                StatusCode::BAD_REQUEST,
                "INVALID_NAME_LENGTH",
            ));
        }
    }
    let prefix = body.get("prefix").and_then(Value::as_str);
    if let Some(prefix) = prefix {
        if js_string_length(prefix) < 1 || js_string_length(prefix) > 32 {
            return Err(api_key_error(
                StatusCode::BAD_REQUEST,
                "INVALID_PREFIX_LENGTH",
            ));
        }
    }
    let expires_at = validate_key_lifetime(&body)?;
    delete_expired_api_keys(db.pool()).await;
    let plaintext = random_api_key(prefix);
    let hashed = hash_api_key(&plaintext);
    let id = generate_better_auth_id();
    let start = plaintext.chars().take(6).collect::<String>();
    sqlx::query(
        r#"INSERT INTO "apiKey" (id,"userId","configId",name,key,start,prefix,"expiresAt",remaining,"refillAmount","refillInterval","rateLimitEnabled","rateLimitTimeWindow","rateLimitMax",permissions,enabled,"referenceId","requestCount") VALUES ($1,$2,'default',$3,$4,$5,$6,$7,NULL,NULL,NULL,TRUE,86400000,10,NULL,TRUE,$2,0)"#,
    )
    .bind(&id)
    .bind(&user_id)
    .bind(name)
    .bind(&hashed)
    .bind(&start)
    .bind(prefix)
    .bind(expires_at)
    .execute(db.pool())
    .await
    .map_err(|err| error(StatusCode::INTERNAL_SERVER_ERROR, "API_KEY_CREATE_FAILED", &err.to_string()))?;
    let row = fetch_api_key_by_id(db.pool(), &id)
        .await
        .map_err(|err| {
            error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "API_KEY_LOOKUP_FAILED",
                &err.to_string(),
            )
        })?
        .ok_or_else(|| api_key_error(StatusCode::NOT_FOUND, "KEY_NOT_FOUND"))?;
    Ok(Json(api_key_json(&row, Some(&plaintext))))
}

async fn get_better_auth_api_key(
    State(state): State<AppState>,
    headers: HeaderMap,
    axum::extract::RawQuery(raw_query): axum::extract::RawQuery,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let query = raw_query_object(&raw_query);
    let id = validate_query_string_field(&query, "id", true)?;
    validate_query_string_field(&query, "configId", false)?;
    let db = database(&state)?;
    let user_id = require_standard_session(&state, &headers).await?;
    let id = id.unwrap_or_default();
    delete_expired_api_keys(db.pool()).await;
    let row = fetch_api_key_by_id(db.pool(), &id)
        .await
        .map_err(|err| {
            error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "API_KEY_LOOKUP_FAILED",
                &err.to_string(),
            )
        })?
        .ok_or_else(|| api_key_error(StatusCode::NOT_FOUND, "KEY_NOT_FOUND"))?;
    if row.reference_id.as_deref() != Some(user_id.as_str())
        && row.user_id.as_deref() != Some(user_id.as_str())
    {
        return Err(api_key_error(StatusCode::NOT_FOUND, "KEY_NOT_FOUND"));
    }
    Ok(Json(api_key_json(&row, None)))
}

async fn list_better_auth_api_keys(
    State(state): State<AppState>,
    headers: HeaderMap,
    axum::extract::RawQuery(raw_query): axum::extract::RawQuery,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let raw = raw_query_object(&raw_query);
    for key in [
        "configId",
        "organizationId",
        "limit",
        "offset",
        "sortBy",
        "sortDirection",
    ] {
        validate_query_string_field(&raw, key, false)?;
    }
    let mut numeric_issues = Vec::new();
    for key in ["limit", "offset"] {
        if let Some(text) = raw.get(key).and_then(Value::as_str) {
            match js_coerce_number(text) {
                None => numeric_issues.push(format!(
                    "[query.{key}] Invalid input: expected number, received NaN"
                )),
                Some(number) if number.fract() != 0.0 => numeric_issues.push(format!(
                    "[query.{key}] Invalid input: expected int, received number"
                )),
                Some(number) if number < 0.0 => numeric_issues.push(format!(
                    "[query.{key}] Too small: expected number to be >=0"
                )),
                _ => {}
            }
        }
    }
    if let Some(direction) = raw.get("sortDirection").and_then(Value::as_str) {
        if direction != "asc" && direction != "desc" {
            numeric_issues.push(
                "[query.sortDirection] Invalid option: expected one of \"asc\"|\"desc\"".to_owned(),
            );
        }
    }
    if !numeric_issues.is_empty() {
        return Err(validation_error(numeric_issues));
    }
    let query: std::collections::HashMap<String, String> = raw
        .iter()
        .filter_map(|(key, value)| value.as_str().map(|v| (key.clone(), v.to_owned())))
        .collect();
    let db = database(&state)?;
    let user_id = require_standard_session(&state, &headers).await?;
    delete_expired_api_keys(db.pool()).await;
    let mut rows = sqlx::query_as::<_, BetterAuthApiKey>(&format!(
        "{API_KEY_SELECT} WHERE COALESCE(\"referenceId\",\"userId\")=$1"
    ))
    .bind(&user_id)
    .fetch_all(db.pool())
    .await
    .map_err(|err| {
        error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "API_KEY_LOOKUP_FAILED",
            &err.to_string(),
        )
    })?;
    let descending = query
        .get("sortDirection")
        .is_some_and(|value| value == "desc");
    match query.get("sortBy").map(String::as_str) {
        Some("name") => rows.sort_by(|a, b| a.name.cmp(&b.name)),
        Some("expiresAt") => rows.sort_by(|a, b| a.expires_at.cmp(&b.expires_at)),
        _ => rows.sort_by(|a, b| a.created_at.cmp(&b.created_at)),
    }
    if descending {
        rows.reverse();
    }
    let total = rows.len();
    let offset = query
        .get("offset")
        .and_then(|v| js_coerce_number(v))
        .filter(|v| v.is_finite() && *v >= 0.0)
        .map(|v| v as usize);
    let limit = query
        .get("limit")
        .and_then(|v| js_coerce_number(v))
        .filter(|v| v.is_finite() && *v >= 0.0)
        .map(|v| v as usize);
    let offset_value = offset.unwrap_or(0).min(rows.len());
    let rows = rows.split_off(offset_value);
    let rows = if let Some(limit) = limit {
        rows.into_iter().take(limit).collect::<Vec<_>>()
    } else {
        rows
    };
    Ok(Json(json!({
        "apiKeys": rows.iter().map(|row| api_key_json(row,None)).collect::<Vec<_>>(),
        "total": total,
        "limit": limit,
        "offset": offset
    })))
}

async fn update_better_auth_api_key(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let object = json_body_object(&body)?;
    let mut issues = Vec::new();
    optional_string(object, "configId", &mut issues);
    let key_id_value = required_string_field(object, "keyId", &mut issues);
    optional_string(object, "name", &mut issues);
    optional_bool(object, "enabled", &mut issues);
    optional_bool(object, "rateLimitEnabled", &mut issues);
    for (key, nullable) in [
        ("remaining", false),
        ("refillAmount", false),
        ("refillInterval", false),
        ("expiresIn", true),
        ("rateLimitTimeWindow", false),
        ("rateLimitMax", false),
    ] {
        if let Some(value) = object.get(key) {
            if nullable && value.is_null() {
            } else if !value.is_number() {
                issues.push(format!(
                    "[body.{key}] Invalid input: expected number, received {}",
                    zod_type(value)
                ));
            } else if (key == "remaining" || key == "expiresIn")
                && value.as_f64().is_some_and(|number| number < 1.0)
            {
                issues.push(format!("[body.{key}] Too small: expected number to be >=1"));
            }
        }
    }
    if !issues.is_empty() {
        return Err(validation_error(issues));
    }
    let db = database(&state)?;
    let user_id = require_api_key_session(&state, &headers).await?;
    if let Some(value) = object.get("userId") {
        let coerced = match value {
            Value::String(text) => text.clone(),
            Value::Number(number) => number.to_string(),
            Value::Bool(flag) => flag.to_string(),
            Value::Null => "null".to_owned(),
            Value::Array(items) => items
                .iter()
                .map(js_coerce_string)
                .collect::<Vec<_>>()
                .join(","),
            Value::Object(_) => "[object Object]".to_owned(),
        };
        if coerced != user_id {
            return Err(api_key_error(
                StatusCode::UNAUTHORIZED,
                "UNAUTHORIZED_SESSION",
            ));
        }
    }
    if server_only_property_present(&body) || body.get("permissions").is_some() {
        return Err(api_key_error(
            StatusCode::BAD_REQUEST,
            "SERVER_ONLY_PROPERTY",
        ));
    }
    let key_id = key_id_value.as_deref().unwrap_or_default();
    let row = fetch_api_key_by_id(db.pool(), key_id)
        .await
        .map_err(|err| {
            error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "API_KEY_LOOKUP_FAILED",
                &err.to_string(),
            )
        })?
        .ok_or_else(|| api_key_error(StatusCode::NOT_FOUND, "KEY_NOT_FOUND"))?;
    if row.reference_id.as_deref() != Some(user_id.as_str())
        && row.user_id.as_deref() != Some(user_id.as_str())
    {
        return Err(api_key_error(StatusCode::NOT_FOUND, "KEY_NOT_FOUND"));
    }
    let mut changed = false;
    let mut name = row.name.clone();
    if let Some(value) = body.get("name") {
        let next = value
            .as_str()
            .ok_or_else(|| api_key_error(StatusCode::BAD_REQUEST, "INVALID_NAME_LENGTH"))?;
        if js_string_length(next) < 1 || js_string_length(next) > 32 {
            return Err(api_key_error(
                StatusCode::BAD_REQUEST,
                "INVALID_NAME_LENGTH",
            ));
        }
        name = Some(next.to_owned());
        changed = true;
    }
    let mut enabled = row.enabled;
    if let Some(value) = body.get("enabled").and_then(Value::as_bool) {
        enabled = value;
        changed = true;
    }
    let mut expires_at = row.expires_at;
    if body.get("expiresIn").is_some() {
        expires_at = validate_key_lifetime(&body)?;
        changed = true;
    }
    if !changed {
        return Err(api_key_error(
            StatusCode::BAD_REQUEST,
            "NO_VALUES_TO_UPDATE",
        ));
    }
    sqlx::query(
        r#"UPDATE "apiKey" SET name=$2,enabled=$3,"expiresAt"=$4,"updatedAt"=now() WHERE id=$1"#,
    )
    .bind(key_id)
    .bind(&name)
    .bind(enabled)
    .bind(expires_at)
    .execute(db.pool())
    .await
    .map_err(|err| {
        error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "API_KEY_UPDATE_FAILED",
            &err.to_string(),
        )
    })?;
    delete_expired_api_keys(db.pool()).await;
    let row = fetch_api_key_by_id(db.pool(), key_id)
        .await
        .map_err(|err| {
            error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "API_KEY_LOOKUP_FAILED",
                &err.to_string(),
            )
        })?
        .ok_or_else(|| api_key_error(StatusCode::NOT_FOUND, "KEY_NOT_FOUND"))?;
    Ok(Json(api_key_json(&row, None)))
}

async fn delete_better_auth_api_key(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let object = json_body_object(&body)?;
    let mut issues = Vec::new();
    optional_string(object, "configId", &mut issues);
    let key_id_value = required_string_field(object, "keyId", &mut issues);
    if !issues.is_empty() {
        return Err(validation_error(issues));
    }
    let db = database(&state)?;
    let user_id = require_standard_session(&state, &headers).await?;
    let key_id = key_id_value.as_deref().unwrap_or_default();
    let row = fetch_api_key_by_id(db.pool(), key_id)
        .await
        .map_err(|err| {
            error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "API_KEY_LOOKUP_FAILED",
                &err.to_string(),
            )
        })?
        .ok_or_else(|| api_key_error(StatusCode::NOT_FOUND, "KEY_NOT_FOUND"))?;
    if row.reference_id.as_deref() != Some(user_id.as_str())
        && row.user_id.as_deref() != Some(user_id.as_str())
    {
        return Err(api_key_error(StatusCode::NOT_FOUND, "KEY_NOT_FOUND"));
    }
    sqlx::query(r#"DELETE FROM "apiKey" WHERE id=$1"#)
        .bind(key_id)
        .execute(db.pool())
        .await
        .map_err(|err| {
            error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "API_KEY_DELETE_FAILED",
                &err.to_string(),
            )
        })?;
    delete_expired_api_keys(db.pool()).await;
    Ok(Json(json!({"success":true})))
}

fn permissions_allow(granted: &Value, requested: &Value) -> bool {
    let Some(requested_object) = requested.as_object() else {
        return true;
    };
    let Some(granted_object) = granted.as_object() else {
        return false;
    };
    requested_object.iter().all(|(resource, actions)| {
        let Some(granted_actions) = granted_object.get(resource).and_then(Value::as_array) else {
            return false;
        };
        actions.as_array().is_some_and(|required| {
            required
                .iter()
                .all(|action| granted_actions.contains(action))
        })
    })
}

async fn claim_better_auth_api_key_usage(
    pool: &sqlx::PgPool,
    row: &BetterAuthApiKey,
) -> Result<BetterAuthApiKey, (StatusCode, Json<Value>)> {
    if let Some(remaining) = row.remaining {
        if remaining <= 0 && row.refill_amount.is_none() {
            let _ = sqlx::query(r#"DELETE FROM "apiKey" WHERE id=$1"#)
                .bind(&row.id)
                .execute(pool)
                .await;
            return Err(api_key_error(
                StatusCode::TOO_MANY_REQUESTS,
                "USAGE_EXCEEDED",
            ));
        }
        if let (Some(interval), Some(amount)) = (row.refill_interval, row.refill_amount) {
            let last = row.last_refill_at.unwrap_or(row.created_at);
            if Utc::now().timestamp_millis() - last.timestamp_millis() > i64::from(interval) {
                sqlx::query(r#"UPDATE "apiKey" SET remaining=$2,"lastRefillAt"=now() WHERE id=$1"#)
                    .bind(&row.id)
                    .bind(amount - 1)
                    .execute(pool)
                    .await
                    .map_err(|err| {
                        error(
                            StatusCode::INTERNAL_SERVER_ERROR,
                            "API_KEY_UPDATE_FAILED",
                            &err.to_string(),
                        )
                    })?;
            } else {
                let changed = sqlx::query(
                    r#"UPDATE "apiKey" SET remaining=remaining-1 WHERE id=$1 AND remaining > 0"#,
                )
                .bind(&row.id)
                .execute(pool)
                .await
                .map_err(|err| {
                    error(
                        StatusCode::INTERNAL_SERVER_ERROR,
                        "API_KEY_UPDATE_FAILED",
                        &err.to_string(),
                    )
                })?;
                if changed.rows_affected() == 0 {
                    return Err(api_key_error(
                        StatusCode::TOO_MANY_REQUESTS,
                        "USAGE_EXCEEDED",
                    ));
                }
            }
        } else {
            let changed = sqlx::query(
                r#"UPDATE "apiKey" SET remaining=remaining-1 WHERE id=$1 AND remaining > 0"#,
            )
            .bind(&row.id)
            .execute(pool)
            .await
            .map_err(|err| {
                error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "API_KEY_UPDATE_FAILED",
                    &err.to_string(),
                )
            })?;
            if changed.rows_affected() == 0 {
                return Err(api_key_error(
                    StatusCode::TOO_MANY_REQUESTS,
                    "USAGE_EXCEEDED",
                ));
            }
        }
    }
    if row.rate_limit_enabled {
        if let (Some(window), Some(max)) = (row.rate_limit_time_window, row.rate_limit_max) {
            let now = Utc::now();
            let reset = row.last_request.is_none_or(|last| {
                now.timestamp_millis() - last.timestamp_millis() > i64::from(window)
            });
            if reset {
                sqlx::query(r#"UPDATE "apiKey" SET "requestCount"=1,"lastRequest"=now(),"lastUsedAt"=now() WHERE id=$1"#)
                    .bind(&row.id)
                    .execute(pool)
                    .await
                    .map_err(|err| error(StatusCode::INTERNAL_SERVER_ERROR, "API_KEY_UPDATE_FAILED", &err.to_string()))?;
            } else {
                let changed = sqlx::query(r#"UPDATE "apiKey" SET "requestCount"="requestCount"+1,"lastRequest"=now(),"lastUsedAt"=now() WHERE id=$1 AND "requestCount" < $2"#)
                    .bind(&row.id)
                    .bind(max)
                    .execute(pool)
                    .await
                    .map_err(|err| error(StatusCode::INTERNAL_SERVER_ERROR, "API_KEY_UPDATE_FAILED", &err.to_string()))?;
                if changed.rows_affected() == 0 {
                    return Err(api_key_error(
                        StatusCode::TOO_MANY_REQUESTS,
                        "RATE_LIMIT_EXCEEDED",
                    ));
                }
            }
        }
    }
    sqlx::query(r#"UPDATE "apiKey" SET "updatedAt"=now() WHERE id=$1"#)
        .bind(&row.id)
        .execute(pool)
        .await
        .map_err(|err| {
            error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "API_KEY_UPDATE_FAILED",
                &err.to_string(),
            )
        })?;
    fetch_api_key_by_id(pool, &row.id)
        .await
        .map_err(|err| {
            error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "API_KEY_LOOKUP_FAILED",
                &err.to_string(),
            )
        })?
        .ok_or_else(|| api_key_error(StatusCode::UNAUTHORIZED, "INVALID_API_KEY"))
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
    let Some(session_token) = session_token_from_headers(&headers, state.secure_cookies) else {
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
    .bind(generate_better_auth_id())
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
) -> Result<([(header::HeaderName, String); 1], Json<Value>), Response> {
    let object = json_body_object(&body).map_err(|err| err.into_response())?;
    let mut issues = Vec::new();
    let token_value = required_string_field(object, "token", &mut issues);
    if !issues.is_empty() {
        return Err(validation_error(issues).into_response());
    }
    let db = database(&state).map_err(|err| err.into_response())?;
    let token = token_value.as_deref().unwrap_or_default();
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
        .into_response()
    })?;
    let Some((session_token,)) = consumed else {
        return Err(plain_message_error(StatusCode::BAD_REQUEST, "Invalid token").into_response());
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
                .into_response()
            })?;
    let Some(session) = session else {
        return Err(
            plain_message_error(StatusCode::BAD_REQUEST, "Session not found").into_response(),
        );
    };
    let cookie = session_cookie(&session_token, state.secure_cookies);
    if session.expires_at < Utc::now() {
        let (status, Json(body)) = plain_message_error(StatusCode::BAD_REQUEST, "Session expired");
        let mut response = (status, Json(body)).into_response();
        if let Ok(value) = header::HeaderValue::from_str(&cookie) {
            response.headers_mut().insert(header::SET_COOKIE, value);
        }
        return Err(response);
    }
    let user = get_session_user(db.pool(), &session_token)
        .await
        .ok()
        .flatten()
        .ok_or_else(|| {
            plain_message_error(StatusCode::BAD_REQUEST, "Session not found").into_response()
        })?;
    Ok((
        [(header::SET_COOKIE, cookie)],
        Json(json!({"session":session,"user":user})),
    ))
}

pub(crate) fn configured_admin_password() -> Option<String> {
    [
        "WWV_ADMIN_PASSWORD",
        "ADMIN_PASSWORD",
        "WWV_DEMO_ADMIN_SECRET",
    ]
    .iter()
    .filter_map(|key| std::env::var(key).ok())
    .map(|value| value.trim().to_owned())
    .find(|value| !value.is_empty())
}

async fn setup_status(
    State(state): State<AppState>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let server_edition = resolve_server_edition();
    let edition = server_edition.as_str();
    let needs_setup = if server_edition == wwv_core::Edition::Demo {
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
        "pluginManagementEnabled": server_edition != wwv_core::Edition::Demo
            || configured_admin_password().is_some(),
    })))
}

async fn revoke_auth_sessions(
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
    if resolve_server_edition() != wwv_core::Edition::Demo
        && authenticate_session(&state, &headers).await.is_none()
    {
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

fn organization_json(
    id: String,
    name: String,
    slug: String,
    logo: Option<String>,
    metadata: Option<String>,
    created_at: chrono::DateTime<Utc>,
) -> Value {
    let parsed_metadata = metadata
        .as_deref()
        .and_then(|raw| serde_json::from_str::<Value>(raw).ok())
        .unwrap_or(Value::Null);
    json!({
        "id": id,
        "name": name,
        "slug": slug,
        "logo": logo,
        "metadata": parsed_metadata,
        "createdAt": js_date(created_at),
    })
}

fn has_dont_remember_cookie(headers: &HeaderMap, secure: bool) -> bool {
    cookie_value(headers, dont_remember_cookie_name(secure))
        .and_then(|value| verify_cookie_value(&value))
        .is_some_and(|value| value == "true")
}

pub(crate) fn session_token_from_headers(headers: &HeaderMap, secure: bool) -> Option<String> {
    cookie_value(headers, session_cookie_name(secure)).and_then(|value| verify_cookie_value(&value))
}

async fn create_organization(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let object = json_body_object(&body)?;
    let mut issues = Vec::new();
    let name_value = required_string_field(object, "name", &mut issues);
    if let Some(name) = name_value.as_deref() {
        if name.is_empty() {
            issues.push("[body.name] Too small: expected string to have >=1 characters".to_owned());
        }
    }
    let slug_value = required_string_field(object, "slug", &mut issues);
    if let Some(slug) = slug_value.as_deref() {
        if slug.is_empty() {
            issues.push("[body.slug] Too small: expected string to have >=1 characters".to_owned());
        }
    }
    if let Some(value) = object.get("logo") {
        if !value.is_null() && !value.is_string() {
            issues.push(format!(
                "[body.logo] Invalid input: expected string, received {}",
                zod_type(value)
            ));
        }
    }
    if let Some(value) = object.get("metadata") {
        if !value.is_object() {
            issues.push(format!(
                "[body.metadata] Invalid input: expected record, received {}",
                zod_type(value)
            ));
        }
    }
    optional_bool(object, "keepCurrentActiveOrganization", &mut issues);
    if !issues.is_empty() {
        return Err(validation_error(issues));
    }
    let Some(user) = authenticate_session(&state, &headers).await else {
        return Err(error(
            StatusCode::UNAUTHORIZED,
            "UNAUTHORIZED",
            "Unauthorized",
        ));
    };
    let db = database(&state)?;
    let name = name_value.as_deref().unwrap_or_default();
    let slug = slug_value.as_deref().unwrap_or_default();
    let existing: Option<(String,)> = sqlx::query_as("SELECT id FROM organization WHERE slug=$1")
        .bind(slug)
        .fetch_optional(db.pool())
        .await
        .map_err(|err| {
            error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "ORGANIZATION_LOOKUP_FAILED",
                &err.to_string(),
            )
        })?;
    if existing.is_some() {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "ORGANIZATION_ALREADY_EXISTS",
            "Organization already exists",
        ));
    }
    let id = generate_better_auth_id();
    let logo = body.get("logo").and_then(Value::as_str).map(str::to_owned);
    let metadata = body
        .get("metadata")
        .filter(|value| !value.is_null())
        .map(|value| value.to_string());
    sqlx::query(r#"INSERT INTO organization (id,name,slug,logo,metadata) VALUES ($1,$2,$3,$4,$5)"#)
        .bind(&id)
        .bind(name)
        .bind(slug)
        .bind(&logo)
        .bind(&metadata)
        .execute(db.pool())
        .await
        .map_err(|err| {
            error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "ORGANIZATION_CREATE_FAILED",
                &err.to_string(),
            )
        })?;
    let member_id = generate_better_auth_id();
    sqlx::query(
        r#"INSERT INTO member (id,"organizationId","userId",role) VALUES ($1,$2,$3,'owner')"#,
    )
    .bind(&member_id)
    .bind(&id)
    .bind(&user)
    .execute(db.pool())
    .await
    .map_err(|err| {
        error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "MEMBER_CREATE_FAILED",
            &err.to_string(),
        )
    })?;
    if body
        .get("keepCurrentActiveOrganization")
        .and_then(Value::as_bool)
        != Some(true)
    {
        if let Some(token) = session_token_from_headers(&headers, state.secure_cookies) {
            sqlx::query(r#"UPDATE session SET "activeOrganizationId"=$1 WHERE token=$2"#)
                .bind(&id)
                .bind(token)
                .execute(db.pool())
                .await
                .ok();
        }
    }
    let mut organization =
        organization_json(id, name.into(), slug.into(), logo, metadata, Utc::now());
    organization["members"] = json!([{ "id": member_id, "organizationId": organization["id"], "userId": user, "role": "owner", "createdAt": js_date(Utc::now()) }]);
    Ok(Json(organization))
}

async fn check_organization_slug(
    State(state): State<AppState>,
    Json(body): Json<Value>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let object = json_body_object(&body)?;
    let mut issues = Vec::new();
    let slug_value = required_string_field(object, "slug", &mut issues);
    if !issues.is_empty() {
        return Err(validation_error(issues));
    }
    let db = database(&state)?;
    let slug = slug_value.as_deref().unwrap_or_default();
    let exists: Option<(String,)> = sqlx::query_as("SELECT id FROM organization WHERE slug=$1")
        .bind(slug)
        .fetch_optional(db.pool())
        .await
        .map_err(|err| {
            error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "ORGANIZATION_LOOKUP_FAILED",
                &err.to_string(),
            )
        })?;
    if exists.is_some() {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "ORGANIZATION_SLUG_ALREADY_TAKEN",
            "Organization slug already taken",
        ));
    }
    Ok(Json(json!({"status":true})))
}

async fn list_organizations(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let Some(user) = authenticate_session(&state, &headers).await else {
        return Err(error(
            StatusCode::UNAUTHORIZED,
            "UNAUTHORIZED",
            "Unauthorized",
        ));
    };
    let db = database(&state)?;
    let rows: Vec<(String,String,String,Option<String>,Option<String>,chrono::DateTime<Utc>)> = sqlx::query_as(
        r#"SELECT o.id,o.name,o.slug,o.logo,o.metadata,o."createdAt" FROM organization o JOIN member m ON m."organizationId"=o.id WHERE m."userId"=$1 ORDER BY o."createdAt" ASC"#,
    ).bind(&user).fetch_all(db.pool()).await
        .map_err(|err| error(StatusCode::INTERNAL_SERVER_ERROR, "ORGANIZATION_LIST_FAILED", &err.to_string()))?;
    Ok(Json(Value::Array(
        rows.into_iter()
            .map(|row| organization_json(row.0, row.1, row.2, row.3, row.4, row.5))
            .collect(),
    )))
}

async fn set_active_organization(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let object = json_body_object(&body)?;
    let mut issues = Vec::new();
    if let Some(value) = object.get("organizationId") {
        if !value.is_null() && !value.is_string() {
            issues.push(format!(
                "[body.organizationId] Invalid input: expected string, received {}",
                zod_type(value)
            ));
        }
    }
    optional_string(object, "organizationSlug", &mut issues);
    if !issues.is_empty() {
        return Err(validation_error(issues));
    }
    let Some(user) = authenticate_session(&state, &headers).await else {
        return Err(error(
            StatusCode::UNAUTHORIZED,
            "UNAUTHORIZED",
            "Unauthorized",
        ));
    };
    let db = database(&state)?;
    let Some(token) = session_token_from_headers(&headers, state.secure_cookies) else {
        return Err(error(
            StatusCode::UNAUTHORIZED,
            "UNAUTHORIZED",
            "Unauthorized",
        ));
    };
    if body.get("organizationId").is_some_and(Value::is_null) {
        sqlx::query(r#"UPDATE session SET "activeOrganizationId"=NULL WHERE token=$1"#)
            .bind(&token)
            .execute(db.pool())
            .await
            .ok();
        return Ok(Json(Value::Null));
    }
    let organization_id_input = body
        .get("organizationId")
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .map(str::to_owned);
    let organization_slug = body
        .get("organizationSlug")
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty());
    let mut organization_id = organization_id_input;
    if organization_id.is_none() && organization_slug.is_none() {
        let Some(active) = active_organization_id(db.pool(), &token).await else {
            return Ok(Json(Value::Null));
        };
        organization_id = Some(active);
    }
    if organization_id.is_none() {
        if let Some(slug) = organization_slug {
            organization_id =
                sqlx::query_scalar::<_, String>("SELECT id FROM organization WHERE slug=$1")
                    .bind(slug)
                    .fetch_optional(db.pool())
                    .await
                    .map_err(|err| {
                        error(
                            StatusCode::INTERNAL_SERVER_ERROR,
                            "ORGANIZATION_LOOKUP_FAILED",
                            &err.to_string(),
                        )
                    })?;
        }
    }
    let Some(organization_id) = organization_id else {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "ORGANIZATION_NOT_FOUND",
            "Organization not found",
        ));
    };
    let member: Option<(String,)> =
        sqlx::query_as(r#"SELECT id FROM member WHERE "organizationId"=$1 AND "userId"=$2"#)
            .bind(&organization_id)
            .bind(&user)
            .fetch_optional(db.pool())
            .await
            .map_err(|err| {
                error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "MEMBERSHIP_LOOKUP_FAILED",
                    &err.to_string(),
                )
            })?;
    if member.is_none() {
        sqlx::query(r#"UPDATE session SET "activeOrganizationId"=NULL WHERE token=$1"#)
            .bind(&token)
            .execute(db.pool())
            .await
            .ok();
        return Err(error(
            StatusCode::FORBIDDEN,
            "USER_IS_NOT_A_MEMBER_OF_THE_ORGANIZATION",
            "User is not a member of the organization",
        ));
    }
    let row: Option<(
        String,
        String,
        String,
        Option<String>,
        Option<String>,
        chrono::DateTime<Utc>,
    )> = sqlx::query_as(
        r#"SELECT id,name,slug,logo,metadata,"createdAt" FROM organization WHERE id=$1"#,
    )
    .bind(&organization_id)
    .fetch_optional(db.pool())
    .await
    .map_err(|err| {
        error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ORGANIZATION_LOOKUP_FAILED",
            &err.to_string(),
        )
    })?;
    let Some(row) = row else {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "ORGANIZATION_NOT_FOUND",
            "Organization not found",
        ));
    };
    sqlx::query(r#"UPDATE session SET "activeOrganizationId"=$1 WHERE token=$2"#)
        .bind(&organization_id)
        .bind(&token)
        .execute(db.pool())
        .await
        .map_err(|err| {
            error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "SESSION_UPDATE_FAILED",
                &err.to_string(),
            )
        })?;
    Ok(Json(organization_json(
        row.0, row.1, row.2, row.3, row.4, row.5,
    )))
}

async fn active_organization_id(pool: &sqlx::PgPool, token: &str) -> Option<String> {
    sqlx::query_scalar::<_, Option<String>>(
        r#"SELECT "activeOrganizationId" FROM session WHERE token=$1 AND "expiresAt" > now()"#,
    )
    .bind(token)
    .fetch_optional(pool)
    .await
    .ok()
    .flatten()
    .flatten()
}

async fn organization_member_role(
    pool: &sqlx::PgPool,
    organization_id: &str,
    user_id: &str,
) -> Option<String> {
    sqlx::query_scalar::<_, String>(
        r#"SELECT role FROM member WHERE "organizationId"=$1 AND "userId"=$2"#,
    )
    .bind(organization_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await
    .ok()
    .flatten()
}

async fn organization_row_by_id(pool: &sqlx::PgPool, organization_id: &str) -> Option<Value> {
    let row: Option<(
        String,
        String,
        String,
        Option<String>,
        Option<String>,
        chrono::DateTime<Utc>,
    )> = sqlx::query_as(
        r#"SELECT id,name,slug,logo,metadata,"createdAt" FROM organization WHERE id=$1"#,
    )
    .bind(organization_id)
    .fetch_optional(pool)
    .await
    .ok()?;
    row.map(|row| organization_json(row.0, row.1, row.2, row.3, row.4, row.5))
}

async fn resolve_organization_id(
    pool: &sqlx::PgPool,
    token: &str,
    query_id: Option<&str>,
    query_slug: Option<&str>,
) -> Result<Option<String>, (StatusCode, Json<Value>)> {
    if let Some(id) = query_id.filter(|id| !id.is_empty()) {
        return Ok(Some(id.to_owned()));
    }
    if let Some(slug) = query_slug.filter(|slug| !slug.is_empty()) {
        let id: Option<String> = sqlx::query_scalar("SELECT id FROM organization WHERE slug=$1")
            .bind(slug)
            .fetch_optional(pool)
            .await
            .map_err(|err| {
                error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "ORGANIZATION_LOOKUP_FAILED",
                    &err.to_string(),
                )
            })?;
        return Ok(id);
    }
    Ok(active_organization_id(pool, token).await)
}

async fn organization_session_context(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<(String, String, wwv_persistence::Database), (StatusCode, Json<Value>)> {
    let Some(user_id) = authenticate_session(state, headers).await else {
        return Err(error(
            StatusCode::UNAUTHORIZED,
            "UNAUTHORIZED",
            "Unauthorized",
        ));
    };
    let Some(token) = session_token_from_headers(headers, state.secure_cookies) else {
        return Err(error(
            StatusCode::UNAUTHORIZED,
            "UNAUTHORIZED",
            "Unauthorized",
        ));
    };
    Ok((user_id, token, database(state)?.clone()))
}

async fn organization_members_json(
    pool: &sqlx::PgPool,
    organization_id: &str,
) -> Result<Vec<Value>, (StatusCode, Json<Value>)> {
    let rows: Vec<(String, String, String, String, chrono::DateTime<Utc>, String, String, Option<String>)> = sqlx::query_as(
        r#"SELECT m.id,m."organizationId",m."userId",m.role,m."createdAt",u.name,u.email,u.image FROM member m JOIN "user" u ON u.id=m."userId" WHERE m."organizationId"=$1 ORDER BY m."createdAt" ASC"#,
    )
    .bind(organization_id)
    .fetch_all(pool)
    .await
    .map_err(|err| error(StatusCode::INTERNAL_SERVER_ERROR, "MEMBER_LIST_FAILED", &err.to_string()))?;
    Ok(rows
        .into_iter()
        .map(|(id, org, user, role, created, name, email, image)| {
            json!({
                "id":id,"organizationId":org,"userId":user,"role":role,"createdAt":js_date(created),
                "user":{"id":user,"name":name,"email":email,"image":image}
            })
        })
        .collect())
}

async fn get_full_organization(
    State(state): State<AppState>,
    headers: HeaderMap,
    axum::extract::RawQuery(raw_query): axum::extract::RawQuery,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let raw_query = raw_query_object(&raw_query);
    let organization_id_query = validate_query_string_field(&raw_query, "organizationId", false)?;
    let organization_slug_query =
        validate_query_string_field(&raw_query, "organizationSlug", false)?;
    if matches!(raw_query.get("membersLimit"), Some(value) if !value.is_string()) {
        return Err(validation_error(vec![
            "[query.membersLimit] Invalid input".to_owned()
        ]));
    }
    let mut query = std::collections::HashMap::new();
    for (key, value) in [
        ("organizationId", organization_id_query),
        ("organizationSlug", organization_slug_query),
    ] {
        if let Some(value) = value {
            query.insert(key.to_owned(), value);
        }
    }
    if let Some(Value::String(value)) = raw_query.get("membersLimit") {
        query.insert("membersLimit".to_owned(), value.clone());
    }
    let (user_id, token, db) = organization_session_context(&state, &headers).await?;
    let organization_id = if let Some(slug) = query
        .get("organizationSlug")
        .map(String::as_str)
        .filter(|value| !value.is_empty())
    {
        let resolved = sqlx::query_scalar::<_, String>("SELECT id FROM organization WHERE slug=$1")
            .bind(slug)
            .fetch_optional(db.pool())
            .await
            .map_err(|err| {
                error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "ORGANIZATION_LOOKUP_FAILED",
                    &err.to_string(),
                )
            })?;
        if resolved.is_none() {
            return Err(error(
                StatusCode::BAD_REQUEST,
                "ORGANIZATION_NOT_FOUND",
                "Organization not found",
            ));
        }
        resolved
    } else if let Some(id) = query
        .get("organizationId")
        .map(String::as_str)
        .filter(|value| !value.is_empty())
    {
        Some(id.to_owned())
    } else {
        active_organization_id(db.pool(), &token).await
    };
    let Some(organization_id) = organization_id else {
        return Ok(Json(Value::Null));
    };
    let mut organization = organization_row_by_id(db.pool(), &organization_id)
        .await
        .unwrap_or(Value::Null);
    if !organization.is_object() {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "ORGANIZATION_NOT_FOUND",
            "Organization not found",
        ));
    }
    if organization_member_role(db.pool(), &organization_id, &user_id)
        .await
        .is_none()
    {
        sqlx::query(r#"UPDATE session SET "activeOrganizationId"=NULL WHERE token=$1"#)
            .bind(&token)
            .execute(db.pool())
            .await
            .ok();
        return Err(error(
            StatusCode::FORBIDDEN,
            "USER_IS_NOT_A_MEMBER_OF_THE_ORGANIZATION",
            "User is not a member of the organization",
        ));
    }
    let members_limit = query
        .get("membersLimit")
        .and_then(|value| value.parse::<i64>().ok())
        .filter(|value| *value > 0);
    let mut members = organization_members_json(db.pool(), &organization_id).await?;
    if let Some(limit) = members_limit {
        members.truncate(usize::try_from(limit).unwrap_or(usize::MAX));
    }
    let invitations: Vec<InvitationRow> = sqlx::query_as(
        r#"SELECT id,"organizationId",email,role,status,"expiresAt","inviterId" FROM invitation WHERE "organizationId"=$1 ORDER BY "expiresAt" DESC"#,
    )
    .bind(&organization_id)
    .fetch_all(db.pool())
    .await
    .map_err(|err| {
        error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "INVITATION_LIST_FAILED",
            &err.to_string(),
        )
    })?;
    organization["members"] = Value::Array(members);
    organization["invitations"] =
        Value::Array(invitations.into_iter().map(invitation_json).collect());
    Ok(Json(organization))
}

async fn resolve_member_query_organization(
    pool: &sqlx::PgPool,
    token: &str,
    query: &std::collections::HashMap<String, String>,
) -> Result<Option<String>, (StatusCode, Json<Value>)> {
    let mut organization_id = query
        .get("organizationId")
        .map(String::as_str)
        .filter(|value| !value.is_empty())
        .map(str::to_owned);
    if organization_id.is_none() {
        organization_id = active_organization_id(pool, token).await;
    }
    if let Some(slug) = query
        .get("organizationSlug")
        .map(String::as_str)
        .filter(|value| !value.is_empty())
    {
        let resolved = sqlx::query_scalar::<_, String>("SELECT id FROM organization WHERE slug=$1")
            .bind(slug)
            .fetch_optional(pool)
            .await
            .map_err(|err| {
                error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "ORGANIZATION_LOOKUP_FAILED",
                    &err.to_string(),
                )
            })?;
        let Some(resolved) = resolved else {
            return Err(error(
                StatusCode::BAD_REQUEST,
                "ORGANIZATION_NOT_FOUND",
                "Organization not found",
            ));
        };
        organization_id = Some(resolved);
    }
    Ok(organization_id)
}

fn not_organization_member_error() -> (StatusCode, Json<Value>) {
    error(
        StatusCode::FORBIDDEN,
        "YOU_ARE_NOT_A_MEMBER_OF_THIS_ORGANIZATION",
        "You are not a member of this organization",
    )
}

async fn list_organization_members(
    State(state): State<AppState>,
    headers: HeaderMap,
    axum::extract::RawQuery(raw_query): axum::extract::RawQuery,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let raw_query = raw_query_object(&raw_query);
    let mut query = std::collections::HashMap::new();
    let mut issues = Vec::new();
    for key in ["limit", "offset"] {
        match raw_query.get(key) {
            Some(Value::String(value)) => {
                query.insert(key.to_owned(), value.clone());
            }
            Some(_) => issues.push(format!("[query.{key}] Invalid input")),
            None => {}
        }
    }
    for key in [
        "sortBy",
        "filterField",
        "organizationId",
        "organizationSlug",
    ] {
        if let Some(value) = validate_query_string_field(&raw_query, key, false)? {
            query.insert(key.to_owned(), value);
        }
    }
    if let Some(value) = raw_query.get("sortDirection") {
        match value {
            Value::String(value) if matches!(value.as_str(), "asc" | "desc") => {
                query.insert("sortDirection".to_owned(), value.clone());
            }
            Value::String(_) => issues.push(
                r#"[query.sortDirection] Invalid option: expected one of "asc"|"desc""#.to_owned(),
            ),
            _ => issues.push("[query.sortDirection] Invalid input".to_owned()),
        }
    }
    match raw_query.get("filterValue") {
        Some(Value::String(value)) => {
            query.insert("filterValue".to_owned(), value.clone());
        }
        Some(Value::Array(values)) if values.iter().all(Value::is_string) => {
            query.insert(
                "filterValue".to_owned(),
                serde_json::to_string(values).unwrap_or_else(|_| "[]".to_owned()),
            );
        }
        Some(_) => issues.push("[query.filterValue] Invalid input".to_owned()),
        None => {}
    }
    if let Some(value) = raw_query.get("filterOperator") {
        match value {
            Value::String(value)
                if matches!(
                    value.as_str(),
                    "eq" | "ne"
                        | "lt"
                        | "lte"
                        | "gt"
                        | "gte"
                        | "in"
                        | "not_in"
                        | "contains"
                        | "starts_with"
                        | "ends_with"
                ) =>
            {
                query.insert("filterOperator".to_owned(), value.clone());
            }
            Value::String(_) => issues.push(r#"[query.filterOperator] Invalid option: expected one of "eq"|"ne"|"lt"|"lte"|"gt"|"gte"|"in"|"not_in"|"contains"|"starts_with"|"ends_with""#.to_owned()),
            _ => issues.push("[query.filterOperator] Invalid input".to_owned()),
        }
    }
    if !issues.is_empty() {
        return Err(validation_error(issues));
    }
    let (user_id, token, db) = organization_session_context(&state, &headers).await?;
    let Some(organization_id) =
        resolve_member_query_organization(db.pool(), &token, &query).await?
    else {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "NO_ACTIVE_ORGANIZATION",
            "No active organization",
        ));
    };
    if organization_member_role(db.pool(), &organization_id, &user_id)
        .await
        .is_none()
    {
        return Err(not_organization_member_error());
    }
    let mut members = organization_members_json(db.pool(), &organization_id).await?;
    if let Some(filter_field) = query.get("filterField").filter(|value| !value.is_empty()) {
        let filter_value = query
            .get("filterValue")
            .map(|raw| {
                serde_json::from_str::<Value>(raw).unwrap_or_else(|_| Value::String(raw.clone()))
            })
            .unwrap_or(Value::Null);
        let operator = query
            .get("filterOperator")
            .map(String::as_str)
            .unwrap_or("eq");
        members.retain(|member| {
            let actual = member.get(filter_field).cloned().unwrap_or(Value::Null);
            match operator {
                "ne" => actual != filter_value,
                "contains" => actual
                    .as_str()
                    .zip(filter_value.as_str())
                    .is_some_and(|(actual, expected)| actual.contains(expected)),
                "starts_with" => actual
                    .as_str()
                    .zip(filter_value.as_str())
                    .is_some_and(|(actual, expected)| actual.starts_with(expected)),
                "ends_with" => actual
                    .as_str()
                    .zip(filter_value.as_str())
                    .is_some_and(|(actual, expected)| actual.ends_with(expected)),
                "in" => filter_value
                    .as_array()
                    .is_some_and(|values| values.contains(&actual)),
                "not_in" => filter_value
                    .as_array()
                    .is_some_and(|values| !values.contains(&actual)),
                "lt" => actual
                    .as_str()
                    .zip(filter_value.as_str())
                    .is_some_and(|(a, b)| a < b),
                "lte" => actual
                    .as_str()
                    .zip(filter_value.as_str())
                    .is_some_and(|(a, b)| a <= b),
                "gt" => actual
                    .as_str()
                    .zip(filter_value.as_str())
                    .is_some_and(|(a, b)| a > b),
                "gte" => actual
                    .as_str()
                    .zip(filter_value.as_str())
                    .is_some_and(|(a, b)| a >= b),
                _ => actual == filter_value,
            }
        });
    }
    if let Some(sort_by) = query.get("sortBy").filter(|value| !value.is_empty()) {
        let descending = query
            .get("sortDirection")
            .is_some_and(|direction| direction == "desc");
        members.sort_by(|left, right| {
            let ordering = left
                .get(sort_by)
                .map(Value::to_string)
                .cmp(&right.get(sort_by).map(Value::to_string));
            if descending {
                ordering.reverse()
            } else {
                ordering
            }
        });
    }
    let total = members.len();
    let offset = query
        .get("offset")
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or(0);
    let limit = query
        .get("limit")
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or(100);
    let members = members
        .into_iter()
        .skip(offset)
        .take(limit)
        .collect::<Vec<_>>();
    Ok(Json(json!({"members":members,"total":total})))
}

fn organization_admin_role(role: &str) -> bool {
    role.split(',')
        .any(|part| matches!(part.trim(), "owner" | "admin"))
}

async fn update_organization(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let object = json_body_object(&body)?;
    let mut issues = Vec::new();
    let data_value = match object.get("data") {
        None => {
            issues
                .push("[body.data] Invalid input: expected object, received undefined".to_owned());
            None
        }
        Some(Value::Object(_)) => object.get("data"),
        Some(value) => {
            issues.push(format!(
                "[body.data] Invalid input: expected object, received {}",
                zod_type(value)
            ));
            None
        }
    };
    if let Some(Value::Object(data)) = data_value {
        for key in ["name", "slug"] {
            match data.get(key) {
                None => {}
                Some(Value::String(value)) if value.is_empty() => issues.push(format!(
                    "[body.data.{key}] Too small: expected string to have >=1 characters"
                )),
                Some(Value::String(_)) => {}
                Some(value) => issues.push(format!(
                    "[body.data.{key}] Invalid input: expected string, received {}",
                    zod_type(value)
                )),
            }
        }
        if let Some(value) = data.get("logo") {
            if !value.is_null() && !value.is_string() {
                issues.push(format!(
                    "[body.data.logo] Invalid input: expected string, received {}",
                    zod_type(value)
                ));
            }
        }
        if let Some(value) = data.get("metadata") {
            if !value.is_object() {
                issues.push(format!(
                    "[body.data.metadata] Invalid input: expected record, received {}",
                    zod_type(value)
                ));
            }
        }
    }
    optional_string(object, "organizationId", &mut issues);
    if !issues.is_empty() {
        return Err(validation_error(issues));
    }
    let (user_id, token, db) = organization_session_context(&state, &headers).await?;
    let Some(organization_id) = resolve_organization_id(
        db.pool(),
        &token,
        body.get("organizationId").and_then(Value::as_str),
        None,
    )
    .await?
    else {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "ORGANIZATION_NOT_FOUND",
            "Organization not found",
        ));
    };
    let Some(role) = organization_member_role(db.pool(), &organization_id, &user_id).await else {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "USER_IS_NOT_A_MEMBER_OF_THE_ORGANIZATION",
            "User is not a member of the organization",
        ));
    };
    if !organization_admin_role(&role) {
        return Err(error(
            StatusCode::FORBIDDEN,
            "YOU_ARE_NOT_ALLOWED_TO_UPDATE_THIS_ORGANIZATION",
            "You are not allowed to update this organization",
        ));
    }
    let data = body.get("data").cloned().unwrap_or_else(|| json!({}));
    if let Some(slug) = data.get("slug").and_then(Value::as_str) {
        let collision: Option<String> =
            sqlx::query_scalar("SELECT id FROM organization WHERE slug=$1 AND id<>$2")
                .bind(slug)
                .bind(&organization_id)
                .fetch_optional(db.pool())
                .await
                .map_err(|err| {
                    error(
                        StatusCode::INTERNAL_SERVER_ERROR,
                        "ORGANIZATION_LOOKUP_FAILED",
                        &err.to_string(),
                    )
                })?;
        if collision.is_some() {
            return Err(error(
                StatusCode::BAD_REQUEST,
                "ORGANIZATION_SLUG_ALREADY_TAKEN",
                "Organization slug already taken",
            ));
        }
    }
    if let Some(name) = data.get("name").and_then(Value::as_str) {
        sqlx::query("UPDATE organization SET name=$1 WHERE id=$2")
            .bind(name)
            .bind(&organization_id)
            .execute(db.pool())
            .await
            .ok();
    }
    if let Some(slug) = data.get("slug").and_then(Value::as_str) {
        sqlx::query("UPDATE organization SET slug=$1 WHERE id=$2")
            .bind(slug)
            .bind(&organization_id)
            .execute(db.pool())
            .await
            .ok();
    }
    if data.get("logo").is_some() {
        sqlx::query("UPDATE organization SET logo=$1 WHERE id=$2")
            .bind(data.get("logo").and_then(Value::as_str))
            .bind(&organization_id)
            .execute(db.pool())
            .await
            .ok();
    }
    if data.get("metadata").is_some() {
        sqlx::query("UPDATE organization SET metadata=$1 WHERE id=$2")
            .bind(data.get("metadata").map(Value::to_string))
            .bind(&organization_id)
            .execute(db.pool())
            .await
            .ok();
    }
    Ok(Json(
        organization_row_by_id(db.pool(), &organization_id)
            .await
            .unwrap_or(Value::Null),
    ))
}

async fn delete_organization(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let object = json_body_object(&body)?;
    let mut issues = Vec::new();
    required_string_field(object, "organizationId", &mut issues);
    if !issues.is_empty() {
        return Err(validation_error(issues));
    }
    let (user_id, token, db) = organization_session_context(&state, &headers).await?;
    let Some(organization_id) = body.get("organizationId").and_then(Value::as_str) else {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "ORGANIZATION_NOT_FOUND",
            "Organization not found",
        ));
    };
    let Some(role) = organization_member_role(db.pool(), organization_id, &user_id).await else {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "USER_IS_NOT_A_MEMBER_OF_THE_ORGANIZATION",
            "User is not a member of the organization",
        ));
    };
    if !role.split(',').any(|part| part.trim() == "owner") {
        return Err(error(
            StatusCode::FORBIDDEN,
            "YOU_ARE_NOT_ALLOWED_TO_DELETE_THIS_ORGANIZATION",
            "You are not allowed to delete this organization",
        ));
    }
    let organization = organization_row_by_id(db.pool(), organization_id)
        .await
        .unwrap_or(Value::Null);
    sqlx::query(r#"DELETE FROM invitation WHERE "organizationId"=$1"#)
        .bind(organization_id)
        .execute(db.pool())
        .await
        .ok();
    sqlx::query(r#"DELETE FROM member WHERE "organizationId"=$1"#)
        .bind(organization_id)
        .execute(db.pool())
        .await
        .ok();
    sqlx::query("DELETE FROM organization WHERE id=$1")
        .bind(organization_id)
        .execute(db.pool())
        .await
        .map_err(|err| {
            error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "ORGANIZATION_DELETE_FAILED",
                &err.to_string(),
            )
        })?;
    if active_organization_id(db.pool(), &token).await.as_deref() == Some(organization_id) {
        sqlx::query(r#"UPDATE session SET "activeOrganizationId"=NULL WHERE token=$1"#)
            .bind(&token)
            .execute(db.pool())
            .await
            .ok();
    }
    Ok(Json(organization))
}

async fn leave_organization(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let object = json_body_object(&body)?;
    let mut issues = Vec::new();
    required_string_field(object, "organizationId", &mut issues);
    if !issues.is_empty() {
        return Err(validation_error(issues));
    }
    let (user_id, token, db) = organization_session_context(&state, &headers).await?;
    let Some(organization_id) = body.get("organizationId").and_then(Value::as_str) else {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "MEMBER_NOT_FOUND",
            "Member not found",
        ));
    };
    let member: Option<(String, String, String, String, chrono::DateTime<Utc>, String, String, Option<String>)> = sqlx::query_as(
        r#"SELECT m.id,m."organizationId",m."userId",m.role,m."createdAt",u.name,u.email,u.image FROM member m JOIN "user" u ON u.id=m."userId" WHERE m."organizationId"=$1 AND m."userId"=$2"#,
    )
    .bind(organization_id)
    .bind(&user_id)
    .fetch_optional(db.pool())
    .await
    .map_err(|err| {
        error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "MEMBER_LOOKUP_FAILED",
            &err.to_string(),
        )
    })?;
    let Some((member_id, member_org, member_user, role, created, name, email, image)) = member
    else {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "MEMBER_NOT_FOUND",
            "Member not found",
        ));
    };
    if role.split(',').any(|part| part == "owner") {
        let owners: i64 = sqlx::query_scalar(
            r#"SELECT count(*) FROM member WHERE "organizationId"=$1 AND (role='owner' OR role LIKE 'owner,%' OR role LIKE '%,owner' OR role LIKE '%,owner,%')"#,
        )
        .bind(organization_id)
        .fetch_one(db.pool())
        .await
        .unwrap_or(0);
        if owners <= 1 {
            return Err(error(
                StatusCode::BAD_REQUEST,
                "YOU_CANNOT_LEAVE_THE_ORGANIZATION_AS_THE_ONLY_OWNER",
                "You cannot leave the organization as the only owner",
            ));
        }
    }
    sqlx::query("DELETE FROM member WHERE id=$1")
        .bind(&member_id)
        .execute(db.pool())
        .await
        .map_err(|err| {
            error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "MEMBER_DELETE_FAILED",
                &err.to_string(),
            )
        })?;
    if active_organization_id(db.pool(), &token).await.as_deref() == Some(organization_id) {
        sqlx::query(r#"UPDATE session SET "activeOrganizationId"=NULL WHERE token=$1"#)
            .bind(&token)
            .execute(db.pool())
            .await
            .ok();
    }
    Ok(Json(json!({
        "id":member_id,
        "organizationId":member_org,
        "userId":member_user,
        "role":role,
        "createdAt":js_date(created),
        "user":{"id":member_user,"name":name,"email":email,"image":image}
    })))
}

type InvitationRow = (
    String,
    String,
    String,
    String,
    String,
    chrono::DateTime<Utc>,
    String,
);

fn invitation_json(row: InvitationRow) -> Value {
    json!({
        "id": row.0,
        "organizationId": row.1,
        "email": row.2,
        "role": row.3,
        "status": row.4,
        "expiresAt": js_date(row.5),
        "inviterId": row.6,
    })
}

async fn invitation_row_by_id(pool: &sqlx::PgPool, invitation_id: &str) -> Option<InvitationRow> {
    sqlx::query_as::<_, InvitationRow>(r#"SELECT id,"organizationId",email,role,status,"expiresAt","inviterId" FROM invitation WHERE id=$1"#)
        .bind(invitation_id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

async fn user_email_by_id(pool: &sqlx::PgPool, user_id: &str) -> Option<String> {
    sqlx::query_scalar::<_, String>(r#"SELECT email FROM "user" WHERE id=$1"#)
        .bind(user_id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

fn parse_invitation_roles(value: Option<&Value>) -> Vec<String> {
    match value {
        Some(Value::String(role)) => role
            .split(',')
            .map(str::trim)
            .filter(|role| !role.is_empty())
            .map(str::to_owned)
            .collect(),
        Some(Value::Array(roles)) => roles
            .iter()
            .filter_map(Value::as_str)
            .flat_map(|role| role.split(','))
            .map(str::trim)
            .filter(|role| !role.is_empty())
            .map(str::to_owned)
            .collect(),
        _ => Vec::new(),
    }
}

async fn get_invitation(
    State(state): State<AppState>,
    headers: HeaderMap,
    axum::extract::RawQuery(raw_query): axum::extract::RawQuery,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let query = raw_query_object(&raw_query);
    let Some(invitation_id) = validate_query_string_field(&query, "id", true)? else {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "BAD_REQUEST",
            "Invitation not found!",
        ));
    };
    let Some(user) = authenticate_session_user(&state, &headers).await else {
        return Err(error(
            StatusCode::UNAUTHORIZED,
            "UNAUTHORIZED",
            "Not authenticated",
        ));
    };
    let db = database(&state)?;
    let Some(row) = invitation_row_by_id(db.pool(), &invitation_id).await else {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "BAD_REQUEST",
            "Invitation not found!",
        ));
    };
    if row.4 != "pending" || row.5 < Utc::now() {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "BAD_REQUEST",
            "Invitation not found!",
        ));
    }
    if !row.2.eq_ignore_ascii_case(&user.email) {
        return Err(error(
            StatusCode::FORBIDDEN,
            "YOU_ARE_NOT_THE_RECIPIENT_OF_THE_INVITATION",
            "You are not the recipient of the invitation",
        ));
    }
    let organization: Option<(String, String)> =
        sqlx::query_as(r#"SELECT name,slug FROM organization WHERE id=$1"#)
            .bind(&row.1)
            .fetch_optional(db.pool())
            .await
            .map_err(|err| {
                error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "ORGANIZATION_LOOKUP_FAILED",
                    &err.to_string(),
                )
            })?;
    let Some((organization_name, organization_slug)) = organization else {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "ORGANIZATION_NOT_FOUND",
            "Organization not found",
        ));
    };
    let inviter_email: Option<String> = sqlx::query_scalar(
        r#"SELECT u.email FROM member m JOIN "user" u ON u.id=m."userId" WHERE m."userId"=$1 AND m."organizationId"=$2"#,
    )
    .bind(&row.6)
    .bind(&row.1)
    .fetch_optional(db.pool())
    .await
    .map_err(|err| {
        error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "INVITER_LOOKUP_FAILED",
            &err.to_string(),
        )
    })?;
    let Some(inviter_email) = inviter_email else {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "INVITER_IS_NO_LONGER_A_MEMBER_OF_THE_ORGANIZATION",
            "Inviter is no longer a member of the organization",
        ));
    };
    let mut payload = invitation_json(row);
    payload["organizationName"] = json!(organization_name);
    payload["organizationSlug"] = json!(organization_slug);
    payload["inviterEmail"] = json!(inviter_email);
    Ok(Json(payload))
}

async fn invite_member(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let object = json_body_object(&body)?;
    let mut issues = Vec::new();
    required_string_field(object, "email", &mut issues);
    match object.get("role") {
        Some(Value::String(_)) => {}
        Some(Value::Array(values)) if values.iter().all(Value::is_string) => {}
        _ => issues.push("[body.role] Invalid input".to_owned()),
    }
    optional_string(object, "organizationId", &mut issues);
    optional_bool(object, "resend", &mut issues);
    if let Some(value) = object.get("teamId") {
        let valid = value.is_string()
            || value
                .as_array()
                .is_some_and(|values| values.iter().all(Value::is_string));
        if !valid {
            issues.push("[body.teamId] Invalid input".to_owned());
        }
    }
    if !issues.is_empty() {
        return Err(validation_error(issues));
    }
    let (user_id, token, db) = organization_session_context(&state, &headers).await?;
    let Some(organization_id) = resolve_organization_id(
        db.pool(),
        &token,
        body.get("organizationId").and_then(Value::as_str),
        None,
    )
    .await?
    else {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "ORGANIZATION_NOT_FOUND",
            "Organization not found",
        ));
    };
    let Some(member_role) = organization_member_role(db.pool(), &organization_id, &user_id).await
    else {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "MEMBER_NOT_FOUND",
            "Member not found",
        ));
    };
    if !organization_admin_role(&member_role) {
        return Err(error(
            StatusCode::FORBIDDEN,
            "YOU_ARE_NOT_ALLOWED_TO_INVITE_USERS_TO_THIS_ORGANIZATION",
            "You are not allowed to invite users to this organization",
        ));
    }
    let email = body
        .get("email")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_lowercase();
    if !valid_email(&email) {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "INVALID_EMAIL",
            "Invalid email",
        ));
    }
    let roles = parse_invitation_roles(body.get("role"));
    let invalid_roles = roles
        .iter()
        .filter(|role| !matches!(role.as_str(), "owner" | "admin" | "member"))
        .cloned()
        .collect::<Vec<_>>();
    if !invalid_roles.is_empty() {
        let message = format!("ROLE_NOT_FOUND: {}", invalid_roles.join(", "));
        return Err(error(StatusCode::BAD_REQUEST, "ROLE_NOT_FOUND", &message));
    }
    if roles.iter().any(|role| role == "owner")
        && !member_role.split(',').any(|part| part.trim() == "owner")
    {
        return Err(error(
            StatusCode::FORBIDDEN,
            "YOU_ARE_NOT_ALLOWED_TO_INVITE_USER_WITH_THIS_ROLE",
            "You are not allowed to invite a user with this role",
        ));
    }
    let existing_member: Option<String> = sqlx::query_scalar(r#"SELECT m.id FROM member m JOIN "user" u ON u.id=m."userId" WHERE lower(u.email)=$1 AND m."organizationId"=$2"#)
        .bind(&email).bind(&organization_id).fetch_optional(db.pool()).await
        .map_err(|err| error(StatusCode::INTERNAL_SERVER_ERROR, "MEMBER_LOOKUP_FAILED", &err.to_string()))?;
    if existing_member.is_some() {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "USER_IS_ALREADY_A_MEMBER_OF_THIS_ORGANIZATION",
            "User is already a member of this organization",
        ));
    }
    let pending: Option<InvitationRow> = sqlx::query_as::<_, InvitationRow>(r#"SELECT id,"organizationId",email,role,status,"expiresAt","inviterId" FROM invitation WHERE lower(email)=$1 AND "organizationId"=$2 AND status='pending' AND "expiresAt" > now() ORDER BY "expiresAt" DESC LIMIT 1"#)
        .bind(&email).bind(&organization_id).fetch_optional(db.pool()).await
        .map_err(|err| error(StatusCode::INTERNAL_SERVER_ERROR, "INVITATION_LOOKUP_FAILED", &err.to_string()))?;
    if let Some(existing) = pending {
        if body.get("resend").and_then(Value::as_bool) == Some(true) {
            let expires = Utc::now() + Duration::hours(48);
            sqlx::query(r#"UPDATE invitation SET "expiresAt"=$1 WHERE id=$2"#)
                .bind(expires)
                .bind(&existing.0)
                .execute(db.pool())
                .await
                .ok();
            let mut row = existing;
            row.5 = expires;
            return Ok(Json(invitation_json(row)));
        }
        return Err(error(
            StatusCode::BAD_REQUEST,
            "USER_IS_ALREADY_INVITED_TO_THIS_ORGANIZATION",
            "User is already invited to this organization",
        ));
    }
    let pending_count: i64 = sqlx::query_scalar(
        r#"SELECT count(*) FROM invitation WHERE "organizationId"=$1 AND status='pending' AND "expiresAt" > now()"#,
    )
    .bind(&organization_id)
    .fetch_one(db.pool())
    .await
    .map_err(|err| {
        error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "INVITATION_LOOKUP_FAILED",
            &err.to_string(),
        )
    })?;
    if pending_count >= 100 {
        return Err(error(
            StatusCode::FORBIDDEN,
            "INVITATION_LIMIT_REACHED",
            "Invitation limit reached",
        ));
    }
    let id = generate_better_auth_id();
    let role = roles.join(",");
    let expires = Utc::now() + Duration::hours(48);
    sqlx::query(r#"INSERT INTO invitation (id,"organizationId",email,role,status,"expiresAt","inviterId") VALUES ($1,$2,$3,$4,'pending',$5,$6)"#)
        .bind(&id).bind(&organization_id).bind(&email).bind(&role).bind(expires).bind(&user_id)
        .execute(db.pool()).await
        .map_err(|err| error(StatusCode::INTERNAL_SERVER_ERROR, "INVITATION_CREATE_FAILED", &err.to_string()))?;
    Ok(Json(invitation_json((
        id,
        organization_id,
        email,
        role,
        "pending".into(),
        expires,
        user_id,
    ))))
}

async fn list_invitations(
    State(state): State<AppState>,
    headers: HeaderMap,
    axum::extract::RawQuery(raw_query): axum::extract::RawQuery,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let query = raw_query_object(&raw_query);
    let organization_id_query = validate_query_string_field(&query, "organizationId", false)?;
    let (user_id, token, db) = organization_session_context(&state, &headers).await?;
    let Some(organization_id) =
        resolve_organization_id(db.pool(), &token, organization_id_query.as_deref(), None).await?
    else {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({"message":"Organization ID is required"})),
        ));
    };
    if organization_member_role(db.pool(), &organization_id, &user_id)
        .await
        .is_none()
    {
        return Err((
            StatusCode::FORBIDDEN,
            Json(json!({"message":"You are not a member of this organization"})),
        ));
    }
    let rows: Vec<InvitationRow> = sqlx::query_as(r#"SELECT id,"organizationId",email,role,status,"expiresAt","inviterId" FROM invitation WHERE "organizationId"=$1 ORDER BY "expiresAt" DESC"#)
        .bind(&organization_id).fetch_all(db.pool()).await
        .map_err(|err| error(StatusCode::INTERNAL_SERVER_ERROR, "INVITATION_LIST_FAILED", &err.to_string()))?;
    Ok(Json(Value::Array(
        rows.into_iter().map(invitation_json).collect(),
    )))
}

async fn list_user_invitations(
    State(state): State<AppState>,
    headers: HeaderMap,
    axum::extract::RawQuery(raw_query): axum::extract::RawQuery,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let query = raw_query_object(&raw_query);
    let email_query = validate_query_string_field(&query, "email", false)?;
    if email_query.is_some_and(|value| !value.is_empty()) {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "BAD_REQUEST",
            "User email cannot be passed for client side API calls.",
        ));
    }
    let Some(user) = authenticate_session_user(&state, &headers).await else {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "BAD_REQUEST",
            "Missing session headers, or email query parameter.",
        ));
    };
    if !user.email_verified {
        return Err(error(
            StatusCode::FORBIDDEN,
            "EMAIL_VERIFICATION_REQUIRED_FOR_INVITATION",
            "Email verification required to view or list invitations for the session email",
        ));
    }
    let user_id = user.id;
    let email = user.email;
    let db = database(&state)?;
    let rows: Vec<InvitationRow> = sqlx::query_as(r#"SELECT id,"organizationId",email,role,status,"expiresAt","inviterId" FROM invitation WHERE lower(email)=lower($1) AND status='pending' ORDER BY "expiresAt" DESC"#)
        .bind(email).fetch_all(db.pool()).await
        .map_err(|err| error(StatusCode::INTERNAL_SERVER_ERROR, "INVITATION_LIST_FAILED", &err.to_string()))?;
    Ok(Json(Value::Array(
        rows.into_iter().map(invitation_json).collect(),
    )))
}

async fn cancel_invitation(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let object = json_body_object(&body)?;
    let mut issues = Vec::new();
    required_string_field(object, "invitationId", &mut issues);
    if !issues.is_empty() {
        return Err(validation_error(issues));
    }
    let (user_id, _, db) = organization_session_context(&state, &headers).await?;
    let Some(invitation_id) = body.get("invitationId").and_then(Value::as_str) else {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "INVITATION_NOT_FOUND",
            "Invitation not found",
        ));
    };
    let Some(row) = invitation_row_by_id(db.pool(), invitation_id).await else {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "INVITATION_NOT_FOUND",
            "Invitation not found",
        ));
    };
    let Some(role) = organization_member_role(db.pool(), &row.1, &user_id).await else {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "MEMBER_NOT_FOUND",
            "Member not found",
        ));
    };
    if !organization_admin_role(&role) {
        return Err(error(
            StatusCode::FORBIDDEN,
            "YOU_ARE_NOT_ALLOWED_TO_CANCEL_THIS_INVITATION",
            "You are not allowed to cancel this invitation",
        ));
    }
    sqlx::query("UPDATE invitation SET status='canceled' WHERE id=$1")
        .bind(invitation_id)
        .execute(db.pool())
        .await
        .map_err(|err| {
            error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "INVITATION_UPDATE_FAILED",
                &err.to_string(),
            )
        })?;
    let mut invitation = invitation_json(row);
    invitation["status"] = json!("canceled");
    Ok(Json(invitation))
}

async fn accept_invitation(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let object = json_body_object(&body)?;
    let mut issues = Vec::new();
    required_string_field(object, "invitationId", &mut issues);
    if !issues.is_empty() {
        return Err(validation_error(issues));
    }
    let (user_id, token, db) = organization_session_context(&state, &headers).await?;
    let Some(invitation_id) = body.get("invitationId").and_then(Value::as_str) else {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "INVITATION_NOT_FOUND",
            "Invitation not found",
        ));
    };
    let Some(row) = invitation_row_by_id(db.pool(), invitation_id).await else {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "INVITATION_NOT_FOUND",
            "Invitation not found",
        ));
    };
    if row.4 != "pending" || row.5 <= Utc::now() {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "INVITATION_NOT_FOUND",
            "Invitation not found",
        ));
    }
    let email = user_email_by_id(db.pool(), &user_id)
        .await
        .unwrap_or_default();
    if !email.eq_ignore_ascii_case(&row.2) {
        return Err(error(
            StatusCode::FORBIDDEN,
            "YOU_ARE_NOT_THE_RECIPIENT_OF_THE_INVITATION",
            "You are not the recipient of the invitation",
        ));
    }
    let organization_exists: bool =
        sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM organization WHERE id=$1)")
            .bind(&row.1)
            .fetch_one(db.pool())
            .await
            .unwrap_or(false);
    if !organization_exists {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "ORGANIZATION_NOT_FOUND",
            "Organization not found",
        ));
    }
    let members_count: i64 =
        sqlx::query_scalar(r#"SELECT count(*) FROM member WHERE "organizationId"=$1"#)
            .bind(&row.1)
            .fetch_one(db.pool())
            .await
            .unwrap_or(0);
    if members_count >= 100 {
        return Err(error(
            StatusCode::FORBIDDEN,
            "ORGANIZATION_MEMBERSHIP_LIMIT_REACHED",
            "Organization membership limit reached",
        ));
    }
    let mut tx = db.pool().begin().await.map_err(|err| {
        error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "INVITATION_TRANSACTION_FAILED",
            &err.to_string(),
        )
    })?;
    let updated =
        sqlx::query("UPDATE invitation SET status='accepted' WHERE id=$1 AND status='pending'")
            .bind(invitation_id)
            .execute(&mut *tx)
            .await
            .map_err(|err| {
                error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "INVITATION_UPDATE_FAILED",
                    &err.to_string(),
                )
            })?;
    if updated.rows_affected() == 0 {
        tx.rollback().await.ok();
        return Err(error(
            StatusCode::BAD_REQUEST,
            "INVITATION_NOT_FOUND",
            "Invitation not found",
        ));
    }
    let member_id = generate_better_auth_id();
    let created_at = Utc::now();
    if let Err(err) = sqlx::query(r#"INSERT INTO member (id,"organizationId","userId",role,"createdAt") VALUES ($1,$2,$3,$4,$5)"#)
        .bind(&member_id).bind(&row.1).bind(&user_id).bind(&row.3).bind(created_at)
        .execute(&mut *tx).await
    {
        tx.rollback().await.ok();
        return Err(error(StatusCode::INTERNAL_SERVER_ERROR, "MEMBER_CREATE_FAILED", &err.to_string()));
    }
    if let Err(err) = sqlx::query(r#"UPDATE session SET "activeOrganizationId"=$1 WHERE token=$2"#)
        .bind(&row.1)
        .bind(&token)
        .execute(&mut *tx)
        .await
    {
        tx.rollback().await.ok();
        return Err(error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "SESSION_UPDATE_FAILED",
            &err.to_string(),
        ));
    }
    tx.commit().await.map_err(|err| {
        error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "INVITATION_TRANSACTION_FAILED",
            &err.to_string(),
        )
    })?;
    let mut invitation = invitation_json(row.clone());
    invitation["status"] = json!("accepted");
    Ok(Json(json!({
        "invitation":invitation,
        "member":{"id":member_id,"organizationId":row.1,"userId":user_id,"role":row.3,"createdAt":js_date(created_at)}
    })))
}

async fn reject_invitation(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let object = json_body_object(&body)?;
    let mut issues = Vec::new();
    required_string_field(object, "invitationId", &mut issues);
    if !issues.is_empty() {
        return Err(validation_error(issues));
    }
    let (user_id, _, db) = organization_session_context(&state, &headers).await?;
    let Some(invitation_id) = body.get("invitationId").and_then(Value::as_str) else {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "INVITATION_NOT_FOUND",
            "Invitation not found",
        ));
    };
    let Some(row) = invitation_row_by_id(db.pool(), invitation_id).await else {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "INVITATION_NOT_FOUND",
            "Invitation not found",
        ));
    };
    if row.4 != "pending" {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "INVITATION_NOT_FOUND",
            "Invitation not found!",
        ));
    }
    let email = user_email_by_id(db.pool(), &user_id)
        .await
        .unwrap_or_default();
    if !email.eq_ignore_ascii_case(&row.2) {
        return Err(error(
            StatusCode::FORBIDDEN,
            "YOU_ARE_NOT_THE_RECIPIENT_OF_THE_INVITATION",
            "You are not the recipient of the invitation",
        ));
    }
    sqlx::query("UPDATE invitation SET status='rejected' WHERE id=$1 AND status='pending'")
        .bind(invitation_id)
        .execute(db.pool())
        .await
        .map_err(|err| {
            error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "INVITATION_UPDATE_FAILED",
                &err.to_string(),
            )
        })?;
    let mut invitation = invitation_json(row);
    invitation["status"] = json!("rejected");
    Ok(Json(json!({"invitation":invitation,"member":null})))
}

async fn member_row_by_id(
    pool: &sqlx::PgPool,
    member_id: &str,
) -> Option<(String, String, String, String, chrono::DateTime<Utc>)> {
    sqlx::query_as::<_, (String, String, String, String, chrono::DateTime<Utc>)>(
        r#"SELECT id,"organizationId","userId",role,"createdAt" FROM member WHERE id=$1"#,
    )
    .bind(member_id)
    .fetch_optional(pool)
    .await
    .ok()
    .flatten()
}

fn role_list(role: &str) -> Vec<&str> {
    role.split(',')
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .collect()
}

async fn get_active_member(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let (user_id, token, db) = organization_session_context(&state, &headers).await?;
    let Some(organization_id) = active_organization_id(db.pool(), &token).await else {
        return Ok(Json(Value::Null));
    };
    let row: Option<(String, String, String, String, chrono::DateTime<Utc>)> = sqlx::query_as(r#"SELECT id,"organizationId","userId",role,"createdAt" FROM member WHERE "organizationId"=$1 AND "userId"=$2"#)
        .bind(&organization_id).bind(&user_id).fetch_optional(db.pool()).await
        .map_err(|err| error(StatusCode::INTERNAL_SERVER_ERROR, "MEMBER_LOOKUP_FAILED", &err.to_string()))?;
    Ok(Json(row.map(|(id, org, user, role, created)| json!({"id":id,"organizationId":org,"userId":user,"role":role,"createdAt":js_date(created)})).unwrap_or(Value::Null)))
}

fn organization_role_statements(role: &str) -> &'static [(&'static str, &'static [&'static str])] {
    const MEMBER: &[(&str, &[&str])] = &[
        ("organization", &[]),
        ("member", &[]),
        ("invitation", &[]),
        ("team", &[]),
        ("ac", &["read"]),
    ];
    const ADMIN: &[(&str, &[&str])] = &[
        ("organization", &["update"]),
        ("member", &["create", "update", "delete"]),
        ("invitation", &["create", "cancel"]),
        ("team", &["create", "update", "delete"]),
        ("ac", &["create", "read", "update", "delete"]),
    ];
    const OWNER: &[(&str, &[&str])] = &[
        ("organization", &["update", "delete"]),
        ("member", &["create", "update", "delete"]),
        ("invitation", &["create", "cancel"]),
        ("team", &["create", "update", "delete"]),
        ("ac", &["create", "read", "update", "delete"]),
    ];
    match role {
        "owner" => OWNER,
        "admin" => ADMIN,
        "member" => MEMBER,
        _ => &[],
    }
}

fn organization_role_allows(role: &str, requested: &Value) -> bool {
    let Some(requested) = requested.as_object() else {
        return false;
    };
    if requested.is_empty() {
        return false;
    }
    'roles: for role in role.split(',').map(str::trim) {
        let statements = organization_role_statements(role);
        let mut authorized_any = false;
        for (resource, actions) in requested {
            let Some(actions) = actions.as_array() else {
                continue 'roles;
            };
            if actions.is_empty() {
                continue 'roles;
            }
            let allowed = statements
                .iter()
                .find(|(name, _)| name == resource)
                .map(|(_, actions)| *actions)
                .unwrap_or(&[]);
            if !actions.iter().all(|action| {
                action
                    .as_str()
                    .is_some_and(|action| allowed.contains(&action))
            }) {
                continue 'roles;
            }
            authorized_any = true;
        }
        if authorized_any {
            return true;
        }
    }
    false
}

async fn organization_has_permission(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let Some(token) = session_token_from_headers(&headers, state.secure_cookies) else {
        return Err(error(
            StatusCode::UNAUTHORIZED,
            "UNAUTHORIZED",
            "Not authenticated",
        ));
    };
    let db = database(&state)?;
    let Some(user) = get_session_user(db.pool(), &token).await.ok().flatten() else {
        return Err(error(
            StatusCode::UNAUTHORIZED,
            "UNAUTHORIZED",
            "Not authenticated",
        ));
    };
    let session_organization: Option<(Option<String>,)> =
        sqlx::query_as(r#"SELECT "activeOrganizationId" FROM session WHERE token=$1"#)
            .bind(&token)
            .fetch_optional(db.pool())
            .await
            .map_err(|err| {
                error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "SESSION_LOOKUP_FAILED",
                    &err.to_string(),
                )
            })?;
    let organization_id = body
        .get("organizationId")
        .and_then(Value::as_str)
        .map(str::to_owned)
        .or_else(|| session_organization.and_then(|row| row.0));
    let Some(organization_id) = organization_id.filter(|value| !value.is_empty()) else {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "NO_ACTIVE_ORGANIZATION",
            "No active organization",
        ));
    };
    let Some(role) = organization_member_role(db.pool(), &organization_id, &user.id).await else {
        return Err(error(
            StatusCode::UNAUTHORIZED,
            "USER_IS_NOT_A_MEMBER_OF_THE_ORGANIZATION",
            "User is not a member of the organization",
        ));
    };
    let success = organization_role_allows(&role, &body["permissions"]);
    Ok(Json(json!({"error":null,"success":success})))
}

async fn get_active_member_role(
    State(state): State<AppState>,
    headers: HeaderMap,
    axum::extract::RawQuery(raw_query): axum::extract::RawQuery,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let raw_query = raw_query_object(&raw_query);
    let mut query = std::collections::HashMap::new();
    for key in ["userId", "organizationId", "organizationSlug"] {
        if let Some(value) = validate_query_string_field(&raw_query, key, false)? {
            query.insert(key.to_owned(), value);
        }
    }
    let (user_id, token, db) = organization_session_context(&state, &headers).await?;
    let Some(organization_id) =
        resolve_member_query_organization(db.pool(), &token, &query).await?
    else {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "NO_ACTIVE_ORGANIZATION",
            "No active organization",
        ));
    };
    let Some(role) = organization_member_role(db.pool(), &organization_id, &user_id).await else {
        return Err(not_organization_member_error());
    };
    if let Some(target_user_id) = query
        .get("userId")
        .map(String::as_str)
        .filter(|value| !value.is_empty())
    {
        let Some(target_role) =
            organization_member_role(db.pool(), &organization_id, target_user_id).await
        else {
            return Err(not_organization_member_error());
        };
        return Ok(Json(json!({"role":target_role})));
    }
    Ok(Json(json!({"role":role})))
}

async fn remove_member(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let object = json_body_object(&body)?;
    let mut issues = Vec::new();
    required_string_field(object, "memberIdOrEmail", &mut issues);
    optional_string(object, "organizationId", &mut issues);
    if !issues.is_empty() {
        return Err(validation_error(issues));
    }
    let (user_id, token, db) = organization_session_context(&state, &headers).await?;
    let Some(organization_id) = resolve_organization_id(
        db.pool(),
        &token,
        body.get("organizationId").and_then(Value::as_str),
        None,
    )
    .await?
    else {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "NO_ACTIVE_ORGANIZATION",
            "No active organization",
        ));
    };
    let Some(actor_role) = organization_member_role(db.pool(), &organization_id, &user_id).await
    else {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "MEMBER_NOT_FOUND",
            "Member not found",
        ));
    };
    let target_key = body
        .get("memberIdOrEmail")
        .and_then(Value::as_str)
        .unwrap_or_default();
    if target_key.is_empty() {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "MEMBER_NOT_FOUND",
            "Member not found",
        ));
    }
    let target: Option<(String, String, String, String, chrono::DateTime<Utc>)> = if target_key
        .contains('@')
    {
        sqlx::query_as(
            r#"SELECT m.id,m."organizationId",m."userId",m.role,m."createdAt" FROM member m JOIN "user" u ON u.id=m."userId" WHERE lower(u.email)=lower($1) AND m."organizationId"=$2"#,
        )
        .bind(target_key).bind(&organization_id).fetch_optional(db.pool()).await.ok().flatten()
    } else {
        member_row_by_id(db.pool(), target_key).await
    };
    let Some((member_id, member_org, member_user, member_role, member_created)) = target else {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "MEMBER_NOT_FOUND",
            "Member not found",
        ));
    };
    if role_list(&member_role).contains(&"owner") {
        let owner_error = || {
            error(
                StatusCode::BAD_REQUEST,
                "YOU_CANNOT_LEAVE_THE_ORGANIZATION_AS_THE_ONLY_OWNER",
                "You cannot leave the organization as the only owner",
            )
        };
        if !role_list(&actor_role).contains(&"owner") {
            return Err(owner_error());
        }
        let roles: Vec<String> =
            sqlx::query_scalar(r#"SELECT role FROM member WHERE "organizationId"=$1"#)
                .bind(&organization_id)
                .fetch_all(db.pool())
                .await
                .unwrap_or_default();
        let owners = roles
            .iter()
            .filter(|role| role_list(role).contains(&"owner"))
            .count();
        if owners <= 1 {
            return Err(owner_error());
        }
    }
    if !organization_admin_role(&actor_role) {
        return Err(error(
            StatusCode::UNAUTHORIZED,
            "YOU_ARE_NOT_ALLOWED_TO_DELETE_THIS_MEMBER",
            "You are not allowed to delete this member",
        ));
    }
    if member_org != organization_id {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "MEMBER_NOT_FOUND",
            "Member not found",
        ));
    }
    sqlx::query(r#"DELETE FROM member WHERE id=$1"#)
        .bind(&member_id)
        .execute(db.pool())
        .await
        .map_err(|err| {
            error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "MEMBER_DELETE_FAILED",
                &err.to_string(),
            )
        })?;
    if member_user == user_id
        && active_organization_id(db.pool(), &token).await.as_deref()
            == Some(organization_id.as_str())
    {
        sqlx::query(r#"UPDATE session SET "activeOrganizationId"=NULL WHERE token=$1"#)
            .bind(&token)
            .execute(db.pool())
            .await
            .ok();
    }
    Ok(Json(
        json!({"member":{"id":member_id,"organizationId":member_org,"userId":member_user,"role":member_role,"createdAt":js_date(member_created)}}),
    ))
}

async fn update_member_role(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let object = json_body_object(&body)?;
    let mut issues = Vec::new();
    match object.get("role") {
        Some(Value::String(_)) => {}
        Some(Value::Array(values)) if values.iter().all(Value::is_string) => {}
        _ => issues.push("[body.role] Invalid input".to_owned()),
    }
    required_string_field(object, "memberId", &mut issues);
    optional_string(object, "organizationId", &mut issues);
    if !issues.is_empty() {
        return Err(validation_error(issues));
    }
    let (user_id, token, db) = organization_session_context(&state, &headers).await?;
    let Some(organization_id) = resolve_organization_id(
        db.pool(),
        &token,
        body.get("organizationId").and_then(Value::as_str),
        None,
    )
    .await?
    else {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "NO_ACTIVE_ORGANIZATION",
            "No active organization",
        ));
    };
    let Some(actor_role) = organization_member_role(db.pool(), &organization_id, &user_id).await
    else {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "MEMBER_NOT_FOUND",
            "Member not found",
        ));
    };
    if !organization_admin_role(&actor_role) {
        return Err(error(
            StatusCode::FORBIDDEN,
            "YOU_ARE_NOT_ALLOWED_TO_UPDATE_THIS_MEMBER",
            "You are not allowed to update this member",
        ));
    }
    let Some(member_id) = body.get("memberId").and_then(Value::as_str) else {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "MEMBER_NOT_FOUND",
            "Member not found",
        ));
    };
    let roles = parse_invitation_roles(body.get("role"));
    let invalid_roles = roles
        .iter()
        .filter(|role| !matches!(role.as_str(), "owner" | "admin" | "member"))
        .cloned()
        .collect::<Vec<_>>();
    if roles.is_empty() || !invalid_roles.is_empty() {
        let message = if invalid_roles.is_empty() {
            "ROLE_NOT_FOUND".to_owned()
        } else {
            format!("ROLE_NOT_FOUND: {}", invalid_roles.join(", "))
        };
        return Err(error(StatusCode::BAD_REQUEST, "ROLE_NOT_FOUND", &message));
    }
    let Some((_, member_org, _, old_role, created)) = member_row_by_id(db.pool(), member_id).await
    else {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "MEMBER_NOT_FOUND",
            "Member not found",
        ));
    };
    if member_org != organization_id {
        return Err(error(
            StatusCode::FORBIDDEN,
            "YOU_ARE_NOT_ALLOWED_TO_UPDATE_THIS_MEMBER",
            "You are not allowed to update this member",
        ));
    }
    let actor_owner = role_list(&actor_role).contains(&"owner");
    if (role_list(&old_role).contains(&"owner") || roles.iter().any(|role| role == "owner"))
        && !actor_owner
    {
        return Err(error(
            StatusCode::FORBIDDEN,
            "YOU_ARE_NOT_ALLOWED_TO_UPDATE_THIS_MEMBER",
            "You are not allowed to update this member",
        ));
    }
    let target_user_before: String =
        sqlx::query_scalar("SELECT \"userId\" FROM member WHERE id=$1")
            .bind(member_id)
            .fetch_one(db.pool())
            .await
            .unwrap_or_default();
    if actor_owner
        && target_user_before == user_id
        && role_list(&old_role).contains(&"owner")
        && !roles.iter().any(|role| role == "owner")
    {
        let owners: i64 = sqlx::query_scalar(
            r#"SELECT count(*) FROM member WHERE "organizationId"=$1 AND position('owner' in role)>0"#,
        )
        .bind(&organization_id)
        .fetch_one(db.pool())
        .await
        .unwrap_or(0);
        if owners <= 1 {
            return Err(error(
                StatusCode::BAD_REQUEST,
                "YOU_CANNOT_LEAVE_THE_ORGANIZATION_WITHOUT_AN_OWNER",
                "You cannot leave the organization without an owner",
            ));
        }
    }
    let new_role = roles.join(",");
    sqlx::query("UPDATE member SET role=$1 WHERE id=$2")
        .bind(&new_role)
        .bind(member_id)
        .execute(db.pool())
        .await
        .map_err(|err| {
            error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "MEMBER_UPDATE_FAILED",
                &err.to_string(),
            )
        })?;
    Ok(Json(
        json!({"id":member_id,"organizationId":organization_id,"userId":target_user_before,"role":new_role,"createdAt":js_date(created)}),
    ))
}

fn admin_user_json(
    row: &(
        String,
        String,
        String,
        bool,
        Option<String>,
        String,
        bool,
        Option<String>,
        Option<chrono::DateTime<Utc>>,
        chrono::DateTime<Utc>,
        chrono::DateTime<Utc>,
    ),
) -> Value {
    json!({
        "id":row.0,"name":row.1,"email":row.2,"emailVerified":row.3,"image":row.4,"role":row.5,
        "banned":row.6,"banReason":row.7,"banExpires":js_date_option(row.8),"createdAt":js_date(row.9),"updatedAt":js_date(row.10)
    })
}

type AdminUserRow = (
    String,
    String,
    String,
    bool,
    Option<String>,
    String,
    bool,
    Option<String>,
    Option<chrono::DateTime<Utc>>,
    chrono::DateTime<Utc>,
    chrono::DateTime<Utc>,
);

async fn require_admin_user(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<(String, wwv_persistence::Database), (StatusCode, Json<Value>)> {
    let Some(user_id) = authenticate_session(state, headers).await else {
        return Err(error(
            StatusCode::UNAUTHORIZED,
            "UNAUTHORIZED",
            "Unauthorized",
        ));
    };
    let db = database(state)?.clone();
    let role: Option<String> = sqlx::query_scalar(r#"SELECT role FROM "user" WHERE id=$1"#)
        .bind(&user_id)
        .fetch_optional(db.pool())
        .await
        .ok()
        .flatten();
    let is_admin = role
        .as_deref()
        .map(|role| role.split(',').any(|part| part.trim() == "admin"))
        .unwrap_or(false);
    if !is_admin {
        return Err(error(
            StatusCode::FORBIDDEN,
            "YOU_ARE_NOT_AN_ADMIN",
            "You are not an admin",
        ));
    }
    Ok((user_id, db))
}

fn admin_permission_allowed(role: &str, permissions: &serde_json::Map<String, Value>) -> bool {
    const ADMIN_USER: &[&str] = &[
        "create",
        "list",
        "set-role",
        "ban",
        "impersonate",
        "delete",
        "set-password",
        "set-email",
        "get",
        "update",
    ];
    const ADMIN_SESSION: &[&str] = &["list", "revoke", "delete"];
    let is_admin = role.split(',').any(|part| part.trim() == "admin");
    permissions.iter().all(|(resource, actions)| {
        let Some(actions) = actions.as_array() else {
            return false;
        };
        actions.iter().all(|action| {
            let Some(action) = action.as_str() else {
                return false;
            };
            is_admin
                && match resource.as_str() {
                    "user" => ADMIN_USER.contains(&action),
                    "session" => ADMIN_SESSION.contains(&action),
                    _ => false,
                }
        })
    })
}

fn admin_user_column(field: &str) -> Option<&'static str> {
    Some(match field {
        "id" => "id",
        "name" => "name",
        "email" => "email",
        "emailVerified" => "\"emailVerified\"",
        "image" => "image",
        "role" => "role",
        "banned" => "banned",
        "banReason" => "\"banReason\"",
        "banExpires" => "\"banExpires\"",
        "createdAt" => "\"createdAt\"",
        "updatedAt" => "\"updatedAt\"",
        _ => return None,
    })
}

fn append_admin_user_filters<'a>(
    qb: &mut sqlx::QueryBuilder<'a, sqlx::Postgres>,
    query: &'a std::collections::HashMap<String, String>,
) -> Result<(), ()> {
    let mut append_condition = |qb: &mut sqlx::QueryBuilder<'a, sqlx::Postgres>,
                                field: &str,
                                operator: &str,
                                value: &'a str|
     -> Result<(), ()> {
        let Some(column) = admin_user_column(field) else {
            return Err(());
        };
        qb.push(" AND ").push(column);
        match operator {
            "eq" => {
                qb.push(" = ").push_bind(value);
            }
            "ne" => {
                qb.push(" <> ").push_bind(value);
            }
            "lt" => {
                qb.push(" < ").push_bind(value);
            }
            "lte" => {
                qb.push(" <= ").push_bind(value);
            }
            "gt" => {
                qb.push(" > ").push_bind(value);
            }
            "gte" => {
                qb.push(" >= ").push_bind(value);
            }
            "in" => {
                qb.push(" IN (").push_bind(value).push(")");
            }
            "not_in" => {
                qb.push(" NOT IN (").push_bind(value).push(")");
            }
            "contains" => {
                qb.push(" LIKE '%' || ").push_bind(value).push(" || '%'");
            }
            "starts_with" => {
                qb.push(" LIKE ").push_bind(value).push(" || '%'");
            }
            "ends_with" => {
                qb.push(" LIKE '%' || ").push_bind(value);
            }
            _ => return Err(()),
        }
        Ok(())
    };
    if let Some(value) = query.get("searchValue").filter(|value| !value.is_empty()) {
        let field = query
            .get("searchField")
            .map(String::as_str)
            .unwrap_or("email");
        let operator = query
            .get("searchOperator")
            .map(String::as_str)
            .unwrap_or("contains");
        if !matches!(field, "email" | "name")
            || !matches!(operator, "contains" | "starts_with" | "ends_with")
        {
            return Err(());
        }
        append_condition(qb, field, operator, value)?;
    }
    if let Some(value) = query.get("filterValue") {
        let field = query
            .get("filterField")
            .map(String::as_str)
            .unwrap_or("email");
        let operator = query
            .get("filterOperator")
            .map(String::as_str)
            .unwrap_or("eq");
        append_condition(qb, field, operator, value)?;
    }
    Ok(())
}

fn admin_list_users_fallback() -> Json<Value> {
    Json(json!({"users":[],"total":0}))
}

async fn admin_list_users(
    State(state): State<AppState>,
    headers: HeaderMap,
    axum::extract::Query(query): axum::extract::Query<std::collections::HashMap<String, String>>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let limit_number = query
        .get("limit")
        .and_then(|raw| raw.parse::<i64>().ok())
        .filter(|value| *value != 0);
    let offset_number = query
        .get("offset")
        .and_then(|raw| raw.parse::<i64>().ok())
        .filter(|value| *value != 0);
    let mut validation_messages = Vec::new();
    if let Some(field) = query.get("searchField") {
        if !matches!(field.as_str(), "email" | "name") {
            validation_messages.push(
                "[query.searchField] Invalid option: expected one of \"email\"|\"name\"".to_owned(),
            );
        }
    }
    if let Some(operator) = query.get("searchOperator") {
        if !matches!(operator.as_str(), "contains" | "starts_with" | "ends_with") {
            validation_messages.push(
                "[query.searchOperator] Invalid option: expected one of \"contains\"|\"starts_with\"|\"ends_with\""
                    .to_owned(),
            );
        }
    }
    if let Some(direction) = query.get("sortDirection") {
        if !matches!(direction.as_str(), "asc" | "desc") {
            validation_messages.push(
                "[query.sortDirection] Invalid option: expected one of \"asc\"|\"desc\"".to_owned(),
            );
        }
    }
    if let Some(operator) = query.get("filterOperator") {
        if !matches!(
            operator.as_str(),
            "eq" | "ne"
                | "lt"
                | "lte"
                | "gt"
                | "gte"
                | "in"
                | "not_in"
                | "contains"
                | "starts_with"
                | "ends_with"
        ) {
            validation_messages.push(
                "[query.filterOperator] Invalid option: expected one of \"eq\"|\"ne\"|\"lt\"|\"lte\"|\"gt\"|\"gte\"|\"in\"|\"not_in\"|\"contains\"|\"starts_with\"|\"ends_with\""
                    .to_owned(),
            );
        }
    }
    if !validation_messages.is_empty() {
        return Err(validation_error(validation_messages));
    }
    let (_, db) = require_admin_user(&state, &headers).await?;
    let mut count_qb =
        sqlx::QueryBuilder::<sqlx::Postgres>::new(r#"SELECT count(*) FROM "user" WHERE TRUE"#);
    if append_admin_user_filters(&mut count_qb, &query).is_err() {
        return Ok(admin_list_users_fallback());
    }
    let total: i64 = match count_qb.build_query_scalar().fetch_one(db.pool()).await {
        Ok(total) => total,
        Err(_) => return Ok(admin_list_users_fallback()),
    };
    let mut list_qb = sqlx::QueryBuilder::<sqlx::Postgres>::new(
        r#"SELECT id,name,email,"emailVerified",image,role,banned,"banReason","banExpires","createdAt","updatedAt" FROM "user" WHERE TRUE"#,
    );
    if append_admin_user_filters(&mut list_qb, &query).is_err() {
        return Ok(admin_list_users_fallback());
    }
    if let Some(sort_by) = query.get("sortBy") {
        let Some(column) = admin_user_column(sort_by) else {
            return Ok(admin_list_users_fallback());
        };
        let direction = match query
            .get("sortDirection")
            .map(String::as_str)
            .unwrap_or("asc")
        {
            "asc" => "ASC",
            "desc" => "DESC",
            _ => return Ok(admin_list_users_fallback()),
        };
        list_qb
            .push(" ORDER BY ")
            .push(column)
            .push(" ")
            .push(direction);
    } else {
        list_qb.push(r#" ORDER BY "createdAt" ASC"#);
    }
    if let Some(limit) = limit_number {
        list_qb.push(" LIMIT ").push_bind(limit);
    }
    if let Some(offset) = offset_number {
        list_qb.push(" OFFSET ").push_bind(offset);
    }
    let rows: Vec<AdminUserRow> = match list_qb.build_query_as().fetch_all(db.pool()).await {
        Ok(rows) => rows,
        Err(_) => return Ok(admin_list_users_fallback()),
    };
    let mut response =
        json!({"users":rows.iter().map(admin_user_json).collect::<Vec<_>>(),"total":total});
    if let Some(limit) = limit_number {
        response["limit"] = json!(limit);
    }
    if let Some(offset) = offset_number {
        response["offset"] = json!(offset);
    }
    Ok(Json(response))
}

async fn admin_set_role(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let object = json_body_object(&body)?;
    let mut issues = Vec::new();
    admin_role_union_issue(object, &mut issues);
    if !issues.is_empty() {
        return Err(validation_error(issues));
    }
    let (_, db) = require_admin_user(&state, &headers).await?;
    let Some(user_id) = body.get("userId").and_then(Value::as_str) else {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "USER_NOT_FOUND",
            "User not found",
        ));
    };
    let roles = parse_invitation_roles(body.get("role"));
    if roles.is_empty()
        || roles
            .iter()
            .any(|role| !matches!(role.as_str(), "admin" | "user"))
    {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "YOU_ARE_NOT_ALLOWED_TO_SET_NON_EXISTENT_VALUE",
            "You are not allowed to set a non-existent role value",
        ));
    }
    if user_row_by_id(db.pool(), user_id).await.is_none() {
        return Err(error(
            StatusCode::NOT_FOUND,
            "USER_NOT_FOUND",
            "User not found",
        ));
    }
    let role = roles.join(",");
    sqlx::query(r#"UPDATE "user" SET role=$1,"updatedAt"=now() WHERE id=$2"#)
        .bind(&role)
        .bind(user_id)
        .execute(db.pool())
        .await
        .map_err(|err| {
            error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "USER_UPDATE_FAILED",
                &err.to_string(),
            )
        })?;
    let Some(row) = user_row_by_id(db.pool(), user_id).await else {
        return Err(error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "USER_UPDATE_FAILED",
            "User update failed",
        ));
    };
    Ok(Json(json!({"user":admin_user_json(&row)})))
}

async fn admin_create_user(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let object = json_body_object(&body)?;
    let mut issues = Vec::new();
    required_string_field(object, "email", &mut issues);
    optional_string(object, "password", &mut issues);
    required_string_field(object, "name", &mut issues);
    if let Some(role) = object.get("role") {
        let valid = role.is_string()
            || role
                .as_array()
                .is_some_and(|items| items.iter().all(Value::is_string));
        if !valid {
            issues.push("[body.role] Invalid input".to_owned());
        }
    }
    if let Some(data) = object.get("data") {
        if !data.is_object() {
            issues.push(format!(
                "[body.data] Invalid input: expected record, received {}",
                zod_type(data)
            ));
        }
    }
    if !issues.is_empty() {
        return Err(validation_error(issues));
    }
    let (_, db) = require_admin_user(&state, &headers).await?;
    let email = body
        .get("email")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .trim()
        .to_lowercase();
    let name = body
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .trim();
    if name.is_empty() {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "BAD_REQUEST",
            "name is required",
        ));
    }
    if email.is_empty() || !email.contains('@') || email.starts_with('@') || email.ends_with('@') {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "INVALID_EMAIL",
            "Invalid email",
        ));
    }
    let exists: bool =
        sqlx::query_scalar(r#"SELECT EXISTS(SELECT 1 FROM "user" WHERE lower(email)=lower($1))"#)
            .bind(&email)
            .fetch_one(db.pool())
            .await
            .unwrap_or(false);
    if exists {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "USER_ALREADY_EXISTS_USE_ANOTHER_EMAIL",
            "User already exists. Use another email.",
        ));
    }
    let requested_role = body
        .get("role")
        .or_else(|| body.get("data").and_then(|data| data.get("role")));
    let roles = if requested_role.is_some() {
        parse_invitation_roles(requested_role)
    } else {
        vec!["user".to_owned()]
    };
    if roles.is_empty()
        || roles
            .iter()
            .any(|role| !matches!(role.as_str(), "admin" | "user"))
    {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "YOU_ARE_NOT_ALLOWED_TO_SET_NON_EXISTENT_VALUE",
            "You are not allowed to set a non-existent role value",
        ));
    }
    let user_id = generate_better_auth_id();
    let role = roles.join(",");
    let mut tx = db.pool().begin().await.map_err(|err| {
        error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "FAILED_TO_CREATE_USER",
            &err.to_string(),
        )
    })?;
    sqlx::query(r#"INSERT INTO "user" (id,name,email,role) VALUES ($1,$2,$3,$4)"#)
        .bind(&user_id)
        .bind(name)
        .bind(&email)
        .bind(&role)
        .execute(&mut *tx)
        .await
        .map_err(|err| {
            error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "FAILED_TO_CREATE_USER",
                &err.to_string(),
            )
        })?;
    if let Some(password) = body
        .get("password")
        .and_then(Value::as_str)
        .filter(|password| !password.is_empty())
    {
        let hash = hash_password_unchecked(password).map_err(|err| {
            error(
                StatusCode::BAD_REQUEST,
                "INVALID_PASSWORD",
                &err.to_string(),
            )
        })?;
        sqlx::query(r#"INSERT INTO account (id,"userId","accountId","providerId",password) VALUES ($1,$2,$2,'credential',$3)"#)
            .bind(generate_better_auth_id())
            .bind(&user_id)
            .bind(hash)
            .execute(&mut *tx)
            .await
            .map_err(|err| {
                error(StatusCode::INTERNAL_SERVER_ERROR, "FAILED_TO_CREATE_USER", &err.to_string())
            })?;
    }
    tx.commit().await.map_err(|err| {
        error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "FAILED_TO_CREATE_USER",
            &err.to_string(),
        )
    })?;
    let Some(row) = user_row_by_id(db.pool(), &user_id).await else {
        return Err(error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "FAILED_TO_CREATE_USER",
            "Failed to create user",
        ));
    };
    Ok(Json(json!({"user":admin_user_json(&row)})))
}

async fn admin_ban_user(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let object = json_body_object(&body)?;
    let mut issues = Vec::new();
    optional_string(object, "banReason", &mut issues);
    if let Some(value) = object.get("banExpiresIn") {
        if !value.is_number() {
            issues.push(format!(
                "[body.banExpiresIn] Invalid input: expected number, received {}",
                zod_type(value)
            ));
        }
    }
    if !issues.is_empty() {
        return Err(validation_error(issues));
    }
    let (actor_id, db) = require_admin_user(&state, &headers).await?;
    let user_id = body
        .get("userId")
        .and_then(Value::as_str)
        .unwrap_or_default();
    if user_row_by_id(db.pool(), user_id).await.is_none() {
        return Err(error(
            StatusCode::NOT_FOUND,
            "USER_NOT_FOUND",
            "User not found",
        ));
    }
    if user_id == actor_id {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "YOU_CANNOT_BAN_YOURSELF",
            "You cannot ban yourself",
        ));
    }
    let reason = body
        .get("banReason")
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .unwrap_or("No reason")
        .to_owned();
    let expires = body
        .get("banExpiresIn")
        .and_then(Value::as_i64)
        .map(|seconds| Utc::now() + Duration::seconds(seconds));
    let mut tx = db.pool().begin().await.map_err(|err| {
        error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "USER_UPDATE_FAILED",
            &err.to_string(),
        )
    })?;
    sqlx::query(r#"UPDATE "user" SET banned=TRUE,"banReason"=$1,"banExpires"=$2,"updatedAt"=now() WHERE id=$3"#)
        .bind(&reason)
        .bind(expires)
        .bind(user_id)
        .execute(&mut *tx)
        .await
        .map_err(|err| {
            error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "USER_UPDATE_FAILED",
                &err.to_string(),
            )
        })?;
    sqlx::query(r#"DELETE FROM session WHERE "userId"=$1"#)
        .bind(user_id)
        .execute(&mut *tx)
        .await
        .map_err(|err| {
            error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "USER_UPDATE_FAILED",
                &err.to_string(),
            )
        })?;
    tx.commit().await.map_err(|err| {
        error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "USER_UPDATE_FAILED",
            &err.to_string(),
        )
    })?;
    let Some(row) = user_row_by_id(db.pool(), user_id).await else {
        return Err(error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "USER_UPDATE_FAILED",
            "User update failed",
        ));
    };
    Ok(Json(json!({"user":admin_user_json(&row)})))
}

async fn admin_unban_user(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let object = json_body_object(&body)?;
    let mut issues = Vec::new();
    match object.get("newPassword") {
        Some(Value::String(text)) if !text.is_empty() => {}
        Some(Value::String(_)) => {
            issues.push("[body.newPassword] newPassword cannot be empty".to_owned())
        }
        Some(value) => issues.push(format!(
            "[body.newPassword] Invalid input: expected string, received {}",
            zod_type(value)
        )),
        None => issues.push(
            "[body.newPassword] Invalid input: expected string, received undefined".to_owned(),
        ),
    }
    if object.get("userId").is_some_and(|v| v.as_str() == Some("")) {
        issues.push("[body.userId] userId cannot be empty".to_owned());
    }
    if !issues.is_empty() {
        return Err(validation_error(issues));
    }
    let (_, db) = require_admin_user(&state, &headers).await?;
    let user_id = body
        .get("userId")
        .and_then(Value::as_str)
        .unwrap_or_default();
    if user_row_by_id(db.pool(), user_id).await.is_none() {
        return Err(error(
            StatusCode::NOT_FOUND,
            "USER_NOT_FOUND",
            "User not found",
        ));
    }
    sqlx::query(r#"UPDATE "user" SET banned=FALSE,"banReason"=NULL,"banExpires"=NULL,"updatedAt"=now() WHERE id=$1"#)
        .bind(user_id)
        .execute(db.pool())
        .await
        .map_err(|err| {
            error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "USER_UPDATE_FAILED",
                &err.to_string(),
            )
        })?;
    let Some(row) = user_row_by_id(db.pool(), user_id).await else {
        return Err(error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "USER_UPDATE_FAILED",
            "User update failed",
        ));
    };
    Ok(Json(json!({"user":admin_user_json(&row)})))
}

async fn admin_list_user_sessions(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let (_, db) = require_admin_user(&state, &headers).await?;
    let Some(user_id) = body.get("userId").and_then(Value::as_str) else {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "USER_NOT_FOUND",
            "User not found",
        ));
    };
    let rows: Vec<(String,String,String,chrono::DateTime<Utc>,Option<String>,Option<String>,Option<String>,chrono::DateTime<Utc>,chrono::DateTime<Utc>)> = sqlx::query_as(
        r#"SELECT id,"userId",token,"expiresAt","ipAddress","userAgent","impersonatedBy","createdAt","updatedAt" FROM session WHERE "userId"=$1 ORDER BY "createdAt" DESC"#,
    ).bind(user_id).fetch_all(db.pool()).await
        .map_err(|err| error(StatusCode::INTERNAL_SERVER_ERROR, "SESSION_LIST_FAILED", &err.to_string()))?;
    let sessions: Vec<Value> = rows.into_iter().map(|row| json!({"id":row.0,"userId":row.1,"token":row.2,"expiresAt":js_date(row.3),"ipAddress":row.4,"userAgent":row.5,"impersonatedBy":row.6,"createdAt":js_date(row.7),"updatedAt":js_date(row.8)})).collect();
    Ok(Json(json!({"sessions":sessions})))
}

async fn admin_revoke_user_session(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let object = json_body_object(&body)?;
    let mut issues = Vec::new();
    required_string_field(object, "sessionToken", &mut issues);
    if !issues.is_empty() {
        return Err(validation_error(issues));
    }
    let (_, db) = require_admin_user(&state, &headers).await?;
    let Some(token) = body.get("sessionToken").and_then(Value::as_str) else {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "SESSION_NOT_FOUND",
            "Session not found",
        ));
    };
    delete_session_by_token(db.pool(), token)
        .await
        .map_err(|err| {
            error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "SESSION_DELETE_FAILED",
                &err.to_string(),
            )
        })?;
    Ok(Json(json!({"success":true})))
}

async fn admin_revoke_user_sessions(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let (_, db) = require_admin_user(&state, &headers).await?;
    let Some(user_id) = body.get("userId").and_then(Value::as_str) else {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "USER_NOT_FOUND",
            "User not found",
        ));
    };
    sqlx::query(r#"DELETE FROM session WHERE "userId"=$1"#)
        .bind(user_id)
        .execute(db.pool())
        .await
        .map_err(|err| {
            error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "SESSION_DELETE_FAILED",
                &err.to_string(),
            )
        })?;
    Ok(Json(json!({"success":true})))
}

async fn admin_remove_user(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let object = json_body_object(&body)?;
    let mut issues = Vec::new();
    optional_string(object, "banReason", &mut issues);
    if let Some(value) = object.get("banExpiresIn") {
        if !value.is_number() {
            issues.push(format!(
                "[body.banExpiresIn] Invalid input: expected number, received {}",
                zod_type(value)
            ));
        }
    }
    if !issues.is_empty() {
        return Err(validation_error(issues));
    }
    let (actor_id, db) = require_admin_user(&state, &headers).await?;
    let Some(user_id) = body.get("userId").and_then(Value::as_str) else {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "USER_NOT_FOUND",
            "User not found",
        ));
    };
    if user_id == actor_id {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "YOU_CANNOT_REMOVE_YOURSELF",
            "You cannot remove yourself",
        ));
    }
    if user_row_by_id(db.pool(), user_id).await.is_none() {
        return Err(error(
            StatusCode::NOT_FOUND,
            "USER_NOT_FOUND",
            "User not found",
        ));
    }
    sqlx::query(r#"DELETE FROM member WHERE "userId"=$1"#)
        .bind(user_id)
        .execute(db.pool())
        .await
        .ok();
    sqlx::query(r#"DELETE FROM invitation WHERE "inviterId"=$1"#)
        .bind(user_id)
        .execute(db.pool())
        .await
        .ok();
    sqlx::query(r#"DELETE FROM "user" WHERE id=$1"#)
        .bind(user_id)
        .execute(db.pool())
        .await
        .map_err(|err| {
            error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "USER_DELETE_FAILED",
                &err.to_string(),
            )
        })?;
    Ok(Json(json!({"success":true})))
}

fn encode_uri_component(value: &str) -> String {
    let mut out = String::new();
    for byte in value.bytes() {
        let ch = byte as char;
        if ch.is_ascii_alphanumeric()
            || matches!(ch, '-' | '_' | '.' | '!' | '~' | '*' | '\'' | '(' | ')')
        {
            out.push(ch);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

fn sanitize_error_html(input: &str) -> String {
    let input = input
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;");
    let mut out = String::new();
    let mut rest = input.as_str();
    while let Some(pos) = rest.find('&') {
        out.push_str(&rest[..pos]);
        let tail = &rest[pos..];
        let entity = tail[1..].find(';').map(|end| &tail[1..end + 1]);
        let valid = entity.is_some_and(|entity| {
            matches!(entity, "amp" | "lt" | "gt" | "quot" | "#39")
                || (entity.starts_with("#x")
                    && entity[2..].chars().all(|ch| ch.is_ascii_hexdigit()))
                || (entity.starts_with('#') && entity[1..].chars().all(|ch| ch.is_ascii_digit()))
        });
        if valid {
            out.push_str(&tail[..entity.map_or(1, |entity| entity.len() + 2)]);
            rest = &tail[entity.map_or(1, |entity| entity.len() + 2)..];
        } else {
            out.push_str("&amp;");
            rest = &tail[1..];
        }
    }
    out.push_str(rest);
    out
}

async fn better_auth_error_page(
    axum::extract::Query(query): axum::extract::Query<std::collections::HashMap<String, String>>,
) -> axum::response::Response {
    let raw_code = query.get("error").map(String::as_str).unwrap_or("UNKNOWN");
    let code = if !raw_code.is_empty()
        && raw_code
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '\'' | '_' | '-'))
    {
        raw_code
    } else {
        "UNKNOWN"
    };
    let mut redirect_query = format!("error={}", encode_uri_component(code));
    if let Some(description) = query.get("error_description") {
        redirect_query.push_str("&error_description=");
        redirect_query.push_str(&encode_uri_component(description));
    }
    if std::env::var("NODE_ENV").unwrap_or_else(|_| "production".to_owned()) == "production" {
        return (
            StatusCode::FOUND,
            [(header::LOCATION, format!("/?{redirect_query}"))],
        )
            .into_response();
    }
    let template = if query.contains_key("error_description") {
        include_str!("error_page_template.html")
    } else {
        include_str!("error_page_template_no_description.html")
    };
    let sanitized_code = sanitize_error_html(code);
    let encoded_code = encode_uri_component(code);
    let mut html = template.replacen("CODEPLACEHOLDER", &sanitized_code, 1);
    html = html.replace("CODEPLACEHOLDER", &encoded_code);
    if let Some(description) = query.get("error_description") {
        html = html.replace("DESCRIPTIONPLACEHOLDER", &sanitize_error_html(description));
    }
    axum::response::Html(html).into_response()
}

fn better_auth_base_url(headers: &HeaderMap) -> String {
    let host = headers
        .get(header::HOST)
        .and_then(|value| value.to_str().ok())
        .unwrap_or("localhost");
    let scheme = headers
        .get("x-forwarded-proto")
        .and_then(|value| value.to_str().ok())
        .unwrap_or("http");
    format!("{scheme}://{host}/api/ba")
}

fn oauth_form_encode(pairs: &[(&str, &str)]) -> String {
    let mut serializer = url::form_urlencoded::Serializer::new(String::new());
    for (key, value) in pairs {
        serializer.append_pair(key, value);
    }
    serializer.finish()
}

fn oauth_redirect(location: String, expire_state_cookie: Option<bool>) -> Response {
    let mut response = StatusCode::FOUND.into_response();
    if let Ok(value) = HeaderValue::from_str(&location) {
        response.headers_mut().insert(header::LOCATION, value);
    }
    if let Some(secure) = expire_state_cookie {
        let name = if secure {
            "__Secure-better-auth.state"
        } else {
            "better-auth.state"
        };
        let cookie = format!(
            "{name}=; Max-Age=0; Path=/; HttpOnly{}; SameSite=Lax",
            if secure { "; Secure" } else { "" }
        );
        if let Ok(value) = HeaderValue::from_str(&cookie) {
            response.headers_mut().append(header::SET_COOKIE, value);
        }
    }
    response
}

fn oauth_error_redirect(
    error_url: &str,
    code: &str,
    description: Option<&str>,
    expire_state_cookie: Option<bool>,
) -> Response {
    let mut pairs = vec![("error", code)];
    if let Some(description) = description {
        pairs.push(("error_description", description));
    }
    let separator = if error_url.contains('?') { "&" } else { "?" };
    oauth_redirect(
        format!("{error_url}{separator}{}", oauth_form_encode(&pairs)),
        expire_state_cookie,
    )
}

fn validate_oauth_callback_fields(
    values: &serde_json::Map<String, Value>,
    source: &str,
) -> Result<HashMap<String, String>, Response> {
    const FIELDS: [&str; 6] = [
        "code",
        "error",
        "device_id",
        "error_description",
        "state",
        "user",
    ];
    let mut issues = Vec::new();
    let mut parsed = HashMap::new();
    for key in FIELDS {
        match values.get(key) {
            None => {}
            Some(Value::String(value)) => {
                parsed.insert(key.to_owned(), value.clone());
            }
            Some(value) => issues.push(format!(
                "[{source}.{key}] Invalid input: expected string, received {}",
                zod_type(value)
            )),
        }
    }
    if issues.is_empty() {
        Ok(parsed)
    } else {
        Err(validation_error(issues).into_response())
    }
}

fn parse_oauth_callback_body(
    headers: &HeaderMap,
    body: &[u8],
) -> Result<Option<serde_json::Map<String, Value>>, Response> {
    const ALLOWED: &str = "application/x-www-form-urlencoded, application/json";
    let content_type = headers
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default();
    let normalized = content_type
        .split(';')
        .next()
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase();
    if body.is_empty() && normalized.is_empty() {
        return Ok(None);
    }
    let json_media = normalized == "application/json"
        || (normalized.starts_with("application/") && normalized.ends_with("+json"));
    let form_media = normalized == "application/x-www-form-urlencoded";
    if !json_media && !form_media {
        let message = if content_type.is_empty() {
            format!("Content-Type is required. Allowed types: {ALLOWED}")
        } else {
            format!("Content-Type \"{content_type}\" is not allowed. Allowed types: {ALLOWED}")
        };
        return Err(error(
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
            "UNSUPPORTED_MEDIA_TYPE",
            &message,
        )
        .into_response());
    }
    if json_media {
        if body.is_empty() {
            return Ok(None);
        }
        let value: Value = serde_json::from_slice(body).map_err(|_| {
            error(
                StatusCode::BAD_REQUEST,
                "BAD_REQUEST",
                "Invalid JSON in request body",
            )
            .into_response()
        })?;
        return match value {
            Value::Object(object) => Ok(Some(object)),
            Value::Null => Err(validation_error(vec![
                "[body] Invalid input: expected object, received null".to_owned(),
            ])
            .into_response()),
            other => Err(validation_error(vec![format!(
                "[body] Invalid input: expected object, received {}",
                zod_type(&other)
            )])
            .into_response()),
        };
    }
    let mut object = serde_json::Map::new();
    for (key, value) in url::form_urlencoded::parse(body) {
        object.insert(key.into_owned(), Value::String(value.into_owned()));
    }
    Ok(Some(object))
}

async fn oauth_callback(
    State(state): State<AppState>,
    axum::extract::Path(provider): axum::extract::Path<String>,
    method: axum::http::Method,
    headers: HeaderMap,
    axum::extract::RawQuery(raw_query): axum::extract::RawQuery,
    body: bytes::Bytes,
) -> Response {
    let base = better_auth_base_url(&headers);
    let default_error_url = format!("{base}/error");
    let query_object = raw_query_object(&raw_query);
    let query_values = match validate_oauth_callback_fields(&query_object, "query") {
        Ok(values) => values,
        Err(response) => return response,
    };
    if method == axum::http::Method::POST {
        let body_object = match parse_oauth_callback_body(&headers, &body) {
            Ok(value) => value.unwrap_or_default(),
            Err(response) => return response,
        };
        let body_values = match validate_oauth_callback_fields(&body_object, "body") {
            Ok(values) => values,
            Err(response) => return response,
        };
        let mut merged = body_values;
        for (key, value) in query_values {
            merged.insert(key, value);
        }
        let mut pairs = Vec::new();
        for key in [
            "code",
            "error",
            "device_id",
            "error_description",
            "state",
            "user",
        ] {
            if let Some(value) = merged.get(key) {
                pairs.push((key, value.as_str()));
            }
        }
        return oauth_redirect(
            format!("{base}/callback/{provider}?{}", oauth_form_encode(&pairs)),
            None,
        );
    }

    let Some(state_value) = query_values.get("state").filter(|value| !value.is_empty()) else {
        return oauth_error_redirect(&default_error_url, "state_not_found", None, None);
    };
    let db = match database(&state) {
        Ok(db) => db,
        Err(_) => {
            return oauth_error_redirect(&default_error_url, "internal_server_error", None, None)
        }
    };
    let verification: Result<Option<(String,)>, sqlx::Error> = sqlx::query_as(
        r#"SELECT value FROM verification WHERE identifier=$1 ORDER BY "createdAt" DESC LIMIT 1"#,
    )
    .bind(state_value)
    .fetch_optional(db.pool())
    .await;
    let state_json = match verification {
        Ok(Some((state_json,))) => state_json,
        Ok(None) => return oauth_error_redirect(&default_error_url, "state_mismatch", None, None),
        Err(_) => {
            return oauth_error_redirect(&default_error_url, "internal_server_error", None, None)
        }
    };
    let parsed: Result<Value, _> = serde_json::from_str(&state_json);
    let Ok(parsed) = parsed else {
        return oauth_error_redirect(&default_error_url, "internal_server_error", None, None);
    };
    let Some(parsed_object) = parsed.as_object() else {
        return oauth_error_redirect(&default_error_url, "internal_server_error", None, None);
    };
    let valid_shape = parsed_object
        .get("callbackURL")
        .is_some_and(Value::is_string)
        && parsed_object
            .get("codeVerifier")
            .is_some_and(Value::is_string)
        && parsed_object.get("expiresAt").is_some_and(Value::is_number);
    if !valid_shape {
        return oauth_error_redirect(&default_error_url, "internal_server_error", None, None);
    }
    let parsed_error_url = parsed_object
        .get("errorURL")
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .unwrap_or(&default_error_url)
        .to_owned();
    if parsed_object
        .get("oauthState")
        .and_then(Value::as_str)
        .is_some_and(|stored| stored != state_value)
    {
        return oauth_error_redirect(&parsed_error_url, "state_security_mismatch", None, None);
    }
    let state_cookie_name = if state.secure_cookies {
        "__Secure-better-auth.state"
    } else {
        "better-auth.state"
    };
    let signed_state = cookie_value_named(&headers, state_cookie_name)
        .and_then(|value| verify_cookie_value(&value));
    if signed_state.as_deref() != Some(state_value.as_str()) {
        return oauth_error_redirect(&parsed_error_url, "state_security_mismatch", None, None);
    }
    let _ = sqlx::query("DELETE FROM verification WHERE identifier=$1")
        .bind(state_value)
        .execute(db.pool())
        .await;
    let expire_cookie = Some(state.secure_cookies);
    let expires_at_ms = parsed_object
        .get("expiresAt")
        .and_then(Value::as_f64)
        .unwrap_or_default();
    if expires_at_ms < chrono::Utc::now().timestamp_millis() as f64 {
        return oauth_error_redirect(&parsed_error_url, "state_mismatch", None, expire_cookie);
    }
    if let Some(error_code) = query_values.get("error").filter(|value| !value.is_empty()) {
        return oauth_error_redirect(
            &parsed_error_url,
            error_code,
            query_values.get("error_description").map(String::as_str),
            expire_cookie,
        );
    }
    if query_values
        .get("code")
        .is_none_or(|value| value.is_empty())
    {
        return oauth_error_redirect(&parsed_error_url, "no_code", None, expire_cookie);
    }
    oauth_error_redirect(
        &parsed_error_url,
        "oauth_provider_not_found",
        None,
        expire_cookie,
    )
}

async fn social_provider_not_found(
    Json(body): Json<Value>,
) -> Result<(StatusCode, Json<Value>), (StatusCode, Json<Value>)> {
    let object = json_body_object(&body)?;
    let mut issues = Vec::new();
    for key in ["callbackURL", "newUserCallbackURL", "errorCallbackURL"] {
        optional_string(object, key, &mut issues);
    }
    match object.get("provider") {
        Some(Value::String(_)) => {}
        _ => issues.push("[body.provider] Invalid input".to_owned()),
    }
    optional_bool(object, "disableRedirect", &mut issues);
    optional_bool(object, "requestSignUp", &mut issues);
    if let Some(value) = object.get("scopes") {
        if !value.is_array() {
            issues.push(format!(
                "[body.scopes] Invalid input: expected array, received {}",
                zod_type(value)
            ));
        } else {
            for (index, item) in value.as_array().into_iter().flatten().enumerate() {
                if !item.is_string() {
                    issues.push(format!(
                        "[body.scopes.{index}] Invalid input: expected string, received {}",
                        zod_type(item)
                    ));
                }
            }
        }
    }
    if let Some(value) = object.get("idToken") {
        if !value.is_object() {
            issues.push(format!(
                "[body.idToken] Invalid input: expected object, received {}",
                zod_type(value)
            ));
        }
    }
    if !issues.is_empty() {
        return Err(validation_error(issues));
    }
    Ok(error(
        StatusCode::NOT_FOUND,
        "PROVIDER_NOT_FOUND",
        "Provider not found",
    ))
}

async fn link_social_provider_not_found(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    let object = match json_body_object(&body) {
        Ok(object) => object,
        Err(err) => return err.into_response(),
    };
    let mut issues = Vec::new();
    for key in ["callbackURL", "errorCallbackURL"] {
        optional_string(object, key, &mut issues);
    }
    match object.get("provider") {
        Some(Value::String(_)) => {}
        _ => issues.push("[body.provider] Invalid input".to_owned()),
    }
    for key in ["requestSignUp", "disableRedirect"] {
        optional_bool(object, key, &mut issues);
    }
    if let Some(value) = object.get("scopes") {
        if !value.is_array() {
            issues.push(format!(
                "[body.scopes] Invalid input: expected array, received {}",
                zod_type(value)
            ));
        }
    }
    if let Some(value) = object.get("idToken") {
        if !value.is_object() {
            issues.push(format!(
                "[body.idToken] Invalid input: expected object, received {}",
                zod_type(value)
            ));
        }
    }
    if !issues.is_empty() {
        return validation_error(issues).into_response();
    }
    if authenticate_session(&state, &headers).await.is_none() {
        return error(StatusCode::UNAUTHORIZED, "UNAUTHORIZED", "Unauthorized").into_response();
    }
    error(
        StatusCode::NOT_FOUND,
        "PROVIDER_NOT_FOUND",
        "Provider not found",
    )
    .into_response()
}

async fn oauth_provider_not_supported(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    let object = match json_body_object(&body) {
        Ok(object) => object,
        Err(err) => return err.into_response(),
    };
    let mut issues = Vec::new();
    let provider_value = required_string_field(object, "providerId", &mut issues);
    optional_string(object, "accountId", &mut issues);
    optional_string(object, "userId", &mut issues);
    if !issues.is_empty() {
        return validation_error(issues).into_response();
    }
    if authenticate_session(&state, &headers).await.is_none() {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    let provider = provider_value.unwrap_or_default();
    error(
        StatusCode::BAD_REQUEST,
        "PROVIDER_NOT_SUPPORTED",
        &format!("Provider {provider} is not supported."),
    )
    .into_response()
}

async fn account_info(
    State(state): State<AppState>,
    headers: HeaderMap,
    axum::extract::RawQuery(raw_query): axum::extract::RawQuery,
) -> Response {
    let query = raw_query_object(&raw_query);
    for key in ["accountId", "providerId", "userId"] {
        if let Err(err) = validate_query_string_field(&query, key, false) {
            return err.into_response();
        }
    }
    let Some(user_id) = authenticate_session(&state, &headers).await else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    let db = match database(&state) {
        Ok(db) => db,
        Err(err) => return err.into_response(),
    };
    if let Some(Value::String(account_id)) = query.get("accountId") {
        let provider = query.get("providerId").and_then(Value::as_str);
        let result = if let Some(provider) = provider {
            sqlx::query_scalar::<_, String>(
                r#"SELECT "providerId" FROM account WHERE "userId"=$1 AND "accountId"=$2 AND "providerId"=$3"#,
            )
            .bind(&user_id)
            .bind(account_id)
            .bind(provider)
            .fetch_all(db.pool())
            .await
        } else {
            sqlx::query_scalar::<_, String>(
                r#"SELECT "providerId" FROM account WHERE "userId"=$1 AND "accountId"=$2"#,
            )
            .bind(&user_id)
            .bind(account_id)
            .fetch_all(db.pool())
            .await
        };
        let rows = match result {
            Ok(rows) => rows,
            Err(err) => {
                return error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "ACCOUNT_LOOKUP_FAILED",
                    &err.to_string(),
                )
                .into_response()
            }
        };
        if rows.len() > 1 {
            return error(
                StatusCode::BAD_REQUEST,
                "AMBIGUOUS_ACCOUNT",
                "Multiple accounts share this account ID. Pass a providerId to disambiguate.",
            )
            .into_response();
        }
        if rows.len() == 1 {
            return error(
                StatusCode::BAD_REQUEST,
                "PROVIDER_NOT_CONFIGURED",
                "Account is not associated with a configured social provider.",
            )
            .into_response();
        }
    }
    error(
        StatusCode::BAD_REQUEST,
        "ACCOUNT_NOT_FOUND",
        "Account not found",
    )
    .into_response()
}

async fn unlink_account(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let object = json_body_object(&body)?;
    let mut issues = Vec::new();
    let provider_value = required_string_field(object, "providerId", &mut issues);
    let account_id_value = optional_string(object, "accountId", &mut issues);
    if !issues.is_empty() {
        return Err(validation_error(issues));
    }
    let user_id = authenticate_fresh_session(&state, &headers).await?;
    let db = database(&state)?;
    let count: i64 = sqlx::query_scalar(r#"SELECT count(*) FROM account WHERE "userId"=$1"#)
        .bind(&user_id)
        .fetch_one(db.pool())
        .await
        .map_err(|err| {
            error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "ACCOUNT_LOOKUP_FAILED",
                &err.to_string(),
            )
        })?;
    if count == 1 {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "FAILED_TO_UNLINK_LAST_ACCOUNT",
            "You can't unlink your last account",
        ));
    }
    let provider = provider_value.as_deref().unwrap_or_default();
    let account_id = account_id_value.as_deref();
    let deleted = if let Some(account_id) = account_id {
        sqlx::query(
            r#"DELETE FROM account WHERE "userId"=$1 AND "providerId"=$2 AND "accountId"=$3"#,
        )
        .bind(&user_id)
        .bind(provider)
        .bind(account_id)
        .execute(db.pool())
        .await
    } else {
        sqlx::query(r#"DELETE FROM account WHERE "userId"=$1 AND "providerId"=$2"#)
            .bind(&user_id)
            .bind(provider)
            .execute(db.pool())
            .await
    }
    .map_err(|err| {
        error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ACCOUNT_DELETE_FAILED",
            &err.to_string(),
        )
    })?
    .rows_affected();
    if deleted == 0 {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "ACCOUNT_NOT_FOUND",
            "Account not found",
        ));
    }
    Ok(Json(json!({"status":true})))
}

async fn change_password(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Result<(HeaderMap, Json<Value>), (StatusCode, Json<Value>)> {
    let object = json_body_object(&body)?;
    let mut issues = Vec::new();
    let new_password_value = required_string_field(object, "newPassword", &mut issues);
    let current_password_value = required_string_field(object, "currentPassword", &mut issues);
    optional_bool(object, "revokeOtherSessions", &mut issues);
    if !issues.is_empty() {
        return Err(validation_error(issues));
    }
    let Some(user_id) = authenticate_session(&state, &headers).await else {
        return Err(error(
            StatusCode::UNAUTHORIZED,
            "UNAUTHORIZED",
            "Unauthorized",
        ));
    };
    let db = database(&state)?;
    let new_password = new_password_value.as_deref().unwrap_or_default();
    let current_password = current_password_value.as_deref().unwrap_or_default();
    if js_string_length(new_password) < 8 {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "PASSWORD_TOO_SHORT",
            "Password too short",
        ));
    }
    if js_string_length(new_password) > 128 {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "PASSWORD_TOO_LONG",
            "Password too long",
        ));
    }
    let existing: Option<String> = sqlx::query_scalar(
        r#"SELECT password FROM account WHERE "userId"=$1 AND "providerId"='credential'"#,
    )
    .bind(&user_id)
    .fetch_optional(db.pool())
    .await
    .map_err(|err| {
        error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ACCOUNT_LOOKUP_FAILED",
            &err.to_string(),
        )
    })?
    .flatten();
    let Some(existing) = existing else {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "CREDENTIAL_ACCOUNT_NOT_FOUND",
            "Credential account not found",
        ));
    };
    let hash = hash_password_unchecked(new_password).map_err(|err| {
        error(
            StatusCode::BAD_REQUEST,
            "INVALID_PASSWORD",
            &err.to_string(),
        )
    })?;
    if !verify_password(current_password, &existing).unwrap_or(false) {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "INVALID_PASSWORD",
            "Invalid password",
        ));
    }
    sqlx::query(r#"UPDATE account SET password=$1,"updatedAt"=now() WHERE "userId"=$2 AND "providerId"='credential'"#)
        .bind(hash).bind(&user_id).execute(db.pool()).await
        .map_err(|err| error(StatusCode::INTERNAL_SERVER_ERROR, "PASSWORD_UPDATE_FAILED", &err.to_string()))?;
    let current_token =
        session_token_from_headers(&headers, state.secure_cookies).unwrap_or_default();
    let user = get_session_user(db.pool(), &current_token)
        .await
        .ok()
        .flatten();
    let mut response_headers = HeaderMap::new();
    let mut token = Value::Null;
    if body
        .get("revokeOtherSessions")
        .and_then(Value::as_bool)
        .unwrap_or(false)
    {
        sqlx::query(r#"DELETE FROM session WHERE "userId"=$1"#)
            .bind(&user_id)
            .execute(db.pool())
            .await
            .ok();
        let new_token = random_session_token();
        let (ip_address, user_agent) = request_session_metadata(&headers);
        create_session_with_metadata(
            db.pool(),
            &user_id,
            &new_token,
            Utc::now() + Duration::days(7),
            ip_address.as_deref(),
            user_agent.as_deref(),
        )
        .await
        .map_err(|err| {
            error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "FAILED_TO_GET_SESSION",
                &err.to_string(),
            )
        })?;
        let dont_remember = has_dont_remember_cookie(&headers, state.secure_cookies);
        response_headers.append(
            header::SET_COOKIE,
            HeaderValue::from_str(&session_cookie_with_memory(
                &new_token,
                state.secure_cookies,
                !dont_remember,
            ))
            .map_err(|_| {
                error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "COOKIE_FAILED",
                    "Cookie failed",
                )
            })?,
        );
        if dont_remember {
            response_headers.append(
                header::SET_COOKIE,
                HeaderValue::from_str(&dont_remember_cookie(state.secure_cookies)).map_err(
                    |_| {
                        error(
                            StatusCode::INTERNAL_SERVER_ERROR,
                            "COOKIE_FAILED",
                            "Cookie failed",
                        )
                    },
                )?,
            );
        }
        token = Value::String(new_token);
    }
    Ok((response_headers, Json(json!({"token":token,"user":user}))))
}

async fn update_session(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    if !body.is_object() || body.is_array() {
        return Err(validation_error(vec![format!(
            "[body] Invalid input: expected record, received {}",
            zod_type(&body)
        )]));
    }
    let Some(_) = authenticate_session(&state, &headers).await else {
        return Err(error(
            StatusCode::UNAUTHORIZED,
            "UNAUTHORIZED",
            "Unauthorized",
        ));
    };
    Err((
        StatusCode::BAD_REQUEST,
        Json(json!({"message":"No fields to update"})),
    ))
}

async fn change_email(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let object = json_body_object(&body)?;
    let mut issues = Vec::new();
    let new_email = required_string_field(object, "newEmail", &mut issues);
    if let Some(new_email) = new_email.as_deref() {
        if !valid_email(new_email) {
            issues.push("[body.newEmail] Invalid email address".to_owned());
        }
    }
    optional_string(object, "callbackURL", &mut issues);
    if !issues.is_empty() {
        return Err(validation_error(issues));
    }
    if authenticate_session(&state, &headers).await.is_none() {
        return Err(error(
            StatusCode::UNAUTHORIZED,
            "UNAUTHORIZED",
            "Unauthorized",
        ));
    }
    Err(error(
        StatusCode::BAD_REQUEST,
        "CHANGE_EMAIL_DISABLED",
        "Change email is disabled",
    ))
}

async fn delete_user(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    let object = match json_body_object(&body) {
        Ok(object) => object,
        Err(err) => return err.into_response(),
    };
    let mut issues = Vec::new();
    optional_string(object, "callbackURL", &mut issues);
    optional_string(object, "password", &mut issues);
    optional_string(object, "token", &mut issues);
    if !issues.is_empty() {
        return validation_error(issues).into_response();
    }
    if authenticate_session(&state, &headers).await.is_none() {
        return error(StatusCode::UNAUTHORIZED, "UNAUTHORIZED", "Unauthorized").into_response();
    }
    StatusCode::NOT_FOUND.into_response()
}

async fn delete_user_callback(
    axum::extract::RawQuery(raw_query): axum::extract::RawQuery,
) -> Result<(StatusCode, Json<Value>), (StatusCode, Json<Value>)> {
    let query = raw_query_object(&raw_query);
    validate_query_string_field(&query, "token", true)?;
    validate_query_string_field(&query, "callbackURL", false)?;
    Err(error(StatusCode::NOT_FOUND, "NOT_FOUND", "Not found"))
}

fn verify_email_token(token: &str) -> Result<String, &'static str> {
    let mut parts = token.split('.');
    let (Some(header_part), Some(payload_part), Some(signature_part), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return Err("INVALID_TOKEN");
    };
    let header_json = URL_SAFE_NO_PAD
        .decode(header_part)
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok());
    if header_json
        .and_then(|value| value.get("alg").and_then(Value::as_str).map(str::to_owned))
        .as_deref()
        != Some("HS256")
    {
        return Err("INVALID_TOKEN");
    }
    type HmacSha256 = Hmac<Sha256>;
    let mut mac = <HmacSha256 as Mac>::new_from_slice(better_auth_secret().as_bytes())
        .map_err(|_| "INVALID_TOKEN")?;
    mac.update(format!("{header_part}.{payload_part}").as_bytes());
    let signature = URL_SAFE_NO_PAD
        .decode(signature_part)
        .map_err(|_| "INVALID_TOKEN")?;
    mac.verify_slice(&signature).map_err(|_| "INVALID_TOKEN")?;
    let payload_bytes = URL_SAFE_NO_PAD
        .decode(payload_part)
        .map_err(|_| "INVALID_TOKEN")?;
    let payload: Value = serde_json::from_slice(&payload_bytes).map_err(|_| "INVALID_TOKEN")?;
    if payload
        .get("exp")
        .and_then(Value::as_u64)
        .is_some_and(|exp| exp <= Utc::now().timestamp() as u64)
    {
        return Err("TOKEN_EXPIRED");
    }
    payload
        .get("email")
        .and_then(Value::as_str)
        .map(str::to_owned)
        .ok_or("INVALID_TOKEN")
}

async fn send_verification_email(
    Json(body): Json<Value>,
) -> Result<(StatusCode, Json<Value>), (StatusCode, Json<Value>)> {
    let object = json_body_object(&body)?;
    let mut issues = Vec::new();
    let email = required_string_field(object, "email", &mut issues);
    if let Some(email) = email.as_deref() {
        if !valid_email(email) {
            issues.push("[body.email] Invalid email address".to_owned());
        }
    }
    optional_string(object, "callbackURL", &mut issues);
    if !issues.is_empty() {
        return Err(validation_error(issues));
    }
    Err(error(
        StatusCode::BAD_REQUEST,
        "VERIFICATION_EMAIL_NOT_ENABLED",
        "Verification email isn't enabled",
    ))
}

async fn verify_email(
    State(state): State<AppState>,
    axum::extract::Query(query): axum::extract::Query<std::collections::HashMap<String, String>>,
    headers: HeaderMap,
) -> Result<Response, (StatusCode, Json<Value>)> {
    let Some(token) = query.get("token").cloned() else {
        return Err(validation_error(vec![
            "[query.token] Invalid input: expected string, received undefined".to_owned(),
        ]));
    };
    let callback_url = query.get("callbackURL").cloned();
    if let Some(url) = callback_url.as_deref().filter(|url| !url.is_empty()) {
        if !trusted_callback_url(&headers, url) {
            return Err(error(
                StatusCode::FORBIDDEN,
                "INVALID_CALLBACK_URL",
                "Invalid callbackURL",
            ));
        }
    }
    let verification_error = |code: &str, message: &str| {
        if let Some(url) = callback_url.clone().filter(|url| !url.is_empty()) {
            let sep = if url.contains('?') { '&' } else { '?' };
            let mut response = StatusCode::FOUND.into_response();
            if let Ok(value) = HeaderValue::from_str(&format!("{url}{sep}error={code}")) {
                response.headers_mut().insert(header::LOCATION, value);
            }
            return response;
        }
        return error(StatusCode::UNAUTHORIZED, code, message).into_response();
    };
    let email = match verify_email_token(&token) {
        Ok(email) => email,
        Err("TOKEN_EXPIRED") => return Ok(verification_error("TOKEN_EXPIRED", "Token expired")),
        Err(_) => return Ok(verification_error("INVALID_TOKEN", "Invalid token")),
    };
    let db = database(&state)?;
    let user_row: Option<(String, bool)> =
        sqlx::query_as(r#"SELECT id,"emailVerified" FROM "user" WHERE lower(email)=lower($1)"#)
            .bind(&email)
            .fetch_optional(db.pool())
            .await
            .map_err(|err| {
                error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "USER_LOOKUP_FAILED",
                    &err.to_string(),
                )
            })?;
    let Some((user_id, already_verified)) = user_row else {
        return Ok(verification_error("USER_NOT_FOUND", "User not found"));
    };
    if !already_verified {
        sqlx::query(r#"UPDATE "user" SET "emailVerified"=true,"updatedAt"=now() WHERE id=$1"#)
            .bind(&user_id)
            .execute(db.pool())
            .await
            .map_err(|err| {
                error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "USER_UPDATE_FAILED",
                    &err.to_string(),
                )
            })?;
    }
    if let Some(url) = callback_url.filter(|url| !url.is_empty()) {
        let mut response = StatusCode::FOUND.into_response();
        response.headers_mut().insert(
            header::LOCATION,
            HeaderValue::from_str(&url).map_err(|_| {
                error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "REDIRECT_FAILED",
                    "Redirect failed",
                )
            })?,
        );
        return Ok(response);
    }
    Ok(Json(json!({"status":true,"user":null})).into_response())
}

async fn request_password_reset(
    Json(body): Json<Value>,
) -> Result<(StatusCode, Json<Value>), (StatusCode, Json<Value>)> {
    let object = json_body_object(&body)?;
    let mut issues = Vec::new();
    let email = required_string_field(object, "email", &mut issues);
    if let Some(email) = email.as_deref() {
        if !valid_email(email) {
            issues.push("[body.email] Invalid email address".to_owned());
        }
    }
    optional_string(object, "redirectTo", &mut issues);
    if !issues.is_empty() {
        return Err(validation_error(issues));
    }
    Err(error(
        StatusCode::BAD_REQUEST,
        "RESET_PASSWORD_DISABLED",
        "Reset password isn't enabled",
    ))
}

async fn reset_password_callback(
    axum::extract::Path(token): axum::extract::Path<String>,
    axum::extract::Query(query): axum::extract::Query<std::collections::HashMap<String, String>>,
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Response, (StatusCode, Json<Value>)> {
    let Some(callback_url) = query.get("callbackURL") else {
        return Err(validation_error(vec![
            "[query.callbackURL] Invalid input: expected string, received undefined".to_owned(),
        ]));
    };
    if !callback_url.is_empty() && !trusted_callback_url(&headers, callback_url) {
        return Err(error(
            StatusCode::FORBIDDEN,
            "INVALID_CALLBACK_URL",
            "Invalid callbackURL",
        ));
    }
    let db = database(&state)?;
    let valid: bool = sqlx::query_scalar(
        r#"SELECT EXISTS(SELECT 1 FROM verification WHERE identifier=$1 AND "expiresAt">now())"#,
    )
    .bind(format!("reset-password:{token}"))
    .fetch_one(db.pool())
    .await
    .map_err(|err| {
        error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "VERIFICATION_LOOKUP_FAILED",
            &err.to_string(),
        )
    })?;
    let host = headers
        .get(header::HOST)
        .and_then(|value| value.to_str().ok())
        .unwrap_or("localhost");
    let scheme = headers
        .get("x-forwarded-proto")
        .and_then(|value| value.to_str().ok())
        .unwrap_or("http");
    let base = format!("{scheme}://{host}/api/ba");
    let redirect_target = if valid {
        callback_url.to_owned()
    } else if callback_url.is_empty() {
        format!("{base}/error")
    } else {
        callback_url.to_owned()
    };
    let mut redirect_url = url::Url::parse(&redirect_target)
        .or_else(|_| url::Url::parse(&base).and_then(|base| base.join(&redirect_target)))
        .map_err(|_| {
            error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "REDIRECT_FAILED",
                "Redirect failed",
            )
        })?;
    if valid {
        redirect_url.query_pairs_mut().append_pair("token", &token);
    } else {
        redirect_url
            .query_pairs_mut()
            .append_pair("error", "INVALID_TOKEN");
    }
    let location = redirect_url.to_string();
    let mut response = StatusCode::FOUND.into_response();
    response.headers_mut().insert(
        header::LOCATION,
        HeaderValue::from_str(&location).map_err(|_| {
            error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "REDIRECT_FAILED",
                "Redirect failed",
            )
        })?,
    );
    Ok(response)
}

async fn reset_password(
    State(state): State<AppState>,
    axum::extract::Query(query): axum::extract::Query<std::collections::HashMap<String, String>>,
    Json(body): Json<Value>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let object = json_body_object(&body)?;
    let mut issues = Vec::new();
    let new_password_value = required_string_field(object, "newPassword", &mut issues);
    let body_token = optional_string(object, "token", &mut issues);
    if !issues.is_empty() {
        return Err(validation_error(issues));
    }
    let token = body_token
        .as_deref()
        .or_else(|| query.get("token").map(String::as_str))
        .unwrap_or_default();
    if token.is_empty() {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "INVALID_TOKEN",
            "Invalid token",
        ));
    }
    let new_password = new_password_value.as_deref().unwrap_or_default();
    if js_string_length(new_password) < 8 {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "PASSWORD_TOO_SHORT",
            "Password too short",
        ));
    }
    if js_string_length(new_password) > 128 {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "PASSWORD_TOO_LONG",
            "Password too long",
        ));
    }
    let db = database(&state)?;
    let identifier = format!("reset-password:{token}");
    let row: Option<(String, chrono::DateTime<Utc>)> = sqlx::query_as(
        r#"SELECT value,"expiresAt" FROM verification WHERE identifier=$1 ORDER BY "createdAt" DESC LIMIT 1"#,
    )
    .bind(&identifier).fetch_optional(db.pool()).await
    .map_err(|err| error(StatusCode::INTERNAL_SERVER_ERROR,"VERIFICATION_LOOKUP_FAILED",&err.to_string()))?;
    if row.is_some() {
        sqlx::query("DELETE FROM verification WHERE identifier=$1")
            .bind(&identifier)
            .execute(db.pool())
            .await
            .map_err(|err| {
                error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "VERIFICATION_DELETE_FAILED",
                    &err.to_string(),
                )
            })?;
    }
    let Some((user_id, expires_at)) = row else {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "INVALID_TOKEN",
            "Invalid token",
        ));
    };
    if expires_at <= Utc::now() {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "INVALID_TOKEN",
            "Invalid token",
        ));
    }
    let hash = hash_password_unchecked(new_password).map_err(|err| {
        error(
            StatusCode::BAD_REQUEST,
            "INVALID_PASSWORD",
            &err.to_string(),
        )
    })?;
    let updated = sqlx::query(r#"UPDATE account SET password=$1,"updatedAt"=now() WHERE "userId"=$2 AND "providerId"='credential'"#)
        .bind(&hash).bind(&user_id).execute(db.pool()).await
        .map_err(|err| error(StatusCode::INTERNAL_SERVER_ERROR,"PASSWORD_UPDATE_FAILED",&err.to_string()))?
        .rows_affected();
    if updated == 0 {
        sqlx::query(r#"INSERT INTO account (id,"userId","accountId","providerId",password) VALUES ($1,$2,$2,'credential',$3)"#)
            .bind(generate_better_auth_id()).bind(&user_id).bind(&hash).execute(db.pool()).await
            .map_err(|err| error(StatusCode::INTERNAL_SERVER_ERROR,"ACCOUNT_CREATE_FAILED",&err.to_string()))?;
    }
    Ok(Json(json!({"status":true})))
}

async fn authenticate_fresh_session(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<String, (StatusCode, Json<Value>)> {
    let Some(user_id) = authenticate_session(state, headers).await else {
        return Err(error(
            StatusCode::UNAUTHORIZED,
            "UNAUTHORIZED",
            "Unauthorized",
        ));
    };
    let db = database(state)?;
    let Some(token) = session_token_from_headers(headers, state.secure_cookies) else {
        return Err(error(
            StatusCode::UNAUTHORIZED,
            "UNAUTHORIZED",
            "Unauthorized",
        ));
    };
    let current_created: Option<chrono::DateTime<Utc>> =
        sqlx::query_scalar(r#"SELECT "createdAt" FROM session WHERE token=$1"#)
            .bind(&token)
            .fetch_optional(db.pool())
            .await
            .map_err(|err| {
                error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "SESSION_LOOKUP_FAILED",
                    &err.to_string(),
                )
            })?;
    if current_created.is_none_or(|created| Utc::now() - created >= Duration::days(1)) {
        return Err(error(
            StatusCode::FORBIDDEN,
            "SESSION_NOT_FRESH",
            "Session is not fresh",
        ));
    }
    Ok(user_id)
}

async fn list_sessions(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let user_id = authenticate_fresh_session(&state, &headers).await?;
    let db = database(&state)?;
    let rows: Vec<(String,String,String,chrono::DateTime<Utc>,Option<String>,Option<String>,Option<String>,chrono::DateTime<Utc>,chrono::DateTime<Utc>)> = sqlx::query_as(
        r#"SELECT id,"userId",token,"expiresAt","ipAddress","userAgent","activeOrganizationId","createdAt","updatedAt" FROM session WHERE "userId"=$1 AND "expiresAt">now() ORDER BY "createdAt" ASC"#,
    )
    .bind(&user_id)
    .fetch_all(db.pool())
    .await
    .map_err(|err| error(StatusCode::INTERNAL_SERVER_ERROR, "SESSION_LIST_FAILED", &err.to_string()))?;
    let sessions: Vec<Value> = rows
        .into_iter()
        .map(|row| {
            json!({"id":row.0,"userId":row.1,"token":row.2,"expiresAt":js_date(row.3),"ipAddress":row.4,"userAgent":row.5,"activeOrganizationId":row.6,"createdAt":js_date(row.7),"updatedAt":js_date(row.8)})
        })
        .collect();
    Ok(Json(Value::Array(sessions)))
}

async fn revoke_session(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let Some(object) = body.as_object() else {
        return Err(validation_error(vec![format!(
            "[body] Invalid input: expected object, received {}",
            zod_type(&body)
        )]));
    };
    let mut issues = Vec::new();
    let token = required_string_field(object, "token", &mut issues);
    if !issues.is_empty() {
        return Err(validation_error(issues));
    }
    let Some(user_id) = authenticate_session(&state, &headers).await else {
        return Err(error(
            StatusCode::UNAUTHORIZED,
            "UNAUTHORIZED",
            "Unauthorized",
        ));
    };
    let db = database(&state)?;
    let token = token.unwrap_or_default();
    sqlx::query(r#"DELETE FROM session WHERE token=$1 AND "userId"=$2"#)
        .bind(&token)
        .bind(&user_id)
        .execute(db.pool())
        .await
        .map_err(|err| {
            error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "SESSION_DELETE_FAILED",
                &err.to_string(),
            )
        })?;
    Ok(Json(json!({"status":true})))
}

async fn revoke_sessions(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let Some(user_id) = authenticate_session(&state, &headers).await else {
        return Err(error(
            StatusCode::UNAUTHORIZED,
            "UNAUTHORIZED",
            "Unauthorized",
        ));
    };
    let db = database(&state)?;
    sqlx::query(r#"DELETE FROM session WHERE "userId"=$1"#)
        .bind(&user_id)
        .execute(db.pool())
        .await
        .map_err(|err| {
            error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "SESSION_DELETE_FAILED",
                &err.to_string(),
            )
        })?;
    Ok(Json(json!({"status":true})))
}

async fn revoke_other_sessions(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let Some(user_id) = authenticate_session(&state, &headers).await else {
        return Err(error(
            StatusCode::UNAUTHORIZED,
            "UNAUTHORIZED",
            "Unauthorized",
        ));
    };
    let db = database(&state)?;
    let Some(current) = session_token_from_headers(&headers, state.secure_cookies) else {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "SESSION_NOT_FOUND",
            "Session not found",
        ));
    };
    sqlx::query(r#"DELETE FROM session WHERE "userId"=$1 AND token<>$2 AND "expiresAt">now()"#)
        .bind(&user_id)
        .bind(current)
        .execute(db.pool())
        .await
        .map_err(|err| {
            error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "SESSION_DELETE_FAILED",
                &err.to_string(),
            )
        })?;
    Ok(Json(json!({"status":true})))
}

fn auth_secret() -> String {
    std::env::var("BETTER_AUTH_SECRET").unwrap_or_else(|_| "dev-secret".to_owned())
}

fn signed_cookie_value(value: &str) -> String {
    use hmac::{Hmac, Mac};
    use sha2::Sha256;
    let mut mac = <Hmac<Sha256> as Mac>::new_from_slice(auth_secret().as_bytes()).expect("hmac");
    mac.update(value.as_bytes());
    format!("{}.{}", value, hex::encode(mac.finalize().into_bytes()))
}

fn verify_signed_cookie_value(value: &str) -> Option<String> {
    let (raw, _) = value.rsplit_once('.')?;
    if signed_cookie_value(raw) == value {
        Some(raw.to_owned())
    } else {
        None
    }
}

fn admin_cookie_name(secure: bool) -> &'static str {
    if secure {
        "__Secure-better-auth.admin_session"
    } else {
        "better-auth.admin_session"
    }
}

fn admin_session_cookie(value: &str, secure: bool) -> String {
    format!(
        "{}={}; Path=/; HttpOnly; SameSite=Lax{}",
        admin_cookie_name(secure),
        sign_cookie_value(value),
        if secure { "; Secure" } else { "" }
    )
}

fn expired_admin_session_cookie(secure: bool) -> String {
    format!(
        "{}=; Path=/; HttpOnly; SameSite=Lax; Max-Age=0{}",
        admin_cookie_name(secure),
        if secure { "; Secure" } else { "" }
    )
}

fn cookie_value_named(headers: &HeaderMap, name: &str) -> Option<String> {
    headers
        .get(header::COOKIE)?
        .to_str()
        .ok()?
        .split(';')
        .map(str::trim)
        .find_map(|part| {
            part.split_once('=')
                .filter(|(key, _)| *key == name)
                .map(|(_, value)| value.to_owned())
        })
}

async fn user_row_by_id(pool: &sqlx::PgPool, user_id: &str) -> Option<AdminUserRow> {
    sqlx::query_as(r#"SELECT id,name,email,"emailVerified",image,role,banned,"banReason","banExpires","createdAt","updatedAt" FROM "user" WHERE id=$1"#)
        .bind(user_id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}

async fn admin_get_user(
    State(state): State<AppState>,
    headers: HeaderMap,
    axum::extract::RawQuery(raw_query): axum::extract::RawQuery,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let query = raw_query_object(&raw_query);
    let Some(id) = validate_query_string_field(&query, "id", true)? else {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "USER_NOT_FOUND",
            "User not found",
        ));
    };
    let (_, db) = require_admin_user(&state, &headers).await?;
    let Some(row) = user_row_by_id(db.pool(), &id).await else {
        return Err(error(
            StatusCode::NOT_FOUND,
            "USER_NOT_FOUND",
            "User not found",
        ));
    };
    Ok(Json(admin_user_json(&row)))
}

async fn admin_set_user_password(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let (_, db) = require_admin_user(&state, &headers).await?;
    let user_id = body
        .get("userId")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let password = body
        .get("newPassword")
        .and_then(Value::as_str)
        .unwrap_or_default();
    if user_id.is_empty() || password.is_empty() {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "INVALID_INPUT",
            "userId and newPassword are required",
        ));
    }
    if js_string_length(password) < 8 {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "PASSWORD_TOO_SHORT",
            "Password too short",
        ));
    }
    if js_string_length(password) > 128 {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "PASSWORD_TOO_LONG",
            "Password too long",
        ));
    }
    if user_row_by_id(db.pool(), user_id).await.is_none() {
        return Err(error(
            StatusCode::NOT_FOUND,
            "USER_NOT_FOUND",
            "User not found",
        ));
    }
    let hash = hash_password_unchecked(password).map_err(|err| {
        error(
            StatusCode::BAD_REQUEST,
            "INVALID_PASSWORD",
            &err.to_string(),
        )
    })?;
    let updated = sqlx::query(r#"UPDATE account SET password=$1,"updatedAt"=now() WHERE "userId"=$2 AND "providerId"='credential'"#)
        .bind(&hash).bind(user_id).execute(db.pool()).await
        .map_err(|err| error(StatusCode::INTERNAL_SERVER_ERROR, "PASSWORD_UPDATE_FAILED", &err.to_string()))?
        .rows_affected();
    if updated == 0 {
        sqlx::query(r#"INSERT INTO account (id,"userId","accountId","providerId",password) VALUES ($1,$2,$3,'credential',$4)"#)
            .bind(generate_better_auth_id()).bind(user_id).bind(user_id).bind(&hash).execute(db.pool()).await
            .map_err(|err| error(StatusCode::INTERNAL_SERVER_ERROR, "ACCOUNT_CREATE_FAILED", &err.to_string()))?;
    }
    Ok(Json(json!({"status":true})))
}

async fn admin_update_user(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let object = json_body_object(&body)?;
    let mut issues = Vec::new();
    match object.get("data") {
        Some(Value::Object(_)) => {}
        Some(value) => issues.push(format!(
            "[body.data] Invalid input: expected record, received {}",
            zod_type(value)
        )),
        None => {
            issues.push("[body.data] Invalid input: expected record, received undefined".to_owned())
        }
    }
    if !issues.is_empty() {
        return Err(validation_error(issues));
    }
    let (actor_id, db) = require_admin_user(&state, &headers).await?;
    let user_id = body
        .get("userId")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let Some(data) = body.get("data").and_then(Value::as_object) else {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "NO_DATA_TO_UPDATE",
            "No data to update",
        ));
    };
    if user_id.is_empty() || data.is_empty() {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "NO_DATA_TO_UPDATE",
            "No data to update",
        ));
    }
    if data.contains_key("password") {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "PASSWORD_CANNOT_BE_UPDATED_VIA_UPDATE_USER",
            "Password cannot be updated through update-user. Use the set-user-password endpoint instead",
        ));
    }
    let mut role_value = None;
    if let Some(value) = data.get("role") {
        let roles = parse_invitation_roles(Some(value));
        if roles.is_empty() {
            return Err(error(
                StatusCode::BAD_REQUEST,
                "INVALID_ROLE_TYPE",
                "Invalid role type",
            ));
        }
        if roles
            .iter()
            .any(|role| !matches!(role.as_str(), "admin" | "user"))
        {
            return Err(error(
                StatusCode::BAD_REQUEST,
                "YOU_ARE_NOT_ALLOWED_TO_SET_NON_EXISTENT_VALUE",
                "You are not allowed to set a non-existent role value",
            ));
        }
        role_value = Some(roles.join(","));
    }
    let mut email_value = None;
    if let Some(value) = data.get("email") {
        let email = value.as_str().unwrap_or_default().trim().to_lowercase();
        if email.is_empty()
            || !email.contains('@')
            || email.starts_with('@')
            || email.ends_with('@')
        {
            return Err(error(
                StatusCode::BAD_REQUEST,
                "INVALID_EMAIL",
                "Invalid email",
            ));
        }
        let existing = sqlx::query_scalar::<_, String>(
            r#"SELECT id FROM "user" WHERE lower(email)=lower($1)"#,
        )
        .bind(&email)
        .fetch_optional(db.pool())
        .await
        .map_err(|err| {
            error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "USER_UPDATE_FAILED",
                &err.to_string(),
            )
        })?;
        if existing.as_deref().is_some_and(|id| id != user_id) {
            return Err(error(
                StatusCode::BAD_REQUEST,
                "USER_ALREADY_EXISTS_USE_ANOTHER_EMAIL",
                "User already exists. Use another email.",
            ));
        }
        email_value = Some(email);
    }
    if data.get("banned").and_then(Value::as_bool) == Some(true) && user_id == actor_id {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "YOU_CANNOT_BAN_YOURSELF",
            "You cannot ban yourself",
        ));
    }
    if user_row_by_id(db.pool(), user_id).await.is_none() {
        return Err(error(
            StatusCode::NOT_FOUND,
            "USER_NOT_FOUND",
            "User not found",
        ));
    }
    let mut tx = db.pool().begin().await.map_err(|err| {
        error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "USER_UPDATE_FAILED",
            &err.to_string(),
        )
    })?;
    let mut qb =
        sqlx::QueryBuilder::<sqlx::Postgres>::new(r#"UPDATE "user" SET "updatedAt"=now()"#);
    if let Some(value) = data.get("name").and_then(Value::as_str) {
        qb.push(",name=").push_bind(value.to_owned());
    }
    if let Some(email) = email_value {
        qb.push(",email=").push_bind(email);
    }
    if let Some(value) = data.get("emailVerified").and_then(Value::as_bool) {
        qb.push(r#","emailVerified"="#).push_bind(value);
    }
    if data.contains_key("image") {
        qb.push(",image=")
            .push_bind(data.get("image").and_then(Value::as_str).map(str::to_owned));
    }
    if let Some(role) = role_value {
        qb.push(",role=").push_bind(role);
    }
    if let Some(value) = data.get("banned").and_then(Value::as_bool) {
        qb.push(",banned=").push_bind(value);
    }
    if data.contains_key("banReason") {
        qb.push(r#","banReason"="#).push_bind(
            data.get("banReason")
                .and_then(Value::as_str)
                .map(str::to_owned),
        );
    }
    if data.contains_key("banExpires") {
        let expires = data
            .get("banExpires")
            .and_then(Value::as_str)
            .and_then(|value| chrono::DateTime::parse_from_rfc3339(value).ok())
            .map(|value| value.with_timezone(&Utc));
        qb.push(r#","banExpires"="#).push_bind(expires);
    }
    qb.push(" WHERE id=").push_bind(user_id.to_owned());
    qb.build().execute(&mut *tx).await.map_err(|err| {
        error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "USER_UPDATE_FAILED",
            &err.to_string(),
        )
    })?;
    if data.get("banned").and_then(Value::as_bool) == Some(true) {
        sqlx::query(r#"DELETE FROM session WHERE "userId"=$1"#)
            .bind(user_id)
            .execute(&mut *tx)
            .await
            .map_err(|err| {
                error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "USER_UPDATE_FAILED",
                    &err.to_string(),
                )
            })?;
    }
    tx.commit().await.map_err(|err| {
        error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "USER_UPDATE_FAILED",
            &err.to_string(),
        )
    })?;
    let Some(row) = user_row_by_id(db.pool(), user_id).await else {
        return Err(error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "USER_UPDATE_FAILED",
            "User update failed",
        ));
    };
    Ok(Json(admin_user_json(&row)))
}

async fn admin_has_permission(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let Some(permissions) = body.get("permissions").and_then(Value::as_object) else {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "INVALID_PERMISSION_CHECK",
            "invalid permission check. no permission(s) were passed.",
        ));
    };
    let Some(user_id) = authenticate_session(&state, &headers).await else {
        return Err(error(
            StatusCode::UNAUTHORIZED,
            "UNAUTHORIZED",
            "Unauthorized",
        ));
    };
    let db = database(&state)?;
    let Some(row) = user_row_by_id(db.pool(), &user_id).await else {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "USER_NOT_FOUND",
            "user not found",
        ));
    };
    let success = admin_permission_allowed(&row.5, permissions);
    Ok(Json(json!({"error":null,"success":success})))
}

async fn admin_impersonate_user(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Result<(HeaderMap, Json<Value>), (StatusCode, Json<Value>)> {
    let (actor_id, db) = require_admin_user(&state, &headers).await?;
    let target_id = body
        .get("userId")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let Some(target) = user_row_by_id(db.pool(), target_id).await else {
        return Err(error(
            StatusCode::NOT_FOUND,
            "USER_NOT_FOUND",
            "User not found",
        ));
    };
    if target.5.split(',').any(|part| part.trim() == "admin") {
        return Err(error(
            StatusCode::FORBIDDEN,
            "YOU_CANNOT_IMPERSONATE_ADMINS",
            "You cannot impersonate admins",
        ));
    }
    let Some(admin_token) = session_token_from_headers(&headers, state.secure_cookies) else {
        return Err(error(
            StatusCode::UNAUTHORIZED,
            "UNAUTHORIZED",
            "Unauthorized",
        ));
    };
    let token = random_session_token();
    let session_id = generate_better_auth_id();
    let expires = Utc::now() + Duration::hours(1);
    sqlx::query(r#"INSERT INTO session (id,"userId",token,"expiresAt","impersonatedBy") VALUES ($1,$2,$3,$4,$5)"#)
        .bind(&session_id).bind(target_id).bind(&token).bind(expires).bind(&actor_id).execute(db.pool()).await
        .map_err(|err| error(StatusCode::INTERNAL_SERVER_ERROR, "FAILED_TO_CREATE_USER", &err.to_string()))?;
    let original_dont_remember = has_dont_remember_cookie(&headers, state.secure_cookies);
    let admin_cookie_payload = if original_dont_remember {
        format!("{admin_token}:true")
    } else {
        format!("{admin_token}:")
    };
    let mut response_headers = HeaderMap::new();
    for value in [
        session_cookie_with_memory(&token, state.secure_cookies, false),
        dont_remember_cookie(state.secure_cookies),
        admin_session_cookie(&admin_cookie_payload, state.secure_cookies),
    ] {
        response_headers.append(
            header::SET_COOKIE,
            HeaderValue::from_str(&value).map_err(|_| {
                error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "COOKIE_FAILED",
                    "Cookie failed",
                )
            })?,
        );
    }
    let session = json!({"id":session_id,"userId":target_id,"token":token,"expiresAt":js_date(expires),"impersonatedBy":actor_id});
    Ok((
        response_headers,
        Json(json!({"session":session,"user":admin_user_json(&target)})),
    ))
}

async fn admin_stop_impersonating(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<(HeaderMap, Json<Value>), Response> {
    let Some(current_token) = session_token_from_headers(&headers, state.secure_cookies) else {
        return Err(StatusCode::UNAUTHORIZED.into_response());
    };
    let db = database(&state).map_err(|err| err.into_response())?;
    let row: Option<(String, Option<String>)> = sqlx::query_as(
        r#"SELECT "userId","impersonatedBy" FROM session WHERE token=$1 AND "expiresAt">now()"#,
    )
    .bind(&current_token)
    .fetch_optional(db.pool())
    .await
    .map_err(|err| {
        error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "SESSION_LOOKUP_FAILED",
            &err.to_string(),
        )
        .into_response()
    })?;
    let Some((_, Some(admin_id))) = row else {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({"message":"You are not impersonating anyone"})),
        )
            .into_response());
    };
    let signed = cookie_value_named(&headers, admin_cookie_name(state.secure_cookies))
        .and_then(|value| verify_cookie_value(&value));
    let Some(admin_payload) = signed else {
        return Err(error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "FAILED_TO_FIND_ADMIN_SESSION",
            "Failed to find admin session",
        )
        .into_response());
    };
    let (admin_token, original_dont_remember) = match admin_payload.split_once(':') {
        Some((token, marker)) => (token.to_owned(), !marker.is_empty()),
        None => (admin_payload, false),
    };
    let admin_user = get_session_user(db.pool(), &admin_token)
        .await
        .map_err(|err| {
            error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "SESSION_LOOKUP_FAILED",
                &err.to_string(),
            )
            .into_response()
        })?
        .filter(|user| user.id == admin_id);
    let Some(admin_user) = admin_user else {
        return Err(error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "FAILED_TO_FIND_ADMIN_SESSION",
            "Failed to find admin session",
        )
        .into_response());
    };
    delete_session_by_token(db.pool(), &current_token)
        .await
        .ok();
    let mut response_headers = HeaderMap::new();
    let mut cookies = vec![
        session_cookie_with_memory(&admin_token, state.secure_cookies, !original_dont_remember),
        expired_admin_session_cookie(state.secure_cookies),
    ];
    if original_dont_remember {
        cookies.push(dont_remember_cookie(state.secure_cookies));
    }
    for value in cookies {
        response_headers.append(
            header::SET_COOKIE,
            HeaderValue::from_str(&value).map_err(|_| {
                error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "COOKIE_FAILED",
                    "Cookie failed",
                )
                .into_response()
            })?,
        );
    }
    Ok((
        response_headers,
        Json(json!({"session":{"token":admin_token,"userId":admin_user.id},"user":admin_user})),
    ))
}

async fn update_user(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Result<Response, (StatusCode, Json<Value>)> {
    if body.is_array() {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "BODY_MUST_BE_AN_OBJECT",
            "Body must be an object",
        ));
    }
    if !body.is_object() {
        return Err(validation_error(vec![format!(
            "[body] Invalid input: expected record, received {}",
            zod_type(&body)
        )]));
    }
    let Some(user_id) = authenticate_session(&state, &headers).await else {
        return Err(error(
            StatusCode::UNAUTHORIZED,
            "UNAUTHORIZED",
            "Unauthorized",
        ));
    };
    if body.get("email").is_some_and(|value| {
        !value.is_null() && value != &json!(false) && value != &json!(0) && value != &json!("")
    }) {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "EMAIL_CAN_NOT_BE_UPDATED",
            "Email can not be updated",
        ));
    }
    if body.get("role").is_some_and(|value| {
        !value.is_null() && value != &json!(false) && value != &json!(0) && value != &json!("")
    }) {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "FIELD_NOT_ALLOWED",
            "role is not allowed to be set",
        ));
    }
    let has_name = body.get("name").is_some();
    let has_image = body.get("image").is_some();
    if !has_name && !has_image {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "NO_FIELDS_TO_UPDATE",
            "No fields to update",
        ));
    }
    let db = database(&state)?;
    let name = body.get("name");
    let image = body.get("image");
    if has_name && !name.is_some_and(Value::is_string) {
        return Ok(StatusCode::INTERNAL_SERVER_ERROR.into_response());
    }
    if has_image && !image.is_some_and(|value| value.is_string() || value.is_null()) {
        return Ok(StatusCode::INTERNAL_SERVER_ERROR.into_response());
    }
    let update_result = match (has_name, has_image) {
        (true, true) => {
            sqlx::query(r#"UPDATE "user" SET name=$1,image=$2,"updatedAt"=now() WHERE id=$3"#)
                .bind(name.and_then(Value::as_str))
                .bind(image.and_then(Value::as_str))
                .bind(&user_id)
                .execute(db.pool())
                .await
        }
        (true, false) => {
            sqlx::query(r#"UPDATE "user" SET name=$1,"updatedAt"=now() WHERE id=$2"#)
                .bind(name.and_then(Value::as_str))
                .bind(&user_id)
                .execute(db.pool())
                .await
        }
        (false, true) => {
            sqlx::query(r#"UPDATE "user" SET image=$1,"updatedAt"=now() WHERE id=$2"#)
                .bind(image.and_then(Value::as_str))
                .bind(&user_id)
                .execute(db.pool())
                .await
        }
        (false, false) => unreachable!(),
    };
    if update_result.is_err() {
        return Ok(StatusCode::INTERNAL_SERVER_ERROR.into_response());
    }
    let mut response = Json(json!({"status":true})).into_response();
    if let Some(token) = session_token_from_headers(&headers, state.secure_cookies) {
        let dont_remember = has_dont_remember_cookie(&headers, state.secure_cookies);
        if let Ok(value) = HeaderValue::from_str(&session_cookie_with_memory(
            &token,
            state.secure_cookies,
            !dont_remember,
        )) {
            response.headers_mut().append(header::SET_COOKIE, value);
        }
        if dont_remember {
            if let Ok(value) = HeaderValue::from_str(&dont_remember_cookie(state.secure_cookies)) {
                response.headers_mut().append(header::SET_COOKIE, value);
            }
        }
    }
    Ok(response)
}

async fn list_accounts(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let Some(user_id) = authenticate_session(&state, &headers).await else {
        return Err(error(
            StatusCode::UNAUTHORIZED,
            "UNAUTHORIZED",
            "Unauthorized",
        ));
    };
    let db = database(&state)?;
    let rows: Vec<(String,String,String,String,Option<String>,chrono::DateTime<Utc>,chrono::DateTime<Utc>)> = sqlx::query_as(
        r#"SELECT id,"userId","accountId","providerId",scope,"createdAt","updatedAt" FROM account WHERE "userId"=$1 ORDER BY "createdAt" ASC"#,
    ).bind(&user_id).fetch_all(db.pool()).await
        .map_err(|err| error(StatusCode::INTERNAL_SERVER_ERROR, "ACCOUNT_LIST_FAILED", &err.to_string()))?;
    let accounts: Vec<Value> = rows.into_iter().map(|row| {
        let scopes: Vec<&str> = row.4.as_deref().unwrap_or_default().split(',').filter(|part| !part.is_empty()).collect();
        json!({"id":row.0,"userId":row.1,"accountId":row.2,"providerId":row.3,"scopes":scopes,"createdAt":js_date(row.5),"updatedAt":js_date(row.6)})
    }).collect();
    Ok(Json(Value::Array(accounts)))
}

async fn verify_user_password(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let object = json_body_object(&body)?;
    let mut issues = Vec::new();
    let password_value = required_string_field(object, "password", &mut issues);
    if !issues.is_empty() {
        return Err(validation_error(issues));
    }
    let Some(user_id) = authenticate_session(&state, &headers).await else {
        return Err(error(
            StatusCode::UNAUTHORIZED,
            "UNAUTHORIZED",
            "Unauthorized",
        ));
    };
    let password = password_value.as_deref().unwrap_or_default();
    let db = database(&state)?;
    let existing: Option<String> = sqlx::query_scalar(
        r#"SELECT password FROM account WHERE "userId"=$1 AND "providerId"='credential'"#,
    )
    .bind(&user_id)
    .fetch_optional(db.pool())
    .await
    .ok()
    .flatten()
    .flatten();
    if !existing
        .as_deref()
        .is_some_and(|hash| verify_password(password, hash).unwrap_or(false))
    {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "INVALID_PASSWORD",
            "Invalid password",
        ));
    }
    Ok(Json(json!({"status":true})))
}

async fn ba_ok() -> Json<Value> {
    Json(json!({"ok":true}))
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

async fn migrate_legacy_account(
    State(state): State<AppState>,
    Json(body): Json<Value>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let email = body.get("email").and_then(Value::as_str).unwrap_or("");
    let password = body.get("password").and_then(Value::as_str).unwrap_or("");
    if email.is_empty() || password.is_empty() {
        return Ok(Json(json!({"migrated":false})));
    }
    let migrated =
        wwv_persistence::migrate_legacy_user_if_needed(database(&state)?.pool(), email, password)
            .await
            .map_err(|_| {
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(json!({"error":"migration_failed"})),
                )
            })?;
    Ok(Json(json!({"migrated":migrated.is_some()})))
}

pub fn auth_router() -> Router<AppState> {
    Router::new()
        .route("/api/ba/sign-up/email", post(sign_up_email))
        .route("/api/ba/sign-in/email", post(sign_in_email))
        .route("/api/auth/migrate-legacy", post(migrate_legacy_account))
        .route(
            "/api/ba/get-session",
            get(get_session).post(post_get_session_without_defer),
        )
        .route("/api/ba/sign-out", post(sign_out))
        .route("/api/ba/change-password", post(change_password))
        .route("/api/ba/verify-password", post(verify_user_password))
        .route(
            "/api/ba/request-password-reset",
            post(request_password_reset),
        )
        .route(
            "/api/ba/send-verification-email",
            post(send_verification_email),
        )
        .route("/api/ba/verify-email", get(verify_email))
        .route(
            "/api/ba/reset-password/{token}",
            get(reset_password_callback),
        )
        .route("/api/ba/reset-password", post(reset_password))
        .route("/api/ba/list-sessions", get(list_sessions))
        .route("/api/ba/revoke-session", post(revoke_session))
        .route("/api/ba/revoke-sessions", post(revoke_sessions))
        .route("/api/ba/revoke-other-sessions", post(revoke_other_sessions))
        .route("/api/ba/update-user", post(update_user))
        .route("/api/ba/update-session", post(update_session))
        .route("/api/ba/change-email", post(change_email))
        .route("/api/ba/delete-user", post(delete_user))
        .route("/api/ba/delete-user/callback", get(delete_user_callback))
        .route("/api/ba/list-accounts", get(list_accounts))
        .route("/api/ba/ok", get(ba_ok))
        .route("/api/ba/session", get(get_session))
        .route("/api/ba/jwks", get(get_jwks))
        .route("/api/ba/token", get(get_auth_jwt))
        .route(
            "/api/ba/one-time-token/generate",
            get(generate_one_time_token),
        )
        .route("/api/ba/one-time-token/verify", post(verify_one_time_token))
        .route("/api/ba/organization/create", post(create_organization))
        .route(
            "/api/ba/organization/check-slug",
            post(check_organization_slug),
        )
        .route("/api/ba/organization/list", get(list_organizations))
        .route(
            "/api/ba/organization/set-active",
            post(set_active_organization),
        )
        .route(
            "/api/ba/organization/get-full-organization",
            get(get_full_organization),
        )
        .route(
            "/api/ba/organization/list-members",
            get(list_organization_members),
        )
        .route("/api/ba/organization/update", post(update_organization))
        .route("/api/ba/organization/delete", post(delete_organization))
        .route("/api/ba/organization/leave", post(leave_organization))
        .route("/api/ba/organization/invite-member", post(invite_member))
        .route("/api/ba/organization/get-invitation", get(get_invitation))
        .route(
            "/api/ba/organization/list-invitations",
            get(list_invitations),
        )
        .route(
            "/api/ba/organization/list-user-invitations",
            get(list_user_invitations),
        )
        .route(
            "/api/ba/organization/cancel-invitation",
            post(cancel_invitation),
        )
        .route(
            "/api/ba/organization/accept-invitation",
            post(accept_invitation),
        )
        .route(
            "/api/ba/organization/reject-invitation",
            post(reject_invitation),
        )
        .route(
            "/api/ba/organization/get-active-member",
            get(get_active_member),
        )
        .route(
            "/api/ba/organization/has-permission",
            post(organization_has_permission),
        )
        .route(
            "/api/ba/organization/get-active-member-role",
            get(get_active_member_role),
        )
        .route("/api/ba/organization/remove-member", post(remove_member))
        .route(
            "/api/ba/organization/update-member-role",
            post(update_member_role),
        )
        .route("/api/ba/error", get(better_auth_error_page))
        .route(
            "/api/ba/callback/{provider}",
            get(oauth_callback).post(oauth_callback),
        )
        .route("/api/ba/sign-in/social", post(social_provider_not_found))
        .route("/api/ba/link-social", post(link_social_provider_not_found))
        .route(
            "/api/ba/get-access-token",
            post(oauth_provider_not_supported),
        )
        .route("/api/ba/refresh-token", post(oauth_provider_not_supported))
        .route("/api/ba/account-info", get(account_info))
        .route("/api/ba/unlink-account", post(unlink_account))
        .route("/api/ba/admin/list-users", get(admin_list_users))
        .route("/api/ba/admin/set-role", post(admin_set_role))
        .route("/api/ba/admin/create-user", post(admin_create_user))
        .route("/api/ba/admin/ban-user", post(admin_ban_user))
        .route("/api/ba/admin/unban-user", post(admin_unban_user))
        .route(
            "/api/ba/admin/list-user-sessions",
            post(admin_list_user_sessions),
        )
        .route(
            "/api/ba/admin/revoke-user-session",
            post(admin_revoke_user_session),
        )
        .route(
            "/api/ba/admin/revoke-user-sessions",
            post(admin_revoke_user_sessions),
        )
        .route("/api/ba/admin/remove-user", post(admin_remove_user))
        .route("/api/ba/admin/get-user", get(admin_get_user))
        .route("/api/ba/admin/update-user", post(admin_update_user))
        .route(
            "/api/ba/admin/set-user-password",
            post(admin_set_user_password),
        )
        .route("/api/ba/admin/has-permission", post(admin_has_permission))
        .route(
            "/api/ba/admin/impersonate-user",
            post(admin_impersonate_user),
        )
        .route(
            "/api/ba/admin/stop-impersonating",
            post(admin_stop_impersonating),
        )
        .route("/api/ba/api-key/create", post(create_better_auth_api_key))
        .route("/api/ba/api-key/get", get(get_better_auth_api_key))
        .route("/api/ba/api-key/list", get(list_better_auth_api_keys))
        .route("/api/ba/api-key/update", post(update_better_auth_api_key))
        .route("/api/ba/api-key/delete", post(delete_better_auth_api_key))
        .route(
            "/api/auth/setup-status",
            get(setup_status)
                .options(|| async { StatusCode::NO_CONTENT })
                .route_layer(middleware::from_fn(marketplace_cors)),
        )
        .route("/api/auth/revoke", post(revoke_auth_sessions))
        .route(
            "/api/keys/verify",
            post(verify_key).route_layer(axum::middleware::from_fn_with_state(
                key_verify_limiter(),
                enforce_rate_limit,
            )),
        )
        .route("/api/auth/ticket", get(plugin_ticket))
        .layer(middleware::from_fn(better_auth_origin_guard))
}

#[cfg(test)]
mod tests {
    use super::{
        matches_origin_pattern, session_cookie, trusted_origin, verify_cookie_value, wildcard_match,
    };
    use axum::http::{header, HeaderMap, HeaderValue};
    use std::sync::Mutex;

    static ENV_LOCK: Mutex<()> = Mutex::new(());

    #[test]
    fn secure_session_cookie_uses_better_auth_prefix() {
        let cookie = session_cookie("token", true);
        let value = cookie
            .strip_prefix("__Secure-better-auth.session_token=")
            .and_then(|value| value.split(';').next())
            .expect("cookie value");
        assert!(value.starts_with("token."));
        assert_eq!(verify_cookie_value(value).as_deref(), Some("token"));
        assert!(cookie.contains("; Secure"));
    }

    #[test]
    fn insecure_session_cookie_uses_plain_prefix() {
        let cookie = session_cookie("token", false);
        let value = cookie
            .strip_prefix("better-auth.session_token=")
            .and_then(|value| value.split(';').next())
            .expect("cookie value");
        assert!(value.starts_with("token."));
        assert_eq!(verify_cookie_value(value).as_deref(), Some("token"));
        assert!(!cookie.contains("; Secure"));
    }

    #[test]
    fn wildcard_match_does_not_cross_path_separators() {
        assert!(wildcard_match(
            "https://*.example.com",
            "https://app.example.com"
        ));
        assert!(!wildcard_match(
            "https://*.example.com",
            "https://example.com"
        ));
        assert!(!wildcard_match("https://*", "https://evil/example"));
    }

    #[test]
    fn trusted_origin_patterns_match_upstream_scheme_rules() {
        assert!(matches_origin_pattern(
            "https://app.example.com/path",
            "https://*.example.com"
        ));
        assert!(!matches_origin_pattern(
            "https://app.example.com.evil/path",
            "https://*.example.com"
        ));
        assert!(matches_origin_pattern("custom://host/path", "custom://"));
        assert!(!matches_origin_pattern(
            "custom://host/path",
            "https://host"
        ));
    }

    #[test]
    fn trusted_origin_follows_edition_and_configured_origins() {
        let _lock = ENV_LOCK.lock().expect("env lock");
        let saved: Vec<(&'static str, Option<String>)> = [
            "WWV_EDITION",
            "NEXT_PUBLIC_WWV_EDITION",
            "BETTER_AUTH_TRUSTED_ORIGINS",
        ]
        .into_iter()
        .map(|key| (key, std::env::var(key).ok()))
        .collect();
        let restore = |saved: &[(&'static str, Option<String>)]| {
            for (key, value) in saved {
                match value {
                    Some(value) => std::env::set_var(key, value),
                    None => std::env::remove_var(key),
                }
            }
        };

        std::env::remove_var("NEXT_PUBLIC_WWV_EDITION");

        // Local edition trusts every origin (developer machines).
        std::env::set_var("WWV_EDITION", "local");
        let headers = HeaderMap::new();
        assert!(trusted_origin(&headers, "https://evil.example"));

        // Other editions only trust configured origins.
        std::env::set_var("WWV_EDITION", "cloud");
        std::env::set_var("BETTER_AUTH_TRUSTED_ORIGINS", "https://app.example.com");
        assert!(trusted_origin(&headers, "https://app.example.com"));
        assert!(!trusted_origin(&headers, "https://evil.example"));
        assert!(!trusted_origin(&headers, "https://app.example.com.evil"));

        // An origin matching the request Host header is trusted even when not
        // configured, so the server's own frontend can open WebSockets.
        let mut hosted = HeaderMap::new();
        hosted.insert(header::HOST, HeaderValue::from_static("wwv.example.com"));
        assert!(trusted_origin(&hosted, "https://wwv.example.com"));
        assert!(!trusted_origin(&hosted, "https://wwv.example.com:4443"));

        restore(&saved);
    }
}
