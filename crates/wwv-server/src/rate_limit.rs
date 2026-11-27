use axum::extract::{Request, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Json, Response};
use serde_json::json;
use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone)]
struct RateLimitEntry {
    count: u32,
    reset_at_ms: u64,
}

#[derive(Debug, Clone)]
pub struct RateLimiter {
    window_ms: u64,
    max_requests: u32,
    store: Arc<Mutex<HashMap<String, RateLimitEntry>>>,
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

impl RateLimiter {
    pub fn new(window_ms: u64, max_requests: u32) -> Self {
        Self {
            window_ms,
            max_requests,
            store: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn check(&self, key: &str) -> Option<Response> {
        let now = now_ms();
        let mut store = self.store.lock().ok()?;
        store.retain(|_, entry| now <= entry.reset_at_ms);
        let entry = store.entry(key.to_owned()).or_insert(RateLimitEntry {
            count: 0,
            reset_at_ms: now + self.window_ms,
        });
        if now > entry.reset_at_ms {
            entry.count = 0;
            entry.reset_at_ms = now + self.window_ms;
        }
        entry.count += 1;
        if entry.count <= self.max_requests {
            return None;
        }
        let retry_after = entry.reset_at_ms.saturating_sub(now).div_ceil(1000);
        Some(
            (
                StatusCode::TOO_MANY_REQUESTS,
                [(header::RETRY_AFTER, retry_after.to_string())],
                Json(json!({"error":"Too many requests"})),
            )
                .into_response(),
        )
    }
}

pub fn client_ip(headers: &HeaderMap) -> String {
    if let Some(override_header) = std::env::var("WWV_TRUSTED_IP_HEADER")
        .ok()
        .map(|value| value.trim().to_ascii_lowercase())
        .filter(|value| !value.is_empty())
    {
        if let Some(value) = headers
            .get(&override_header)
            .and_then(|value| value.to_str().ok())
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            return value.to_owned();
        }
    }
    if let Some(value) = headers
        .get("x-forwarded-for")
        .and_then(|value| value.to_str().ok())
    {
        if let Some(rightmost) = value
            .split(',')
            .next_back()
            .map(str::trim)
            .filter(|ip| !ip.is_empty())
        {
            return rightmost.to_owned();
        }
    }
    headers
        .get("x-real-ip")
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("unknown")
        .to_owned()
}

pub async fn enforce_rate_limit(
    State(limiter): State<RateLimiter>,
    request: Request,
    next: Next,
) -> Response {
    if let Some(response) = limiter.check(&client_ip(request.headers())) {
        return response;
    }
    next.run(request).await
}

macro_rules! shared_limiter {
    ($name:ident, $limiter:ident, $window:expr, $max:expr) => {
        static $limiter: LazyLock<RateLimiter> = LazyLock::new(|| RateLimiter::new($window, $max));

        pub fn $name() -> RateLimiter {
            $limiter.clone()
        }
    };
}

shared_limiter!(key_verify_limiter, KEY_VERIFY_LIMITER, 60_000, 5);
shared_limiter!(camera_proxy_limiter, CAMERA_PROXY_LIMITER, 60_000, 30);
shared_limiter!(install_limiter, INSTALL_LIMITER, 60_000, 60);
shared_limiter!(grant_token_limiter, GRANT_TOKEN_LIMITER, 60_000, 5);
shared_limiter!(marketplace_api_limiter, MARKETPLACE_API_LIMITER, 60_000, 60);
shared_limiter!(globe_commands_limiter, GLOBE_COMMANDS_LIMITER, 60_000, 120);
shared_limiter!(
    globe_commands_stream_limiter,
    GLOBE_COMMANDS_STREAM_LIMITER,
    60_000,
    10
);
shared_limiter!(osm_search_limiter, OSM_SEARCH_LIMITER, 60_000, 30);
shared_limiter!(mcp_limiter, MCP_LIMITER, 60_000, 60);
shared_limiter!(
    api_key_management_limiter,
    API_KEY_MANAGEMENT_LIMITER,
    60_000,
    10
);
shared_limiter!(
    mcp_invocations_limiter,
    MCP_INVOCATIONS_LIMITER,
    60_000,
    120
);
shared_limiter!(mcp_results_limiter, MCP_RESULTS_LIMITER, 60_000, 60);
shared_limiter!(feedback_limiter, FEEDBACK_LIMITER, 60_000, 5);
shared_limiter!(ai_refresh_limiter, AI_REFRESH_LIMITER, 60_000, 3);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rate_limiter_blocks_after_limit() {
        let limiter = RateLimiter::new(60_000, 3);
        assert!(limiter.check("ip-1").is_none());
        assert!(limiter.check("ip-1").is_none());
        assert!(limiter.check("ip-1").is_none());
        let blocked = limiter.check("ip-1").expect("fourth request blocked");
        assert_eq!(blocked.status(), StatusCode::TOO_MANY_REQUESTS);
        assert!(blocked.headers().get(header::RETRY_AFTER).is_some());
        assert!(limiter.check("ip-2").is_none());
    }

    #[test]
    fn client_ip_uses_rightmost_forwarded_ip() {
        let mut headers = HeaderMap::new();
        headers.insert(
            "x-forwarded-for",
            axum::http::HeaderValue::from_static("1.2.3.4, 5.6.7.8"),
        );
        assert_eq!(client_ip(&headers), "5.6.7.8");
    }
}
