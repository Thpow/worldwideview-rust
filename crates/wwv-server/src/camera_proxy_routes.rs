use crate::auth_routes::authenticate_session;
use crate::rate_limit::{camera_proxy_limiter, enforce_rate_limit};
use crate::resolve_server_edition;
use crate::safe_fetch::{pinned_test_client, safe_bytes, safe_response};
use crate::state::AppState;
use axum::body::Body;
use axum::extract::{Query, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Json, Response};
use axum::routing::get;
use axum::Router;
use futures_util::StreamExt;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::net::IpAddr;
use std::time::{Duration, Instant};
use url::Url;

fn error(status: StatusCode, message: &str) -> (StatusCode, Json<Value>) {
    (status, Json(json!({"error":message})))
}

async fn require_user(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<(), (StatusCode, Json<Value>)> {
    if resolve_server_edition() == wwv_core::Edition::Demo {
        return Ok(());
    }
    authenticate_session(state, headers)
        .await
        .map(|_| ())
        .ok_or_else(|| error(StatusCode::UNAUTHORIZED, "Unauthorized"))
}

fn target_url(query: &HashMap<String, String>) -> Result<&str, (StatusCode, Json<Value>)> {
    query
        .get("url")
        .map(String::as_str)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| error(StatusCode::BAD_REQUEST, "Missing 'url' parameter"))
}

fn host_allowlisted(target: &str, allowed_domain: &str) -> bool {
    let with_scheme = if target.contains("://") {
        target.to_owned()
    } else {
        format!("https://{target}")
    };
    let Ok(url) = Url::parse(&with_scheme) else {
        return false;
    };
    if url.scheme() != "http" && url.scheme() != "https" {
        return false;
    }
    let hostname = url.host_str().unwrap_or_default().to_ascii_lowercase();
    hostname == allowed_domain || hostname.ends_with(&format!(".{allowed_domain}"))
}

fn find_camera_id(html: &str) -> Option<String> {
    let start = html.find("id:")? + 3;
    let rest = html[start..].trim_start();
    let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
    (!digits.is_empty()).then_some(digits)
}

fn find_m3u8_src(html: &str) -> Option<String> {
    let start = html.find("src:")? + 4;
    let rest = html[start..].trim_start();
    let rest = rest.strip_prefix('\'')?;
    let end = rest.find('\'')?;
    let value = &rest[..end];
    value.contains("m3u8").then(|| value.to_owned())
}

async fn camera_proxy(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    require_user(&state, &headers).await?;
    let target = target_url(&query)?;
    let (status, _content_type, body) = safe_bytes(
        target,
        Duration::from_secs(10),
        5 * 1024 * 1024,
        "WorldWideView/1.0",
        Some("application/json, text/plain, */*"),
    )
    .await
    .map_err(|message| {
        error(
            if message.contains("SSRF Error") {
                StatusCode::FORBIDDEN
            } else {
                StatusCode::INTERNAL_SERVER_ERROR
            },
            &message,
        )
    })?;
    if !status.is_success() {
        return Err(error(
            StatusCode::from_u16(status.as_u16()).unwrap_or(StatusCode::BAD_GATEWAY),
            &format!(
                "Failed to fetch from target URL (Status: {})",
                status.as_u16()
            ),
        ));
    }
    serde_json::from_slice::<Value>(&body)
        .map(Json)
        .map_err(|_| {
            error(
                StatusCode::BAD_GATEWAY,
                "Target URL did not return a valid JSON format.",
            )
        })
}

fn private_camera_test_url(target: &str) -> bool {
    let Ok(url) = Url::parse(target) else {
        return true;
    };
    if url.scheme() != "http" && url.scheme() != "https" {
        return true;
    }
    if std::env::var("WWV_PROXY_ALLOW_LOCAL").is_ok_and(|v| v == "true") {
        return false;
    }
    let host = url.host_str().unwrap_or_default();
    if ["localhost", "127.0.0.1", "::1", "metadata.google.internal"].contains(&host) {
        return true;
    }
    host.parse::<IpAddr>().is_ok_and(|ip| match ip {
        IpAddr::V4(ip) => {
            ip.is_private() || ip.is_loopback() || ip.is_link_local() || ip.is_unspecified()
        }
        IpAddr::V6(ip) => ip.is_loopback() || ip.is_unspecified(),
    })
}

async fn camera_test(
    Query(query): Query<HashMap<String, String>>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let target = target_url(&query)?;
    if private_camera_test_url(target) {
        return Err(error(StatusCode::FORBIDDEN, "Private URL not allowed"));
    }
    let start = Instant::now();
    let allow_local = std::env::var("WWV_PROXY_ALLOW_LOCAL").is_ok_and(|value| value == "true");
    let client = pinned_test_client(target, Duration::from_secs(30), allow_local)
        .await
        .map_err(|message| {
            error(
                if message.contains("SSRF Error") {
                    StatusCode::FORBIDDEN
                } else {
                    StatusCode::INTERNAL_SERVER_ERROR
                },
                &message,
            )
        })?;
    let head = client
        .head(target)
        .header("user-agent", "WorldWideView/1.0")
        .send()
        .await;
    let response = match head {
        Ok(response) if response.status().as_u16() != 405 && response.status().as_u16() != 403 => {
            response
        }
        _ => match client
            .get(target)
            .header("user-agent", "WorldWideView/1.0")
            .send()
            .await
        {
            Ok(response) => response,
            Err(err) => {
                let timeout = err.is_timeout();
                let message = if timeout {
                    "Connection timed out".to_owned()
                } else {
                    err.without_url().to_string()
                };
                return Ok(Json(json!({
                    "status":if timeout{"timeout"}else{"error"},
                    "error":message,
                    "latencyMs":start.elapsed().as_millis(),
                })));
            }
        },
    };
    Ok(Json(json!({
        "status":response.status().as_u16(),
        "contentType":response.headers().get(header::CONTENT_TYPE).and_then(|v|v.to_str().ok()),
        "latencyMs":start.elapsed().as_millis(),
    })))
}

async fn camera_extract(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    require_user(&state, &headers).await?;
    let target = target_url(&query)?;
    if !host_allowlisted(target, "balticlivecam.com") {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "Unsupported extractor platform",
        ));
    }
    let resolved = if target.contains("://") {
        target.to_owned()
    } else {
        format!("https://{target}")
    };
    let mut parsed =
        Url::parse(&resolved).map_err(|_| error(StatusCode::BAD_REQUEST, "Invalid URL"))?;
    let _ = parsed.set_username("");
    let _ = parsed.set_password(None);
    let extract_url = parsed.to_string();
    let ua = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36";
    let (_status, _content_type, html) = safe_bytes(
        &extract_url,
        Duration::from_secs(10),
        2 * 1024 * 1024,
        ua,
        None,
    )
    .await
    .map_err(|_| {
        error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Failed to extract stream",
        )
    })?;
    let html = String::from_utf8_lossy(&html);
    let Some(camera_id) = find_camera_id(&html) else {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "Could not find camera ID on balticlivecam",
        ));
    };
    let ajax = format!("https://balticlivecam.com/wp-admin/admin-ajax.php?action=auth_token&id={camera_id}&embed=1&main_referer=");
    let (_status, _content_type, ajax_html) =
        safe_bytes(&ajax, Duration::from_secs(10), 2 * 1024 * 1024, ua, None)
            .await
            .map_err(|_| {
                error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Failed to extract stream",
                )
            })?;
    let ajax_html = String::from_utf8_lossy(&ajax_html);
    let Some(stream_url) = find_m3u8_src(&ajax_html) else {
        return Err(error(
            StatusCode::NOT_FOUND,
            "Could not find m3u8 stream on balticlivecam backend",
        ));
    };
    if !host_allowlisted(&stream_url, "balticlivecam.com") {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "Extracted stream host is not allowlisted",
        ));
    }
    Ok(Json(json!({"streamUrl":stream_url})))
}

async fn camera_iframe_proxy(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> Result<Response, (StatusCode, Json<Value>)> {
    require_user(&state, &headers).await?;
    let target = target_url(&query)?;
    let (status, content_type, body) = safe_bytes(
        target,
        Duration::from_secs(10),
        5 * 1024 * 1024,
        "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36",
        Some("text/html,application/xhtml+xml,application/xml;q=0.9,image/avif,image/webp,*/*;q=0.8"),
    ).await.map_err(|_| error(StatusCode::BAD_GATEWAY,"Failed to proxy iframe"))?;
    if !status.is_success() {
        return Err(error(
            StatusCode::from_u16(status.as_u16()).unwrap_or(StatusCode::BAD_GATEWAY),
            &format!("Upstream returned {}", status.as_u16()),
        ));
    }
    let content_type = content_type.unwrap_or_else(|| "text/html".into());
    let escaped = target
        .replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('\'', "&#x27;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    let bytes = if content_type.contains("text/html") {
        let mut html = String::from_utf8_lossy(&body).to_string();
        let base = format!("<base href=\"{escaped}\">\n");
        if html.contains("<head>") {
            html = html.replacen("<head>", &format!("<head>\n{base}"), 1);
        } else if html.contains("<HEAD>") {
            html = html.replacen("<HEAD>", &format!("<HEAD>\n{base}"), 1);
        } else {
            html = base + &html;
        }
        html.into_bytes()
    } else {
        body.to_vec()
    };
    Ok((
        [
            (header::CONTENT_TYPE, content_type),
            (header::CACHE_CONTROL, "no-store".into()),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff".into()),
        ],
        bytes,
    )
        .into_response())
}

async fn camera_stream_proxy(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> Result<Response, (StatusCode, Json<Value>)> {
    require_user(&state, &headers).await?;
    let target = target_url(&query)?;
    let upstream = safe_response(target, Duration::from_secs(300), "WorldWideView/1.0", None)
        .await
        .map_err(|message| {
            error(
                if message.contains("SSRF Error") {
                    StatusCode::FORBIDDEN
                } else {
                    StatusCode::BAD_GATEWAY
                },
                &message,
            )
        })?;
    if !upstream.status().is_success() {
        return Err(error(
            StatusCode::from_u16(upstream.status().as_u16()).unwrap_or(StatusCode::BAD_GATEWAY),
            &format!("Upstream returned {}", upstream.status().as_u16()),
        ));
    }
    let content_type = upstream
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .unwrap_or("application/octet-stream")
        .to_owned();
    let stream = upstream
        .bytes_stream()
        .map(|chunk| chunk.map_err(std::io::Error::other));
    Ok((
        [
            (header::CONTENT_TYPE, content_type),
            (header::CACHE_CONTROL, "no-store".into()),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff".into()),
            (header::ACCESS_CONTROL_ALLOW_ORIGIN, "*".into()),
            (header::ACCESS_CONTROL_ALLOW_METHODS, "GET, OPTIONS".into()),
        ],
        Body::from_stream(stream),
    )
        .into_response())
}

async fn camera_stream_preflight() -> Response {
    (
        [
            (header::ACCESS_CONTROL_ALLOW_ORIGIN, "*"),
            (header::ACCESS_CONTROL_ALLOW_METHODS, "GET, OPTIONS"),
            (header::ACCESS_CONTROL_ALLOW_HEADERS, "Content-Type"),
            (header::ACCESS_CONTROL_MAX_AGE, "86400"),
        ],
        StatusCode::NO_CONTENT,
    )
        .into_response()
}

pub fn camera_proxy_router() -> Router<AppState> {
    Router::new()
        .route(
            "/api/camera/proxy",
            get(camera_proxy).route_layer(axum::middleware::from_fn_with_state(
                camera_proxy_limiter(),
                enforce_rate_limit,
            )),
        )
        .route("/api/camera/test", get(camera_test))
        .route("/api/camera/extract", get(camera_extract))
        .route(
            "/api/camera/proxy/iframe",
            get(camera_iframe_proxy).route_layer(axum::middleware::from_fn_with_state(
                camera_proxy_limiter(),
                enforce_rate_limit,
            )),
        )
        .route(
            "/api/camera/proxy/stream",
            get(camera_stream_proxy)
                .route_layer(axum::middleware::from_fn_with_state(
                    camera_proxy_limiter(),
                    enforce_rate_limit,
                ))
                .options(camera_stream_preflight),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    // Mirrors upstream src/lib/security/hostAllowlist.spec.ts assertions.
    #[test]
    fn host_allowlist_matches_exact_and_subdomains_only() {
        const ALLOWED: &str = "balticlivecam.com";
        assert!(host_allowlisted(
            "https://balticlivecam.com/camera/1",
            ALLOWED
        ));
        assert!(host_allowlisted(
            "https://camera.balticlivecam.com/live",
            ALLOWED
        ));
        assert!(!host_allowlisted(
            "https://evil.com/balticlivecam.com/cam",
            ALLOWED
        ));
        assert!(!host_allowlisted(
            "https://balticlivecam.com.evil.com/cam",
            ALLOWED
        ));
        assert!(!host_allowlisted(
            "https://notbalticlivecam.com/cam",
            ALLOWED
        ));
        assert!(host_allowlisted(
            "https://user:pass@balticlivecam.com/cam",
            ALLOWED
        ));
        assert!(!host_allowlisted(
            "https://user:pass@balticlivecam.com.evil.com/cam",
            ALLOWED
        ));
        assert!(!host_allowlisted("ftp://balticlivecam.com/cam", ALLOWED));
        assert!(!host_allowlisted("file:///etc/passwd", ALLOWED));
        assert!(!host_allowlisted("", ALLOWED));
        assert!(!host_allowlisted("not a url at all", ALLOWED));
        assert!(host_allowlisted("balticlivecam.com/live", ALLOWED));
    }
}
