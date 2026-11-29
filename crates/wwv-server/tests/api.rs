use axum::body::{to_bytes, Body};
use axum::http::{Request, StatusCode};
use chrono::Utc;
use tower::ServiceExt;
use wwv_core::{GeoEntity, PluginCategory, PluginFormat, PluginManifest, PluginType, TrustTier};
use wwv_server::{router, AppState};

// PostgreSQL-backed authenticated entity tests remain part of the parity validation harness;
// these route tests verify the upstream auth gate when no database is configured.

fn test_state() -> AppState {
    AppState::new(vec![PluginManifest {
        id: "earthquakes".into(),
        name: "Earthquakes".into(),
        version: "0.1.0".into(),
        description: None,
        plugin_type: PluginType::DataLayer,
        format: PluginFormat::Declarative,
        trust: TrustTier::BuiltIn,
        capabilities: vec!["data:own".into()],
        category: PluginCategory::NaturalDisaster,
        icon: None,
        compatibility: None,
        requires: None,
        data_source: None,
        field_mapping: None,
        data_file: None,
        rendering: None,
        entry: None,
        assets: vec![],
        extends: vec![],
        mcp_tools: vec![],
        mcp_capabilities: vec![],
        local_data: vec![],
        source_metadata: None,
    }])
}

#[tokio::test]
async fn protected_api_rejects_missing_session_cookie() {
    let response = router(test_state())
        .oneshot(
            Request::builder()
                .uri("/api/layers")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    assert_eq!(
        response.headers().get("www-authenticate").unwrap(),
        "Bearer"
    );
}

#[tokio::test]
async fn unauthenticated_html_root_redirects_to_login() {
    let response = router(test_state())
        .oneshot(Request::builder().uri("/").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::TEMPORARY_REDIRECT);
    assert_eq!(response.headers().get("location").unwrap(), "/login");
}

#[tokio::test]
async fn health_endpoint_reports_unhealthy_without_database() {
    let response = router(test_state())
        .oneshot(
            Request::builder()
                .uri("/api/health")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json["status"], "unhealthy");
    assert_eq!(json["checks"]["db"], false);
    assert_eq!(json["checks"]["config"], true);
}

#[tokio::test]
async fn entity_search_rejects_unauthenticated_requests() {
    let state = test_state();
    let mut entity = GeoEntity::new("eq-1", "earthquakes", 35.0, -78.0, Utc::now());
    entity.label = Some("Test quake".into());
    state.store.upsert(entity);

    let response = router(state)
        .oneshot(
            Request::builder()
                .uri("/api/v1/entities/search?q=quake")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn entity_search_without_query_also_requires_auth() {
    let response = router(test_state())
        .oneshot(
            Request::builder()
                .uri("/api/v1/entities/search")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn region_search_rejects_unauthenticated_requests() {
    let state = test_state();
    state.store.upsert(GeoEntity::new(
        "eq-1",
        "earthquakes",
        35.0,
        -78.0,
        Utc::now(),
    ));

    let response = router(state)
        .oneshot(
            Request::builder()
                .uri("/api/v1/entities/region?north=40&south=30&east=-70&west=-80")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn layers_endpoint_returns_registered_manifest() {
    let response = router(test_state())
        .oneshot(
            Request::builder()
                .uri("/api/layers")
                .header("cookie", "better-auth.session_token=test")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json[0]["id"], "earthquakes");
}

#[tokio::test]
async fn entity_summary_requires_session_and_counts_entities() {
    let state = test_state();
    state.store.upsert(GeoEntity::new(
        "eq-1",
        "earthquakes",
        35.0,
        -78.0,
        Utc::now(),
    ));
    let response = router(state)
        .oneshot(
            Request::builder()
                .uri("/api/entities/summary")
                .header("cookie", "better-auth.session_token=test")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json["total_entities"], 1);
    assert_eq!(json["layers"]["earthquakes"], 1);
}

#[tokio::test]
async fn public_config_contains_engine_discovery_contract() {
    let response = router(test_state())
        .oneshot(
            Request::builder()
                .uri("/api/public-config.js")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let text = String::from_utf8(body.to_vec()).unwrap();
    assert!(text.contains("WWV_ENGINE_CONFIG"));
    assert!(text.contains("localEnginePort"));
    assert!(text.contains("discoveryTimeoutMs"));
}

#[tokio::test]
async fn mcp_get_and_delete_are_auth_gated_with_streaming_headers() {
    for method in ["GET", "DELETE"] {
        let response = router(test_state())
            .oneshot(
                Request::builder()
                    .method(method)
                    .uri("/api/mcp")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
        assert_eq!(response.headers().get("x-accel-buffering").unwrap(), "no");
        assert_eq!(
            response.headers().get("cache-control").unwrap(),
            "no-cache, no-transform"
        );
    }
}

#[tokio::test]
async fn globe_state_is_public_and_reports_entity_summary() {
    let state = test_state();
    state.store.upsert(GeoEntity::new(
        "eq-1",
        "earthquakes",
        35.0,
        -78.0,
        Utc::now(),
    ));
    let response = router(state)
        .oneshot(
            Request::builder()
                .uri("/api/globe/state")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json["entities"]["total_entities"], 1);
    assert_eq!(json["entities"]["layers"]["earthquakes"], 1);
    assert_eq!(json["layers"][0]["id"], "earthquakes");
    assert!(json["uptimeSeconds"].is_number());
    assert!(json["commandLogSize"].is_number());
}

#[tokio::test]
async fn globe_state_write_requires_authenticated_session() {
    // The /api/globe prefix passes the outer gate, but the write handler
    // Anonymous writes are auth-gated; cookie-shaped writes without a valid
    // origin are rejected by the session CSRF guard before session validation.
    for (headers, expected) in [
        (
            vec![("content-type", "application/json")],
            StatusCode::UNAUTHORIZED,
        ),
        (
            vec![
                ("content-type", "application/json"),
                ("cookie", "better-auth.session_token=test"),
            ],
            StatusCode::FORBIDDEN,
        ),
    ] {
        let mut builder = Request::builder().method("POST").uri("/api/globe/state");
        for (name, value) in headers {
            builder = builder.header(name, value);
        }
        let response = router(test_state())
            .oneshot(builder.body(Body::from("{}")).unwrap())
            .await
            .unwrap();
        assert_eq!(response.status(), expected);
    }
}

#[tokio::test]
async fn health_reports_seeder_health_without_authentication() {
    let response = router(test_state())
        .oneshot(
            Request::builder()
                .uri("/api/health")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    // 503 without a database by design; the contract surface here is the
    // presence of the status/checks/seederHealth fields.
    assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert!(json["status"].is_string());
    assert!(json["checks"]["db"].is_boolean());
    assert!(json["seederHealth"].is_object() || json["seederHealth"].is_array());
    assert_eq!(json["version"], env!("CARGO_PKG_VERSION"));
}

#[tokio::test]
async fn readiness_reports_entity_summary_without_authentication() {
    let state = test_state();
    state.store.upsert(GeoEntity::new(
        "eq-1",
        "earthquakes",
        35.0,
        -78.0,
        Utc::now(),
    ));
    let response = router(state)
        .oneshot(
            Request::builder()
                .uri("/api/health/readiness")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json["entities"]["total_entities"], 1);
    assert!(json["checks"]["demoAuth"].is_boolean());
    assert!(json["uptimeSeconds"].is_number());
}

#[tokio::test]
async fn unknown_better_auth_paths_return_not_found() {
    for path in ["/api/ba", "/api/ba/definitely-not-real"] {
        let response = router(test_state())
            .oneshot(Request::builder().uri(path).body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }
}

#[tokio::test]
async fn stream_endpoint_requires_session_shaped_cookie() {
    let response = router(test_state())
        .oneshot(
            Request::builder()
                .uri("/api/stream")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn globe_commands_requires_authenticated_drain() {
    // /api/globe is a public gate prefix, but the drain handler
    // authenticates internally.
    let response = router(test_state())
        .oneshot(
            Request::builder()
                .uri("/api/globe/commands?sessionId=00000000-0000-0000-0000-000000000000")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn data_source_catalog_requires_session_cookie() {
    for (path, expected) in [
        ("/api/data-sources/catalog", StatusCode::UNAUTHORIZED),
        ("/api/earthquake", StatusCode::UNAUTHORIZED),
        ("/api/iss", StatusCode::UNAUTHORIZED),
        ("/api/iss/positions", StatusCode::UNAUTHORIZED),
    ] {
        let response = router(test_state())
            .oneshot(Request::builder().uri(path).body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(response.status(), expected, "path {path}");
    }
}

#[tokio::test]
async fn options_preflight_passes_the_auth_gate() {
    let response = router(test_state())
        .oneshot(
            Request::builder()
                .method("OPTIONS")
                .uri("/api/layers")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_ne!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn setup_status_reflects_marketplace_cors() {
    for method in ["GET", "OPTIONS"] {
        let response = router(test_state())
            .oneshot(
                Request::builder()
                    .method(method)
                    .uri("/api/auth/setup-status")
                    .header("origin", "http://marketplace.local")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(
            response
                .headers()
                .get("access-control-allow-origin")
                .unwrap(),
            "http://marketplace.local"
        );
        assert_eq!(
            response
                .headers()
                .get("access-control-allow-private-network")
                .unwrap(),
            "true"
        );
    }
}
