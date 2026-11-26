use axum::body::{to_bytes, Body};
use axum::http::{Request, StatusCode};
use chrono::Utc;
use tower::ServiceExt;
use wwv_core::{GeoEntity, PluginCategory, PluginFormat, PluginManifest, PluginType, TrustTier};
use wwv_server::{router, AppState};

fn test_state() -> AppState {
    AppState::new(vec![PluginManifest {
        id: "core.earthquakes".into(),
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
    }])
}

#[tokio::test]
async fn health_endpoint_reports_ok() {
    let response = router(test_state())
        .oneshot(
            Request::builder()
                .uri("/api/health")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json["status"], "ok");
}

#[tokio::test]
async fn entity_search_returns_inserted_entities() {
    let state = test_state();
    let mut entity = GeoEntity::new("eq-1", "core.earthquakes", 35.0, -78.0, Utc::now());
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
    assert_eq!(response.status(), StatusCode::OK);
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json["entities"].as_array().unwrap().len(), 1);
    assert_eq!(json["entities"][0]["id"], "eq-1");
    assert_eq!(json["entities"][0]["pluginId"], "core.earthquakes");
    assert_eq!(json["entities"][0]["name"], "Test quake");
    assert_eq!(json["count"], 1);
    assert_eq!(json["query"], "quake");
}

#[tokio::test]
async fn entity_search_requires_query() {
    let response = router(test_state())
        .oneshot(
            Request::builder()
                .uri("/api/v1/entities/search")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn region_search_uses_upstream_bounds_and_wrapper() {
    let state = test_state();
    state.store.upsert(GeoEntity::new(
        "eq-1",
        "core.earthquakes",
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
    assert_eq!(response.status(), StatusCode::OK);
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json["count"], 1);
    assert_eq!(json["bounds"]["north"], 40.0);
    assert_eq!(json["entities"][0]["id"], "eq-1");
}
