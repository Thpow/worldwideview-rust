use crate::agent_routes::agent_router;
use crate::ai_routes::ai_router;
use crate::alert_routes::alert_router;
use crate::auth_routes::{auth_router, authenticate_request, validate_better_auth_origin};
use crate::camera_proxy_routes::camera_proxy_router;
use crate::camera_routes::camera_router;
use crate::dev_routes::dev_router;
use crate::execution_routes::execution_router;
use crate::feedback_routes::feedback_router;
use crate::ingest_slo::ingest_slo_snapshot;
use crate::instance_routes::instance_router;
use crate::marketplace_routes::marketplace_router;
use crate::mcp_routes::mcp_router;
use crate::proxy::{earthquake_feed, iss_position, iss_positions, iss_tle};
use crate::public_data_routes::public_data_router;
use crate::rate_limit::{
    enforce_rate_limit, globe_commands_limiter, globe_commands_stream_limiter,
    mcp_invocations_limiter, mcp_limiter, mcp_results_limiter,
};
use crate::service_routes::service_router;
use crate::setup_routes::setup_router;
use crate::state::AppState;
use crate::system_routes::system_router;
use crate::tier_routes::tier_router;
use crate::user_routes::user_router;
use crate::ws::stream_events;
use axum::extract::{Path, Query, Request, State};
use axum::http::{header, HeaderMap, HeaderValue, StatusCode};
use axum::middleware::Next;
use axum::response::sse::{Event, Sse};
use axum::response::{IntoResponse, Json, Redirect, Response};
use axum::routing::{any, get, post};
use axum::Router;
use chrono::{SecondsFormat, Utc};
use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::time::Duration;
use tower::Layer as _;
use tower_http::catch_panic::CatchPanicLayer;
use tower_http::services::{ServeDir, ServeFile};
use tower_http::set_header::SetResponseHeaderLayer;
use tower_http::trace::{MakeSpan, TraceLayer};
use wwv_core::globe_command::is_valid_globe_command;
use wwv_core::{BoundingBox, EntitySummary, GeoEntity, PluginManifest};
use wwv_ingest::{external_source_roots, spawn_source_polling, EntitySource};

const STATIC_ASSET_EXTENSIONS: &[&str] = &[
    "js",
    "mjs",
    "cjs",
    "css",
    "map",
    "json",
    "geojson",
    "txt",
    "xml",
    "webmanifest",
    "ico",
    "png",
    "jpg",
    "jpeg",
    "gif",
    "svg",
    "webp",
    "avif",
    "bmp",
    "woff",
    "woff2",
    "ttf",
    "otf",
    "eot",
    "wasm",
    "mp4",
    "webm",
    "glb",
    "gltf",
];

const PUBLIC_API_PREFIXES: &[&str] = &[
    "/api/auth",
    "/api/ba",
    "/api/billing/webhook",
    "/api/build",
    "/api/dev",
    "/api/glitchtip-tunnel",
    "/api/globe",
    "/api/health",
    "/api/instance",
    "/api/internal/workspace",
    "/api/marketplace",
    "/api/mcp",
    "/api/places",
    "/api/provision",
    "/api/public-config.js",
    "/api/service",
    "/api/setup",
    "/api/v1/entities",
];

fn is_static_asset_path(path: &str) -> bool {
    path.rsplit_once('.').is_some_and(|(_, extension)| {
        !extension.is_empty()
            && STATIC_ASSET_EXTENSIONS.contains(&extension.to_ascii_lowercase().as_str())
    })
}

fn is_public_api_path(path: &str) -> bool {
    PUBLIC_API_PREFIXES
        .iter()
        .any(|prefix| path == *prefix || path.starts_with(&format!("{prefix}/")))
}

fn has_better_auth_cookie(headers: &HeaderMap) -> bool {
    headers
        .get(header::COOKIE)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|cookies| {
            cookies.split(';').any(|cookie| {
                let cookie = cookie.trim_start();
                cookie.starts_with("better-auth.session_token=")
                    || cookie.starts_with("__Secure-better-auth.session_token=")
            })
        })
}

fn tenant_subdomain(headers: &HeaderMap) -> Option<String> {
    if resolve_server_edition() != wwv_core::Edition::Cloud {
        return None;
    }
    let host = headers
        .get(header::HOST)
        .and_then(|value| value.to_str().ok())?;
    let tenant_domain = std::env::var("NEXT_PUBLIC_WWV_TENANT_DOMAIN")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| ".app.worldwideview.dev".into());
    if !host.contains(&tenant_domain) && !host.contains(".localhost") {
        return None;
    }
    let subdomain = host
        .replacen(&tenant_domain, "", 1)
        .replace(".localhost", "")
        .split(':')
        .next()
        .unwrap_or_default()
        .to_owned();
    if subdomain.is_empty() || subdomain == "app" || subdomain == "localhost" {
        None
    } else {
        Some(subdomain)
    }
}

async fn resolve_workspace_gate(
    state: &AppState,
    subdomain: &str,
) -> Option<crate::state::WorkspaceGateInfo> {
    let now = Utc::now().timestamp_millis();
    if let Some(info) = state
        .workspace_gate_cache
        .read()
        .expect("workspace gate cache poisoned")
        .get(subdomain)
        .filter(|info| info.expires_at_ms > now)
        .cloned()
    {
        return Some(info);
    }
    let workspace =
        wwv_persistence::workspace_by_subdomain(state.database.as_ref()?.pool(), subdomain)
            .await
            .ok()??;
    let info = crate::state::WorkspaceGateInfo {
        status: workspace.status,
        locked: workspace.locked,
        locked_reason: workspace.locked_reason,
        expires_at_ms: now + 60_000,
    };
    state
        .workspace_gate_cache
        .write()
        .expect("workspace gate cache poisoned")
        .insert(subdomain.to_owned(), info.clone());
    Some(info)
}

// Cross-site request forgery guard for cookie-authenticated mutations.
// SameSite=Lax does not treat sibling subdomains as cross-site, so a page on
// one tenant subdomain can otherwise POST to another host under the same
// parent domain with the victim's session cookie attached. Bearer/API-key
// clients carry no session cookie and are unaffected; /api/ba/* keeps its
// stricter media-type-aware guard.
async fn session_csrf_guard(request: Request, next: Next) -> Response {
    let safe_method = matches!(
        request.method(),
        &axum::http::Method::GET | &axum::http::Method::HEAD | &axum::http::Method::OPTIONS
    );
    if safe_method
        || request.uri().path().starts_with("/api/ba/")
        || !has_better_auth_cookie(request.headers())
    {
        return next.run(request).await;
    }
    if let Err(err) = validate_better_auth_origin(request.headers()) {
        return err.into_response();
    }
    next.run(request).await
}

async fn auth_gate(State(state): State<AppState>, request: Request, next: Next) -> Response {
    let path = request.uri().path().to_owned();
    if resolve_server_edition() == wwv_core::Edition::Demo {
        return next.run(request).await;
    }
    if allow_unauthenticated_local() {
        let state_changing = !matches!(
            request.method(),
            &axum::http::Method::GET | &axum::http::Method::HEAD | &axum::http::Method::OPTIONS
        );
        if state_changing
            && path.starts_with("/api")
            && !same_origin_browser_request(request.headers())
        {
            return api_error(
                StatusCode::FORBIDDEN,
                "Same-origin browser request required",
            )
            .into_response();
        }
        return next.run(request).await;
    }
    if path.starts_with("/api") {
        if request.method() == axum::http::Method::OPTIONS
            || is_public_api_path(&path)
            || has_better_auth_cookie(request.headers())
        {
            return next.run(request).await;
        }
        return (
            StatusCode::UNAUTHORIZED,
            [(header::WWW_AUTHENTICATE, "Bearer")],
            Json(json!({"error":"Unauthorized"})),
        )
            .into_response();
    }
    if path.starts_with("/_next")
        || path.starts_with("/data")
        || path.starts_with("/cesium")
        || is_static_asset_path(&path)
    {
        return next.run(request).await;
    }
    if let Some(subdomain) = tenant_subdomain(request.headers()) {
        let Some(workspace) = resolve_workspace_gate(&state, &subdomain).await else {
            return (StatusCode::NOT_FOUND, "Workspace not found").into_response();
        };
        if workspace.status == "suspended" && !path.starts_with("/suspended") {
            return Redirect::temporary("/suspended").into_response();
        }
        if workspace.locked && !path.starts_with("/locked") {
            let reason = workspace
                .locked_reason
                .as_deref()
                .unwrap_or("This workspace is locked. Contact the workspace owner.");
            let target = format!("/locked?reason={}", urlencoding::encode(reason));
            return Redirect::temporary(&target).into_response();
        }
    }
    if path.starts_with("/setup") || path.starts_with("/login") || path.starts_with("/locked") {
        return next.run(request).await;
    }
    if resolve_server_edition() == wwv_core::Edition::Cloud
        && tenant_subdomain(request.headers()).is_none()
        && matches!(
            path.as_str(),
            "/" | "/register" | "/dashboard" | "/create-workspace"
        )
    {
        let hub_redirect = std::env::var("NEXT_PUBLIC_HUB_REDIRECT_URL")
            .ok()
            .unwrap_or_else(|| "https://worldwideview.dev/hub".into());
        if !hub_redirect.is_empty() {
            return Redirect::temporary(&hub_redirect).into_response();
        }
    }
    if has_better_auth_cookie(request.headers()) {
        return next.run(request).await;
    }
    if let Some(database) = state.database.as_ref() {
        if wwv_persistence::count_users(database.pool())
            .await
            .unwrap_or(1)
            == 0
        {
            return Redirect::temporary("/setup").into_response();
        }
    }
    Redirect::temporary("/login").into_response()
}

async fn unknown_better_auth_endpoint() -> StatusCode {
    StatusCode::NOT_FOUND
}

/// Request span that records the URI path only. Query strings carry secrets
/// on several routes (`?url=`, `?token=`, OAuth `?code=`/`?state=`), so the
/// tower-http default of logging the full URI would put them in logs
/// whenever a debug/trace filter is enabled.
#[derive(Clone)]
struct PathOnlyMakeSpan;

impl<B> MakeSpan<B> for PathOnlyMakeSpan {
    fn make_span(&mut self, request: &Request<B>) -> tracing::Span {
        tracing::debug_span!(
            "request",
            method = %request.method(),
            uri = %request.uri().path(),
            version = ?request.version(),
        )
    }
}

/// Maximum request body size for extractor-buffered bodies. Defaults to
/// axum's built-in 2 MiB limit so behavior is unchanged unless
/// `WWV_MAX_BODY_BYTES` is set. Shared with the Better-Auth origin guard
/// so its pre-buffering cannot exceed the extractor bound.
pub(crate) fn max_body_bytes() -> usize {
    std::env::var("WWV_MAX_BODY_BYTES")
        .ok()
        .and_then(|value| value.parse::<usize>().ok())
        .filter(|value| *value > 0)
        .unwrap_or(2 * 1024 * 1024)
}

/// API paths whose responses are long-lived streams or upgrades; they
/// are exempt from the request timeout since the handler future itself
/// resolves quickly but the connection is intentionally held open.
const STREAMING_API_PREFIXES: &[&str] = &[
    "/api/stream",
    "/api/globe/commands/stream",
    "/api/agent/stream",
    "/api/mcp",
    "/api/camera/proxy/stream",
];

/// Upper bound on handler execution time for non-streaming API routes.
/// Default 10 minutes comfortably exceeds the largest internal upstream
/// budget (the 300s camera stream proxy) while bounding runaway
/// handlers; override with `WWV_REQUEST_TIMEOUT_MS`.
fn request_timeout_budget() -> Duration {
    Duration::from_millis(
        std::env::var("WWV_REQUEST_TIMEOUT_MS")
            .ok()
            .and_then(|value| value.parse::<u64>().ok())
            .filter(|value| *value > 0)
            .unwrap_or(600_000),
    )
}

async fn request_timeout(request: Request, next: Next) -> Response {
    let path = request.uri().path();
    let exempt = !path.starts_with("/api")
        || STREAMING_API_PREFIXES
            .iter()
            .any(|prefix| path == *prefix || path.starts_with(&format!("{prefix}/")));
    if exempt {
        return next.run(request).await;
    }
    match tokio::time::timeout(request_timeout_budget(), next.run(request)).await {
        Ok(response) => response,
        Err(_) => (
            StatusCode::GATEWAY_TIMEOUT,
            Json(json!({"error":"Request timed out"})),
        )
            .into_response(),
    }
}

pub fn router(state: AppState) -> Router {
    let router = Router::new()
        .merge(auth_router())
        .merge(user_router())
        .merge(alert_router())
        .merge(agent_router())
        .merge(ai_router())
        .merge(marketplace_router())
        .merge(instance_router())
        .merge(public_data_router())
        .merge(camera_router())
        .merge(camera_proxy_router())
        .merge(dev_router())
        .merge(feedback_router())
        .merge(execution_router())
        .merge(mcp_router())
        .merge(system_router())
        .merge(tier_router())
        .merge(service_router())
        .merge(setup_router())
        .merge(
            Router::new()
                .route("/api/health", get(health))
                .route("/api/health/readiness", get(readiness))
                .route("/api/health/ingest-slo", get(ingest_slo))
                .route("/api/layers", get(layers))
                .route("/api/plugins/manifests", get(layers))
                .route("/api/data-sources/catalog", get(data_source_catalog))
                .route("/api/data-sources/search", get(search_data_sources))
                .route(
                    "/api/data-sources/{id}/activate",
                    post(activate_data_source),
                )
                .route("/api/entities/summary", get(entity_summary))
                .route("/api/v1/entities/search", get(search_entities))
                .route("/api/v1/entities/region", get(region_entities))
                .route("/api/earthquake", get(earthquake_feed))
                .route("/api/iss", get(iss_position))
                .route("/api/iss/positions", get(iss_positions))
                .route("/api/iss/tle", get(iss_tle))
                .route(
                    "/api/globe/state",
                    get(globe_state).post(write_globe_state).route_layer(
                        axum::middleware::from_fn_with_state(mcp_limiter(), enforce_rate_limit),
                    ),
                )
                .route(
                    "/api/globe/commands",
                    get(drain_commands).post(submit_command).route_layer(
                        axum::middleware::from_fn_with_state(
                            globe_commands_limiter(),
                            enforce_rate_limit,
                        ),
                    ),
                )
                .route(
                    "/api/mcp/catalog",
                    get(read_mcp_catalog).post(publish_mcp_catalog).route_layer(
                        axum::middleware::from_fn_with_state(
                            globe_commands_limiter(),
                            enforce_rate_limit,
                        ),
                    ),
                )
                .route(
                    "/api/mcp/invocations",
                    get(drain_mcp_invocations).route_layer(axum::middleware::from_fn_with_state(
                        mcp_invocations_limiter(),
                        enforce_rate_limit,
                    )),
                )
                .route(
                    "/api/mcp/results",
                    post(write_mcp_result).route_layer(axum::middleware::from_fn_with_state(
                        mcp_results_limiter(),
                        enforce_rate_limit,
                    )),
                )
                .route("/api/ba", any(unknown_better_auth_endpoint))
                .route("/api/ba/{*auth_path}", any(unknown_better_auth_endpoint))
                .route("/api/stream", get(stream_events))
                .route("/api/public-config.js", get(public_config_js))
                .route(
                    "/api/globe/commands/stream",
                    get(stream_globe_commands).route_layer(axum::middleware::from_fn_with_state(
                        globe_commands_stream_limiter(),
                        enforce_rate_limit,
                    )),
                )
                .fallback_service(
                    SetResponseHeaderLayer::overriding(
                        header::CACHE_CONTROL,
                        HeaderValue::from_static("no-cache"),
                    )
                    .layer(ServeDir::new("web").fallback(ServeFile::new("web/index.html"))),
                )
                .layer(TraceLayer::new_for_http().make_span_with(PathOnlyMakeSpan)),
        )
        .layer(axum::middleware::from_fn_with_state(
            state.clone(),
            auth_gate,
        ))
        .layer(axum::middleware::from_fn(session_csrf_guard))
        .layer(axum::extract::DefaultBodyLimit::max(max_body_bytes()))
        .layer(axum::middleware::from_fn(request_timeout))
        .layer(SetResponseHeaderLayer::overriding(
            header::X_CONTENT_TYPE_OPTIONS,
            HeaderValue::from_static("nosniff"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            header::X_FRAME_OPTIONS,
            HeaderValue::from_static("SAMEORIGIN"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            header::REFERRER_POLICY,
            HeaderValue::from_static("strict-origin-when-cross-origin"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            header::HeaderName::from_static("permissions-policy"),
            HeaderValue::from_static("camera=(), microphone=(), geolocation=()"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            header::STRICT_TRANSPORT_SECURITY,
            HeaderValue::from_static("max-age=31536000"),
        ));
    let router = match csp_header() {
        Some((name, value)) => router.layer(SetResponseHeaderLayer::overriding(name, value)),
        None => router,
    };
    router.layer(CatchPanicLayer::new()).with_state(state)
}

const DEFAULT_CSP: &str = "default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; worker-src 'self' blob:; img-src 'self' data: blob: https:; media-src 'self' blob: https:; connect-src 'self' ws: wss: https:; style-src 'self' 'unsafe-inline'; font-src 'self' data:; frame-src 'self' https:; frame-ancestors 'self'; object-src 'none'; base-uri 'self'";

fn csp_header() -> Option<(header::HeaderName, HeaderValue)> {
    let policy = std::env::var("WWV_CSP").unwrap_or_else(|_| DEFAULT_CSP.to_string());
    if policy.trim().is_empty() || policy.trim() == "off" {
        return None;
    }
    let name = if std::env::var("WWV_CSP_ENFORCE").is_ok_and(|v| v == "true") {
        header::CONTENT_SECURITY_POLICY
    } else {
        header::CONTENT_SECURITY_POLICY_REPORT_ONLY
    };
    HeaderValue::from_str(policy.trim())
        .ok()
        .map(|value| (name, value))
}

pub fn resolve_server_edition() -> wwv_core::Edition {
    for key in ["WWV_EDITION", "NEXT_PUBLIC_WWV_EDITION"] {
        let Ok(raw) = std::env::var(key) else {
            continue;
        };
        match raw.trim().to_ascii_lowercase().as_str() {
            "cloud" => return wwv_core::Edition::Cloud,
            "demo" => return wwv_core::Edition::Demo,
            "local" => return wwv_core::Edition::Local,
            _ => {}
        }
    }
    wwv_core::Edition::Local
}

pub(crate) fn allow_unauthenticated_local() -> bool {
    let bind = std::env::var("WWV_BIND").unwrap_or_else(|_| "127.0.0.1:8080".into());
    let loopback_bind = bind
        .parse::<std::net::SocketAddr>()
        .is_ok_and(|address| address.ip().is_loopback());
    let no_account_database = std::env::var("DATABASE_URL")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .is_none();
    resolve_server_edition() == wwv_core::Edition::Local
        && loopback_bind
        && no_account_database
        && std::env::var("WWV_ALLOW_UNAUTHENTICATED_LOCAL")
            .is_ok_and(|value| matches!(value.as_str(), "true" | "1" | "yes"))
}

pub(crate) fn same_origin_browser_request(headers: &HeaderMap) -> bool {
    let Some(origin) = headers
        .get(header::ORIGIN)
        .and_then(|value| value.to_str().ok())
    else {
        return false;
    };
    let Some(host) = headers
        .get(header::HOST)
        .and_then(|value| value.to_str().ok())
    else {
        return false;
    };
    let Ok(url) = url::Url::parse(origin) else {
        return false;
    };
    let forwarded_scheme = headers
        .get("x-forwarded-proto")
        .and_then(|value| value.to_str().ok())
        .unwrap_or("http");
    if url.scheme() != forwarded_scheme {
        return false;
    }
    let Ok(host_url) = url::Url::parse(&format!("{}://{host}", forwarded_scheme)) else {
        return false;
    };
    let normalize_host = |host: &str| {
        host.trim_start_matches('[')
            .trim_end_matches(']')
            .to_ascii_lowercase()
    };
    let host_name = normalize_host(host_url.host_str().unwrap_or_default());
    let loopback_host = host_name.eq_ignore_ascii_case("localhost")
        || host_name
            .parse::<std::net::IpAddr>()
            .is_ok_and(|address| address.is_loopback());
    if !loopback_host {
        return false;
    }
    let origin_host = normalize_host(url.host_str().unwrap_or_default());
    origin_host == host_name && url.port_or_known_default() == host_url.port_or_known_default()
}

async fn public_config_js(
    State(state): State<AppState>,
) -> ([(header::HeaderName, &'static str); 1], String) {
    let configured = std::env::var("WWV_TICKET_AUTH_PLUGINS").unwrap_or_default();
    let plugins = configured
        .split(',')
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .collect::<Vec<_>>();
    let plugin_env = std::env::vars()
        .filter_map(|(key, value)| {
            key.strip_prefix("NEXT_PUBLIC_WWV_PLUGIN_")
                .map(|stripped| (stripped.to_owned(), value))
        })
        .map(|(key, value)| (key, Value::String(value)))
        .collect::<serde_json::Map<String, Value>>();
    let configured_auto_enable = std::env::var("WWV_AUTO_ENABLE_ACTIVE_SOURCES")
        .ok()
        .and_then(|value| match value.as_str() {
            "true" | "1" | "yes" => Some(true),
            "false" | "0" | "no" => Some(false),
            _ => None,
        });
    let auto_enable_limit = std::env::var("WWV_AUTO_ENABLE_ACTIVE_SOURCE_LIMIT")
        .ok()
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or(200);
    let mut active_source_ids = catalog_ids(&state, "activeIds");
    active_source_ids.extend(
        state
            .activated_source_ids
            .read()
            .expect("activated sources poisoned")
            .iter()
            .cloned(),
    );
    let active_source_count = active_source_ids.len();
    let auto_enable_active_sources =
        configured_auto_enable.unwrap_or(active_source_count <= auto_enable_limit);
    let engine_config = json!({
        "localEnginePort": std::env::var("NEXT_PUBLIC_WWV_LOCAL_ENGINE_PORT").unwrap_or_else(|_| "5000".into()),
        "localEngineBlocklist": std::env::var("NEXT_PUBLIC_WWV_LOCAL_ENGINE_BLOCKLIST").unwrap_or_default(),
        "pluginDataEngineUrl": std::env::var("NEXT_PUBLIC_WWV_PLUGIN_DATA_ENGINE_URL").ok(),
        "discoveryTimeoutMs": std::env::var("WWV_ENGINE_DISCOVERY_TIMEOUT_MS").ok().and_then(|v| v.parse::<u32>().ok()).unwrap_or(2_000),
        "discoveryRetryMs": 30_000,
        "autoEnableActiveSources": auto_enable_active_sources,
        "defaultEntityBudget": std::env::var("WWV_DEFAULT_LAYER_ENTITY_BUDGET").ok().and_then(|v| v.parse::<u32>().ok()).unwrap_or(5_000),
        "streamInitialEntityCap": std::env::var("WWV_STREAM_INITIAL_ENTITY_CAP").ok().and_then(|v| v.parse::<u32>().ok()).unwrap_or(5_000),
        "compactManifestCatalog": std::env::var("WWV_COMPACT_MANIFEST_CATALOG")
            .is_ok_and(|value| matches!(value.as_str(), "true" | "1" | "yes")),
    });
    let bing_config = json!({
        "key": std::env::var("NEXT_PUBLIC_BING_MAPS_KEY").ok().filter(|value| !value.is_empty()),
        "culture": std::env::var("NEXT_PUBLIC_BING_MAPS_CULTURE").unwrap_or_else(|_| "en-US".into()),
    });
    let google_config = json!({
        "key": std::env::var("NEXT_PUBLIC_GOOGLE_MAPS_API_KEY").ok().filter(|value| !value.is_empty()),
    });
    let body = format!(
        "window.WWV_TICKET_AUTH_PLUGINS={};window.WWV_AGENT_BUS_ENABLED={};window.WWV_PLUGIN_ENV={};window.WWV_ENGINE_CONFIG={};window.WWV_BING_MAPS_CONFIG={};window.WWV_GOOGLE_MAPS_CONFIG={};window.WWV_EDITION={};",
        serde_json::to_string(&plugins).unwrap_or_else(|_| "[]".into()),
        std::env::var("NEXT_PUBLIC_WWV_AGENT_BUS_ENABLED").is_ok_and(|v| v == "true"),
        Value::Object(plugin_env),
        engine_config,
        bing_config,
        google_config,
        serde_json::to_string(resolve_server_edition().as_str()).unwrap_or_else(|_| "\"local\"".into())
    );
    (
        [(
            header::CONTENT_TYPE,
            "application/javascript; charset=utf-8",
        )],
        body,
    )
}

fn health_timestamp() -> String {
    Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true)
}

async fn probe_redis(state: &AppState) -> bool {
    let Some(redis) = state.redis.as_ref() else {
        return false;
    };
    let mut connection = redis.clone();
    tokio::time::timeout(Duration::from_secs(2), async move {
        redis::cmd("PING")
            .query_async::<String>(&mut connection)
            .await
            .is_ok_and(|response| response == "PONG")
    })
    .await
    .unwrap_or(false)
}

async fn probe_database(state: &AppState) -> bool {
    let Some(database) = state.database.as_ref() else {
        return false;
    };
    let pool = database.pool().clone();
    tokio::time::timeout(Duration::from_secs(2), async move {
        sqlx::query("SELECT 1").execute(&pool).await.is_ok()
    })
    .await
    .unwrap_or(false)
}

fn normalize_engine_base_url(raw: &str) -> String {
    let trimmed = raw.trim().trim_end_matches('/');
    let lower = trimmed.to_ascii_lowercase();
    let http = if lower.starts_with("wss://") {
        format!("https://{}", &trimmed[6..])
    } else if lower.starts_with("ws://") {
        format!("http://{}", &trimmed[5..])
    } else {
        trimmed.to_owned()
    };
    http.strip_suffix("/stream")
        .map(str::to_owned)
        .unwrap_or(http)
}

fn engine_url() -> String {
    if let Ok(raw) = std::env::var("WWV_DATA_ENGINE_URL") {
        if !raw.trim().is_empty() {
            return normalize_engine_base_url(&raw);
        }
    }
    if let Ok(raw) = std::env::var("NEXT_PUBLIC_WWV_PLUGIN_DATA_ENGINE_URL") {
        if !raw.trim().is_empty() {
            return normalize_engine_base_url(&raw);
        }
    }
    let port = std::env::var("NEXT_PUBLIC_WWV_LOCAL_ENGINE_PORT")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| "5000".into());
    format!("http://localhost:{port}")
}

async fn probe_engine(state: &AppState) -> bool {
    state
        .http_client
        .get(format!("{}/manifest", engine_url()))
        .timeout(Duration::from_secs(2))
        .send()
        .await
        .is_ok_and(|response| response.status().is_success())
}

fn probe_config() -> bool {
    if resolve_server_edition() == wwv_core::Edition::Local {
        return true;
    }
    let dedicated = std::env::var("API_KEY_HMAC_SECRET").ok();
    let fallback = std::env::var("BETTER_AUTH_SECRET").ok();
    dedicated.as_deref().is_some_and(|value| !value.is_empty()) && dedicated != fallback
}

fn demo_health_url() -> String {
    let bind = std::env::var("WWV_BIND").unwrap_or_else(|_| "127.0.0.1:8080".into());
    let port = bind
        .rsplit_once(':')
        .map(|(_, port)| port.to_owned())
        .unwrap_or_else(|| "8080".into());
    format!("http://127.0.0.1:{port}/api/health")
}

async fn probe_demo_auth(state: &AppState) -> bool {
    if resolve_server_edition() != wwv_core::Edition::Demo {
        return true;
    }
    let Some(secret) = crate::auth_routes::configured_admin_password() else {
        return false;
    };
    tokio::time::timeout(Duration::from_secs(2), async move {
        state
            .http_client
            .get(demo_health_url())
            .header("x-wwv-admin-secret", secret)
            .send()
            .await
            .is_ok_and(|response| response.status().is_success())
    })
    .await
    .unwrap_or(false)
}

async fn probe_default_plugins(state: &AppState) -> bool {
    let Some(database) = state.database.as_ref() else {
        return false;
    };
    let pool = database.pool().clone();
    tokio::time::timeout(Duration::from_secs(2), async move {
        let count = sqlx::query_scalar::<_, i64>("SELECT count(*) FROM installed_plugins")
            .fetch_one(&pool)
            .await
            .unwrap_or(0);
        if count == 0 {
            return false;
        }
        if resolve_server_edition() != wwv_core::Edition::Demo {
            return true;
        }
        let expected = std::env::var("NEXT_PUBLIC_DEMO_DEFAULT_PLUGINS")
            .unwrap_or_default()
            .split(',')
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned)
            .collect::<Vec<_>>();
        if expected.is_empty() {
            return true;
        }
        for plugin_id in expected {
            let installed = sqlx::query_scalar::<_, bool>(
                r#"SELECT EXISTS(SELECT 1 FROM installed_plugins WHERE "pluginId"=$1)"#,
            )
            .bind(plugin_id)
            .fetch_one(&pool)
            .await
            .unwrap_or(false);
            if !installed {
                return false;
            }
        }
        true
    })
    .await
    .unwrap_or(false)
}

fn health_status(db: bool, config: bool, degraded_checks: &[bool]) -> (&'static str, StatusCode) {
    if !db || !config {
        ("unhealthy", StatusCode::SERVICE_UNAVAILABLE)
    } else if degraded_checks.iter().any(|ok| !ok) {
        ("degraded", StatusCode::OK)
    } else {
        ("healthy", StatusCode::OK)
    }
}

async fn health(State(state): State<AppState>) -> (StatusCode, Json<Value>) {
    let (redis, db, engine) = tokio::join!(
        probe_redis(&state),
        probe_database(&state),
        probe_engine(&state)
    );
    let config = probe_config();
    let (status, http_status) = health_status(db, config, &[redis, engine]);
    let edition = resolve_server_edition().as_str();
    (
        http_status,
        Json(json!({
            "status": status,
            "checks": {
                "redis": redis,
                "db": db,
                "engine": engine,
                "config": config,
            },
            "edition": edition,
            "timestamp": health_timestamp(),
            "version": env!("CARGO_PKG_VERSION"),
            "seederHealth": state.seeder_health_snapshot(),
        })),
    )
}

fn ingest_slo_excluded_ids(state: &AppState) -> std::collections::BTreeSet<String> {
    let activated = state
        .activated_source_ids
        .read()
        .expect("activated sources poisoned")
        .clone();
    catalog_ids(state, "inactiveIds")
        .into_iter()
        .chain(catalog_ids(state, "disabledIds"))
        .filter(|id| !activated.contains(id))
        .collect()
}

async fn ingest_slo(State(state): State<AppState>) -> Json<Value> {
    let excluded = ingest_slo_excluded_ids(&state);
    Json(ingest_slo_snapshot(
        &state.manifests,
        &state.seeder_health_snapshot(),
        &excluded,
        Utc::now().timestamp_millis(),
    ))
}

async fn readiness(State(state): State<AppState>) -> (StatusCode, Json<Value>) {
    let (redis, db, engine, demo_auth, default_plugins) = tokio::join!(
        probe_redis(&state),
        probe_database(&state),
        probe_engine(&state),
        probe_demo_auth(&state),
        probe_default_plugins(&state)
    );
    let config = probe_config();
    let (status, http_status) =
        health_status(db, config, &[redis, engine, demo_auth, default_plugins]);
    let edition = resolve_server_edition().as_str();
    (
        http_status,
        Json(json!({
            "status": status,
            "checks": {
                "redis": redis,
                "db": db,
                "engine": engine,
                "config": config,
                "demoAuth": demo_auth,
                "defaultPlugins": default_plugins,
            },
            "edition": edition,
            "timestamp": health_timestamp(),
            "uptimeSeconds": state.started_at.elapsed().as_secs(),
            "entities": state.store.summary(),
        })),
    )
}

fn catalog_ids(state: &AppState, key: &str) -> std::collections::BTreeSet<String> {
    state
        .data_source_catalog
        .get(key)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|id| id.as_str().map(str::to_owned))
        .collect()
}

async fn layers(
    State(state): State<AppState>,
    Query(query): Query<std::collections::HashMap<String, String>>,
) -> Json<Vec<PluginManifest>> {
    let compact = query
        .get("compact")
        .is_some_and(|value| matches!(value.as_str(), "1" | "true" | "yes"));
    if !compact {
        return Json(state.manifests.as_ref().clone());
    }
    let mut active = catalog_ids(&state, "activeIds");
    active.extend(
        state
            .activated_source_ids
            .read()
            .expect("activated sources poisoned")
            .iter()
            .cloned(),
    );
    let rows = state
        .manifests
        .iter()
        .filter(|manifest| {
            active.contains(&manifest.id)
                || matches!(manifest.id.as_str(), "earthquakes" | "iss" | "borders")
        })
        .cloned()
        .collect();
    Json(rows)
}

#[derive(Debug, Deserialize)]
struct DataSourceSearchQuery {
    q: Option<String>,
    limit: Option<usize>,
    #[serde(rename = "includeActive")]
    include_active: Option<bool>,
}

async fn search_data_sources(
    State(state): State<AppState>,
    Query(query): Query<DataSourceSearchQuery>,
) -> Json<Value> {
    let needle = query.q.unwrap_or_default().trim().to_lowercase();
    let limit = query.limit.unwrap_or(200).clamp(1, 500);
    let include_active = query.include_active.unwrap_or(false);
    let active = catalog_ids(&state, "activeIds");
    let disabled = catalog_ids(&state, "disabledIds");
    let activated = state
        .activated_source_ids
        .read()
        .expect("activated sources poisoned")
        .clone();
    let mut scored = state
        .manifests
        .iter()
        .filter(|manifest| !matches!(manifest.id.as_str(), "earthquakes" | "iss" | "borders"))
        .filter(|manifest| !disabled.contains(&manifest.id))
        .filter(|manifest| {
            include_active || (!active.contains(&manifest.id) && !activated.contains(&manifest.id))
        })
        .filter_map(|manifest| {
            if needle.is_empty() {
                return Some((1_u32, manifest));
            }
            let id = manifest.id.to_lowercase();
            let name = manifest.name.to_lowercase();
            let description = manifest
                .description
                .as_deref()
                .unwrap_or_default()
                .to_lowercase();
            let category = manifest.category.as_str().to_lowercase();
            let score = if id == needle {
                100
            } else if id.starts_with(&needle) {
                80
            } else if name.starts_with(&needle) {
                60
            } else if name.contains(&needle) || id.contains(&needle) {
                40
            } else if description.contains(&needle) || category.contains(&needle) {
                20
            } else {
                0
            };
            (score > 0).then_some((score, manifest))
        })
        .collect::<Vec<_>>();
    scored.sort_by(|(left_score, left), (right_score, right)| {
        right_score
            .cmp(left_score)
            .then_with(|| left.name.cmp(&right.name))
            .then_with(|| left.id.cmp(&right.id))
    });
    let total = scored.len();
    let sources = scored
        .into_iter()
        .take(limit)
        .map(|(_, manifest)| serde_json::to_value(manifest).unwrap_or(Value::Null))
        .collect::<Vec<_>>();
    Json(
        json!({"sources":sources,"count":sources.len(),"totalMatched":total,"truncated":total>sources.len()}),
    )
}

async fn entity_summary(State(state): State<AppState>) -> Json<EntitySummary> {
    Json(state.store.summary())
}

async fn data_source_catalog(
    State(state): State<AppState>,
    Query(query): Query<std::collections::HashMap<String, String>>,
) -> Json<Value> {
    let compact = query
        .get("compact")
        .is_some_and(|value| matches!(value.as_str(), "1" | "true" | "yes"));
    let mut catalog = state.data_source_catalog.as_ref().clone();
    let activated: Vec<String> = state
        .activated_source_ids
        .read()
        .expect("activated sources poisoned")
        .iter()
        .cloned()
        .collect();
    if !activated.is_empty() {
        if let Some(active) = catalog.get_mut("activeIds").and_then(Value::as_array_mut) {
            for id in &activated {
                if !active.iter().any(|existing| existing.as_str() == Some(id)) {
                    active.push(json!(id));
                }
            }
        }
        if let Some(inactive) = catalog.get_mut("inactiveIds").and_then(Value::as_array_mut) {
            inactive.retain(|id| {
                id.as_str()
                    .is_none_or(|id| !activated.contains(&id.to_owned()))
            });
        }
        if let Some(object) = catalog.as_object_mut() {
            let active_count = object
                .get("activeIds")
                .and_then(Value::as_array)
                .map_or(0, Vec::len);
            let inactive_count = object
                .get("inactiveIds")
                .and_then(Value::as_array)
                .map_or(0, Vec::len);
            object.insert("activeCount".into(), json!(active_count));
            object.insert("inactiveCount".into(), json!(inactive_count));
        }
    }
    if compact {
        if let Some(object) = catalog.as_object_mut() {
            object.remove("inactiveIds");
            object.remove("disabledIds");
        }
    }
    Json(catalog)
}

async fn activate_data_source(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(source_id): Path<String>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    if allow_unauthenticated_local() {
        if !same_origin_browser_request(&headers) {
            return Err(api_error(
                StatusCode::FORBIDDEN,
                "Same-origin browser request required",
            ));
        }
    } else if authenticate_request(&state, &headers).await.is_none() {
        return Err(api_error(
            StatusCode::UNAUTHORIZED,
            "Authentication required",
        ));
    }
    if state
        .data_source_catalog
        .get("activeIds")
        .and_then(Value::as_array)
        .is_some_and(|ids| ids.iter().any(|id| id.as_str() == Some(&source_id)))
    {
        return Ok(Json(json!({"status":"active","pluginId":source_id})));
    }
    if state
        .data_source_catalog
        .get("disabledIds")
        .and_then(Value::as_array)
        .is_some_and(|ids| ids.iter().any(|id| id.as_str() == Some(&source_id)))
    {
        return Err(api_error(StatusCode::CONFLICT, "Data source is disabled"));
    }
    {
        let mut activated = state
            .activated_source_ids
            .write()
            .expect("activated sources poisoned");
        if !activated.insert(source_id.clone()) {
            return Ok(Json(json!({"status":"active","pluginId":source_id})));
        }
    }
    let Some(registration) = state.source_registrations.get(&source_id).cloned() else {
        state
            .activated_source_ids
            .write()
            .expect("activated sources poisoned")
            .remove(&source_id);
        return Err(api_error(StatusCode::NOT_FOUND, "Data source not found"));
    };
    spawn_source_polling(
        registration.with_enabled(true),
        state.store.clone(),
        state.bus.clone(),
    );
    Ok(Json(json!({"status":"activating","pluginId":source_id})))
}

#[derive(Debug, Serialize)]
struct EntitySearchResult {
    id: String,
    #[serde(rename = "pluginId")]
    plugin_id: String,
    name: String,
    latitude: f64,
    longitude: f64,
}

impl From<&GeoEntity> for EntitySearchResult {
    fn from(entity: &GeoEntity) -> Self {
        Self {
            id: entity.id.clone(),
            plugin_id: entity.plugin_id.clone(),
            name: entity.label.clone().unwrap_or_else(|| entity.id.clone()),
            latitude: entity.latitude,
            longitude: entity.longitude,
        }
    }
}

fn api_error(status: StatusCode, message: &str) -> (StatusCode, Json<Value>) {
    (status, Json(json!({ "error": message })))
}

fn parse_int_prefix(raw: &str) -> Option<i64> {
    let trimmed = raw.trim_start();
    let mut end = 0;
    for (index, c) in trimmed.char_indices() {
        let valid = c.is_ascii_digit() || (index == 0 && matches!(c, '-' | '+'));
        if !valid {
            break;
        }
        end = index + c.len_utf8();
    }
    let prefix = &trimmed[..end];
    if prefix.is_empty() || prefix == "-" || prefix == "+" {
        None
    } else {
        prefix.parse().ok()
    }
}

fn parse_float_prefix(raw: &str) -> Option<f64> {
    let trimmed = raw.trim_start();
    let mut result = None;
    for (index, _) in trimmed.char_indices().skip(1) {
        if let Ok(value) = trimmed[..index].parse::<f64>() {
            result = Some(value);
        }
    }
    if let Ok(value) = trimmed.parse::<f64>() {
        result = Some(value);
    }
    result.filter(|value| value.is_finite())
}

#[derive(Debug, Deserialize)]
struct SearchQuery {
    q: Option<String>,
    #[serde(rename = "pluginId")]
    plugin_id: Option<String>,
    limit: Option<String>,
}

async fn search_entities(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<SearchQuery>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    if state.demo_mode {
        return Err(api_error(StatusCode::FORBIDDEN, "Demo mode"));
    }
    if authenticate_request(&state, &headers).await.is_none() {
        return Err(api_error(StatusCode::UNAUTHORIZED, "Unauthorized"));
    }
    let Some(q) = query.q.filter(|q| !q.trim().is_empty()) else {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "Missing query parameter: q",
        ));
    };
    let parsed_limit = query
        .limit
        .as_deref()
        .and_then(parse_int_prefix)
        .unwrap_or(20);
    let limit = parsed_limit.clamp(1, 100) as usize;
    let plugin_id = query.plugin_id.as_deref();

    if let Some(plugin_id) = plugin_id {
        if !state.store.has_layer(plugin_id) {
            return Ok(Json(json!({
                "entities": [],
                "count": 0,
                "query": q,
                "pluginId": plugin_id,
                "emptyReason": "plugin_not_streaming",
            })));
        }
    }

    let matches = state
        .store
        .search(&q, plugin_id)
        .iter()
        .take(limit)
        .map(EntitySearchResult::from)
        .collect::<Vec<_>>();
    let mut response = json!({
        "entities": matches,
        "count": matches.len(),
        "query": q,
    });
    if let Some(plugin_id) = plugin_id {
        response["pluginId"] = json!(plugin_id);
    }
    if matches.is_empty() {
        let empty_reason = if state.store.summary().total_entities == 0 {
            "plugin_not_streaming"
        } else {
            "no_data_matches"
        };
        response["emptyReason"] = json!(empty_reason);
    }
    Ok(Json(response))
}

#[derive(Debug, Deserialize)]
struct RegionQuery {
    north: Option<String>,
    south: Option<String>,
    east: Option<String>,
    west: Option<String>,
    #[serde(rename = "pluginId")]
    plugin_id: Option<String>,
    limit: Option<String>,
}

async fn region_entities(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<RegionQuery>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    if state.demo_mode {
        return Err(api_error(StatusCode::FORBIDDEN, "Demo mode"));
    }
    if authenticate_request(&state, &headers).await.is_none() {
        return Err(api_error(StatusCode::UNAUTHORIZED, "Unauthorized"));
    }
    let values = [&query.north, &query.south, &query.east, &query.west]
        .into_iter()
        .map(|value| value.as_deref().and_then(parse_float_prefix))
        .collect::<Vec<_>>();
    let (Some(north), Some(south), Some(east), Some(west)) =
        (values[0], values[1], values[2], values[3])
    else {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "Missing or invalid bounding box parameters (north, south, east, west)",
        ));
    };
    if !(-90.0..=90.0).contains(&north) || !(-90.0..=90.0).contains(&south) {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "north and south must be within [-90, 90]",
        ));
    }
    if !(-180.0..=180.0).contains(&east) || !(-180.0..=180.0).contains(&west) {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "east and west must be within [-180, 180]",
        ));
    }

    let plugin_id = query.plugin_id.as_deref();
    if let Some(plugin_id) = plugin_id {
        if !state.store.has_layer(plugin_id) {
            return Ok(Json(json!({
                "entities": [],
                "count": 0,
                "bounds": {"north": north, "south": south, "east": east, "west": west},
                "emptyReason": "plugin_not_streaming",
            })));
        }
    }

    let parsed_limit = query
        .limit
        .as_deref()
        .and_then(parse_int_prefix)
        .unwrap_or(100);
    let limit = parsed_limit.clamp(1, 1000) as usize;
    let bbox = BoundingBox {
        min_latitude: south,
        min_longitude: west,
        max_latitude: north,
        max_longitude: east,
    };
    let all_matched = state
        .store
        .region(bbox, plugin_id)
        .iter()
        .map(EntitySearchResult::from)
        .collect::<Vec<_>>();
    let total_matched = all_matched.len();
    let truncated = total_matched > limit;
    let entities = all_matched.into_iter().take(limit).collect::<Vec<_>>();

    let mut response = json!({
        "entities": entities,
        "count": entities.len(),
        "bounds": {"north": north, "south": south, "east": east, "west": west},
    });
    if total_matched == 0 {
        let empty_reason = if state.store.summary().total_entities == 0 {
            "plugin_not_streaming"
        } else {
            "no_data_matches"
        };
        response["emptyReason"] = json!(empty_reason);
    }
    if truncated {
        response["totalMatched"] = json!(total_matched);
    }
    Ok(Json(response))
}

async fn globe_state(State(state): State<AppState>) -> Json<Value> {
    let command_count = state.commands.read().expect("command log poisoned").len();
    Json(json!({
        "uptimeSeconds": state.started_at.elapsed().as_secs(),
        "entities": state.store.summary(),
        "layers": state.manifests.iter().map(|manifest| json!({
            "id": manifest.id,
            "name": manifest.name,
            "version": manifest.version,
            "category": manifest.category,
            "trust": manifest.trust,
            "capabilities": manifest.capabilities,
        })).collect::<Vec<_>>(),
        "commandLogSize": command_count,
    }))
}

async fn write_globe_state(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> (StatusCode, Json<Value>) {
    if state.demo_mode {
        return (
            StatusCode::FORBIDDEN,
            Json(json!({"error":"Not available in demo edition"})),
        );
    }
    let Some((user_id, _key_id)) = authenticate_request(&state, &headers).await else {
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({"error":"Unauthorized"})),
        );
    };
    let Some(session_id) = body.get("sessionId").and_then(Value::as_str) else {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({"error":"sessionId is required"})),
        );
    };
    if session_id.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({"error":"sessionId is required"})),
        );
    }
    let Some(snapshot) = body.get("snapshot").filter(|value| value.is_object()) else {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({"error":"snapshot is required"})),
        );
    };
    state
        .write_globe_state(&user_id, session_id, snapshot.clone())
        .await;
    (StatusCode::OK, Json(json!({"ok":true})))
}

fn valid_session_id(value: &str) -> bool {
    value.len() == 36 && value.chars().all(|ch| ch.is_ascii_hexdigit() || ch == '-')
}

async fn drain_commands(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<std::collections::HashMap<String, String>>,
) -> (StatusCode, Json<Value>) {
    if state.demo_mode {
        return (StatusCode::FORBIDDEN, Json(json!({"error":"Demo mode"})));
    }
    let Some((user_id, _key_id)) = authenticate_request(&state, &headers).await else {
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({"error":"Unauthorized"})),
        );
    };
    let Some(session_id) = query.get("sessionId") else {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({"error":"invalid sessionId"})),
        );
    };
    if !valid_session_id(session_id) {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({"error":"invalid sessionId"})),
        );
    }
    let commands = state.drain_globe_commands(&user_id, session_id).await;
    (StatusCode::OK, Json(json!({"commands":commands})))
}

async fn stream_globe_commands(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<std::collections::HashMap<String, String>>,
) -> Result<
    Sse<impl futures_util::Stream<Item = Result<Event, std::convert::Infallible>>>,
    (StatusCode, Json<Value>),
> {
    if state.demo_mode {
        return Err((StatusCode::FORBIDDEN, Json(json!({"error":"Demo mode"}))));
    }
    let Some((user_id, _key_id)) = authenticate_request(&state, &headers).await else {
        return Err((
            StatusCode::UNAUTHORIZED,
            Json(json!({"error":"Unauthorized"})),
        ));
    };
    let Some(session_id) = query.get("sessionId").cloned() else {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({"error":"invalid sessionId"})),
        ));
    };
    if !valid_session_id(&session_id) {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({"error":"invalid sessionId"})),
        ));
    }
    let started = std::time::Instant::now();
    let events = futures_util::stream::unfold(
        (
            state,
            user_id,
            session_id,
            started,
            started,
            std::collections::VecDeque::new(),
        ),
        |(state, user_id, session_id, started, mut last_keepalive, mut pending)| async move {
            if started.elapsed() >= std::time::Duration::from_millis(16_000) {
                return None;
            }
            if pending.is_empty() {
                let commands = state.drain_globe_commands(&user_id, &session_id).await;
                for command in commands {
                    pending.push_back(
                        Event::default().data(json!({"commands":[command]}).to_string()),
                    );
                }
                if last_keepalive.elapsed() >= std::time::Duration::from_secs(15) {
                    last_keepalive = std::time::Instant::now();
                    pending.push_back(Event::default().comment("keepalive"));
                }
                tokio::time::sleep(std::time::Duration::from_millis(200)).await;
            }
            let event = pending.pop_front().map(Ok);
            Some((
                event,
                (state, user_id, session_id, started, last_keepalive, pending),
            ))
        },
    )
    .filter_map(|event| async move { event });
    Ok(Sse::new(events))
}

fn valid_globe_command(command: &Value) -> bool {
    is_valid_globe_command(command)
}
async fn submit_command(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(command): Json<Value>,
) -> (StatusCode, Json<Value>) {
    let Some((user_id, _key_id)) = authenticate_request(&state, &headers).await else {
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({"error": "Unauthorized"})),
        );
    };
    if !valid_globe_command(&command) {
        return (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(json!({"error": "invalid globe command"})),
        );
    }
    let Some(session_id) = state.resolve_active_session_id(&user_id).await else {
        return (
            StatusCode::CONFLICT,
            Json(json!({"error": "no active globe session to control"})),
        );
    };
    state
        .enqueue_globe_command(&user_id, &session_id, command)
        .await;
    (
        StatusCode::ACCEPTED,
        Json(json!({"status": "accepted", "sessionId": session_id})),
    )
}

fn catalog_tool_entry_valid(entry: &Value) -> bool {
    let Some(name) = entry.get("namespacedName").and_then(Value::as_str) else {
        return false;
    };
    if name.len() > 128
        || !name.split_once("__").is_some_and(|(plugin, tool)| {
            !plugin.is_empty()
                && !tool.is_empty()
                && plugin
                    .chars()
                    .all(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '-')
                && tool
                    .chars()
                    .all(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '-')
        })
    {
        return false;
    }
    entry.get("description").is_some_and(Value::is_string)
        && entry.get("inputSchema").is_some_and(Value::is_object)
}

fn catalog_body_error(body: &Value) -> Option<&'static str> {
    if !body.get("tools").is_some_and(Value::is_array) {
        return Some("body.tools must be an array");
    }
    if !body.get("capabilities").is_some_and(Value::is_array) {
        return Some("body.capabilities must be an array");
    }
    if !body
        .get("tools")
        .and_then(Value::as_array)
        .is_some_and(|tools| tools.iter().all(catalog_tool_entry_valid))
    {
        return Some("invalid tool entry");
    }
    if body
        .get("filterDefinitions")
        .is_some_and(|value| !value.is_object())
    {
        return Some("body.filterDefinitions must be an object");
    }
    None
}

#[cfg(test)]
fn catalog_body_valid(body: &Value) -> bool {
    body.get("tools").is_some_and(Value::is_array)
        && body
            .get("tools")
            .and_then(Value::as_array)
            .is_some_and(|tools| tools.iter().all(catalog_tool_entry_valid))
        && body.get("capabilities").is_some_and(Value::is_array)
        && body
            .get("filterDefinitions")
            .is_none_or(|value| value.is_object())
}

async fn publish_mcp_catalog(
    State(state): State<AppState>,
    headers: HeaderMap,
    body_bytes: axum::body::Bytes,
) -> (StatusCode, Json<Value>) {
    if state.demo_mode {
        return (
            StatusCode::FORBIDDEN,
            Json(json!({"error":"MCP catalog is not available in demo mode"})),
        );
    }
    let Some((user_id, _key_id)) = authenticate_request(&state, &headers).await else {
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({"error":"Unauthorized"})),
        );
    };
    if body_bytes.len() > 64 * 1024 {
        return (
            StatusCode::PAYLOAD_TOO_LARGE,
            Json(json!({"error":"Payload too large"})),
        );
    }
    let Ok(body) = serde_json::from_slice::<Value>(&body_bytes) else {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({"error":"Invalid JSON body"})),
        );
    };
    if !body.is_object() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({"error":"Body must be a JSON object"})),
        );
    }
    if let Some(error) = catalog_body_error(&body) {
        return (StatusCode::BAD_REQUEST, Json(json!({"error":error})));
    }
    let session_id = match body
        .get("sessionId")
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
    {
        Some(value) if valid_session_id(value) => value.to_owned(),
        Some(_) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({"error":"invalid sessionId"})),
            )
        }
        None => match state.resolve_active_session_id(&user_id).await {
            Some(value) => value,
            None => {
                return (
                    StatusCode::BAD_REQUEST,
                    Json(json!({"error":"No active session"})),
                )
            }
        },
    };
    let catalog = json!({
        "tools": body.get("tools").cloned().unwrap_or_else(|| json!([])),
        "capabilities": body.get("capabilities").cloned().unwrap_or_else(|| json!([])),
        "filterDefinitions": body.get("filterDefinitions").cloned().unwrap_or_else(|| json!({})),
    });
    state
        .publish_session_catalog(&user_id, &session_id, catalog)
        .await;
    (StatusCode::OK, Json(json!({"ok":true})))
}

async fn read_mcp_catalog(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<std::collections::HashMap<String, String>>,
) -> (StatusCode, Json<Value>) {
    let Some((user_id, _key_id)) = authenticate_request(&state, &headers).await else {
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({"error":"Unauthorized"})),
        );
    };
    let explicit_session = query.get("sessionId").cloned();
    let session_id = match explicit_session {
        Some(value) => Some(value),
        None => state.resolve_active_session_id(&user_id).await,
    };
    let Some(session_id) = session_id else {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({"error":"No active session"})),
        );
    };
    if !valid_session_id(&session_id) {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({"error":"invalid sessionId"})),
        );
    }
    let catalog = state
        .read_session_catalog(&user_id, &session_id)
        .await
        .unwrap_or(Value::Null);
    (StatusCode::OK, Json(json!({"catalog":catalog})))
}

fn mcp_invocation_budget(tier: &str) -> (usize, i64) {
    let window_ms = std::env::var("MCP_INVOCATIONS_WINDOW_MS")
        .ok()
        .and_then(|value| value.parse::<i64>().ok())
        .filter(|value| *value > 0)
        .unwrap_or(60_000);
    let env_name = match tier.to_ascii_lowercase().as_str() {
        "basic" => "MCP_INVOCATIONS_BASIC_MAX",
        "pro" => "MCP_INVOCATIONS_PRO_MAX",
        _ => "MCP_INVOCATIONS_FREE_MAX",
    };
    let default = match env_name {
        "MCP_INVOCATIONS_BASIC_MAX" => 300,
        "MCP_INVOCATIONS_PRO_MAX" => 1_200,
        _ => 100,
    };
    let max_requests = std::env::var(env_name)
        .ok()
        .and_then(|value| value.parse::<usize>().ok())
        .filter(|value| *value > 0)
        .unwrap_or(default);
    (max_requests, window_ms)
}

async fn resolve_invocation_tier(state: &AppState, user_id: &str) -> String {
    let Some(database) = state.database.as_ref() else {
        return "free".into();
    };
    sqlx::query_scalar::<_, String>(
        r#"SELECT t.tier FROM member m
           JOIN org_tiers t ON t."organizationId" = m."organizationId"
           WHERE m."userId" = $1
           ORDER BY m."createdAt" ASC
           LIMIT 1"#,
    )
    .bind(user_id)
    .fetch_optional(database.pool())
    .await
    .ok()
    .flatten()
    .unwrap_or_else(|| "free".into())
}

async fn drain_mcp_invocations(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<std::collections::HashMap<String, String>>,
) -> Response {
    if state.demo_mode {
        return (
            StatusCode::FORBIDDEN,
            Json(json!({"error":"MCP is not available in demo mode"})),
        )
            .into_response();
    }
    let Some((user_id, key_id)) = authenticate_request(&state, &headers).await else {
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({"error":"Unauthorized"})),
        )
            .into_response();
    };
    let identity = key_id
        .as_ref()
        .map(|id| format!("key:{id}"))
        .unwrap_or_else(|| format!("user:{user_id}"));
    let tier = resolve_invocation_tier(&state, &user_id).await;
    let (limit, window_ms) = mcp_invocation_budget(&tier);
    if let Some((false, retry_after_ms)) = state
        .redis_sliding_window(&format!("mcp:invocations:{identity}"), limit, window_ms)
        .await
    {
        return (
            StatusCode::TOO_MANY_REQUESTS,
            [(
                header::RETRY_AFTER,
                ((retry_after_ms + 999) / 1000).to_string(),
            )],
            Json(json!({"error":"Too many requests","retryAfterMs":retry_after_ms})),
        )
            .into_response();
    }
    let Some(session_id) = query.get("sessionId") else {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({"error":"invalid sessionId"})),
        )
            .into_response();
    };
    if !valid_session_id(session_id) {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({"error":"invalid sessionId"})),
        )
            .into_response();
    }
    let invocations = state.drain_tool_invocations(&user_id, session_id).await;
    (StatusCode::OK, Json(json!({"invocations":invocations}))).into_response()
}

async fn write_mcp_result(
    State(state): State<AppState>,
    headers: HeaderMap,
    body_bytes: axum::body::Bytes,
) -> (StatusCode, Json<Value>) {
    if state.demo_mode {
        return (
            StatusCode::FORBIDDEN,
            Json(json!({"error":"MCP is not available in demo mode"})),
        );
    }
    let Some((user_id, _key_id)) = authenticate_request(&state, &headers).await else {
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({"error":"Unauthorized"})),
        );
    };
    if body_bytes.len() > 1024 * 1024 {
        return (
            StatusCode::PAYLOAD_TOO_LARGE,
            Json(json!({"error":"Payload too large"})),
        );
    }
    let Ok(body) = serde_json::from_slice::<Value>(&body_bytes) else {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({"error":"invalid JSON body"})),
        );
    };
    if !body.is_object() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({"error":"invalid request body"})),
        );
    }
    let Some(session_id) = body.get("sessionId").and_then(Value::as_str) else {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({"error":"invalid sessionId"})),
        );
    };
    let Some(request_id) = body.get("requestId").and_then(Value::as_str) else {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({"error":"requestId is required"})),
        );
    };
    if !valid_session_id(session_id) {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({"error":"invalid sessionId"})),
        );
    }
    if !valid_session_id(request_id) {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({"error":"invalid requestId"})),
        );
    }
    if !state
        .owns_tool_invocation(&user_id, session_id, request_id)
        .await
    {
        return (
            StatusCode::FORBIDDEN,
            Json(json!({"error":"requestId not owned by this session"})),
        );
    }
    let result = body.get("result").cloned().unwrap_or(Value::Null);
    if serde_json::to_string(&result)
        .map(|text| text.len() > 512 * 1024)
        .unwrap_or(true)
    {
        return (
            StatusCode::FORBIDDEN,
            Json(json!({"error":"result payload too large"})),
        );
    }
    state
        .write_tool_result(&user_id, session_id, request_id, result)
        .await;
    (StatusCode::OK, Json(json!({"ok":true})))
}

#[cfg(test)]
mod tests {
    use super::valid_session_id;

    #[test]
    fn same_origin_browser_request_requires_matching_origin_host() {
        let mut headers = axum::http::HeaderMap::new();
        headers.insert(axum::http::header::HOST, "127.0.0.1:8080".parse().unwrap());
        headers.insert(
            axum::http::header::ORIGIN,
            "http://127.0.0.1:8080".parse().unwrap(),
        );
        assert!(super::same_origin_browser_request(&headers));
        headers.insert(
            axum::http::header::ORIGIN,
            "https://evil.example".parse().unwrap(),
        );
        assert!(!super::same_origin_browser_request(&headers));
        headers.insert(
            axum::http::header::ORIGIN,
            "http://127.0.0.1:8080".parse().unwrap(),
        );
        assert!(super::same_origin_browser_request(&headers));
        headers.insert(
            axum::http::header::HOST,
            "loopback.evil.example:8080".parse().unwrap(),
        );
        headers.insert(
            axum::http::header::ORIGIN,
            "http://loopback.evil.example:8080".parse().unwrap(),
        );
        assert!(!super::same_origin_browser_request(&headers));
        headers.insert(axum::http::header::HOST, "localhost".parse().unwrap());
        headers.insert(
            axum::http::header::ORIGIN,
            "https://localhost".parse().unwrap(),
        );
        assert!(!super::same_origin_browser_request(&headers));
        headers.insert("x-forwarded-proto", "https".parse().unwrap());
        assert!(super::same_origin_browser_request(&headers));
        headers.remove("x-forwarded-proto");
        headers.insert(axum::http::header::HOST, "[::1]:8080".parse().unwrap());
        headers.insert(
            axum::http::header::ORIGIN,
            "http://[::1]:8080".parse().unwrap(),
        );
        assert!(super::same_origin_browser_request(&headers));
        headers.insert(axum::http::header::HOST, "127.0.0.1:8080".parse().unwrap());
        headers.remove(axum::http::header::ORIGIN);
        assert!(!super::same_origin_browser_request(&headers));
    }

    #[test]
    fn ingest_slo_exclusions_do_not_hide_on_demand_activated_sources() {
        let mut state = crate::AppState::new(vec![]);
        state.data_source_catalog = std::sync::Arc::new(serde_json::json!({
            "inactiveIds": ["earth.activated", "earth.inactive"],
            "disabledIds": ["earth.disabled"]
        }));
        state
            .activated_source_ids
            .write()
            .expect("activated sources poisoned")
            .insert("earth.activated".to_owned());
        let excluded = super::ingest_slo_excluded_ids(&state);
        assert!(!excluded.contains("earth.activated"));
        assert!(excluded.contains("earth.inactive"));
        assert!(excluded.contains("earth.disabled"));
    }

    #[test]
    fn session_id_matches_upstream_36_character_alphabet() {
        assert!(valid_session_id("550e8400-e29b-41d4-a716-446655440000"));
        assert!(valid_session_id(&"a".repeat(36)));
        assert!(!valid_session_id(&"a".repeat(32)));
        assert!(!valid_session_id(&"g".repeat(36)));
        assert!(!valid_session_id(""));
    }

    #[test]
    fn catalog_tools_follow_upstream_shape_validation() {
        use serde_json::json;
        assert!(super::catalog_body_valid(&json!({
            "tools":[{"namespacedName":"plugin__tool","description":"Tool","inputSchema":{}}],
            "capabilities":[]
        })));
        assert!(!super::catalog_body_valid(&json!({
            "tools":[{"namespacedName":"missing-namespace","description":"Tool","inputSchema":{}}],
            "capabilities":[]
        })));
        assert!(!super::catalog_body_valid(&json!({
            "tools":[{"namespacedName":"plugin__tool","inputSchema":{}}],
            "capabilities":[]
        })));
    }
}
