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
