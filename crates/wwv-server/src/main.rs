#![forbid(unsafe_code)]

use std::time::Duration;
use tracing::{info, warn};
use wwv_core::{PluginCategory, PluginFormat, PluginManifest, PluginType, TrustTier};
use wwv_ingest::{
    register_external_sources, IngestScheduler, IssPositionSource, SourceRegistration,
    UsgsEarthquakeSource,
};
use wwv_persistence::{ApiKeySigner, Database};
use wwv_server::{ai::spawn_ai_intelligence, resolve_server_edition, router, AppState};

fn borders_manifest() -> PluginManifest {
    PluginManifest {
        id: "borders".into(),
        name: "Borders & Labels".into(),
        version: "0.1.0".into(),
        description: Some("Physical 3D country borders and labels".into()),
        plugin_type: PluginType::DataLayer,
        format: PluginFormat::Static,
        trust: TrustTier::BuiltIn,
        capabilities: vec![],
        category: PluginCategory::Infrastructure,
        icon: None,
        compatibility: None,
        requires: None,
        data_source: None,
        field_mapping: None,
        data_file: None,
        rendering: None,
        entry: None,
        assets: vec!["/borders.geojson".into()],
        extends: vec![],
        mcp_tools: vec![],
        mcp_capabilities: vec!["geospatial-overlay".into()],
        local_data: vec![],
        source_metadata: None,
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .init();

    let mut scheduler = IngestScheduler::new();
    let usgs_url = std::env::var("WWV_USGS_URL")
        .unwrap_or_else(|_| wwv_ingest::usgs::DEFAULT_USGS_URL.to_owned());
    let iss_url = std::env::var("WWV_ISS_URL")
        .unwrap_or_else(|_| wwv_ingest::iss::DEFAULT_ISS_URL.to_owned());
    scheduler.register(SourceRegistration::new(
        UsgsEarthquakeSource::new(usgs_url),
        Duration::from_secs(60),
    ));
    scheduler.register(SourceRegistration::new(
        IssPositionSource::new(iss_url),
        Duration::from_secs(10),
    ));

    let external_sources = register_external_sources(&mut scheduler);
    if !external_sources.active_ids.is_empty() {
        info!(
            external_sources = external_sources.active_ids.len(),
            "external data-source packages registered"
        );
    }

    let loadtest_entities = std::env::var("WWV_LOADTEST_ENTITIES").ok().and_then(|raw| {
        match raw.trim().parse::<usize>() {
            Ok(count) if count > 0 => Some(count),
            _ => {
                tracing::warn!("invalid WWV_LOADTEST_ENTITIES value: {raw}");
                None
            }
        }
    });
    if let Some(count) = loadtest_entities {
        // Registered disabled so the manifest appears in the catalog but
        // `WWV_ENABLE_LIVE_INGEST` does not gate (or trigger) polling; the
        // source is polled explicitly after state construction.
        scheduler.register(
            SourceRegistration::new(
                wwv_ingest::SyntheticLoadSource::new(count),
                Duration::from_secs(3600),
            )
            .with_enabled(false),
        );
        info!(count, "synthetic load-test source registered");
    }

    let source_registrations = external_sources
        .registrations
        .iter()
        .map(|registration| {
            (
                registration.source.layer_id().to_owned(),
                registration.clone(),
            )
        })
        .collect::<std::collections::HashMap<_, _>>();
    let mut manifests = scheduler.manifests();
    manifests.push(borders_manifest());
    let mut state = AppState::new(manifests);
    state.source_registrations = std::sync::Arc::new(source_registrations);
    state.data_source_catalog = std::sync::Arc::new(serde_json::json!({
        "profile": std::env::var("WWV_DATA_SOURCE_PROFILE").unwrap_or_else(|_| "core".into()),
        "roots": wwv_ingest::external_source_roots(),
        "totalDiscovered": external_sources.total_discovered,
        "activeCount": external_sources.active_ids.len(),
        "inactiveCount": external_sources.inactive_ids.len(),
        "disabledCount": external_sources.disabled_ids.len(),
        "activeIds": external_sources.active_ids,
        "inactiveIds": external_sources.inactive_ids,
        "disabledIds": external_sources.disabled_ids,
    }));
    if let Ok(database_url) = std::env::var("DATABASE_URL") {
        let database = Database::connect(&database_url).await?;
        database.migrate().await?;
        let edition = resolve_server_edition();
        let signer = ApiKeySigner::from_env(edition)?;
        let secure_cookies = std::env::var("NEXT_PUBLIC_APP_URL")
            .or_else(|_| std::env::var("BETTER_AUTH_URL"))
            .map(|url| url.starts_with("https://"))
            .unwrap_or_else(|_| std::env::var("NODE_ENV").is_ok_and(|value| value == "production"));
        let broker_store = wwv_broker::PgBrokerStore::new(database.pool().clone());
        state = state.with_auth(database, signer, secure_cookies);
        state.broker_runtime.attach_store(broker_store).await;
        state.demo_mode = edition == wwv_core::Edition::Demo;
        info!("PostgreSQL persistence and auth enabled");
    } else {
        info!("DATABASE_URL not set; auth and persistence endpoints return 503");
    }

    if let Ok(redis_url) = std::env::var("REDIS_URL") {
        match redis::Client::open(redis_url) {
            Ok(client) => match redis::aio::ConnectionManager::new(client).await {
                Ok(manager) => {
                    state = state.with_redis(manager);
                    info!("Redis-backed globe state and command queues enabled");
                }
                Err(error) => warn!(%error, "Redis connection failed; using in-memory globe state"),
            },
            Err(error) => warn!(%error, "Invalid REDIS_URL; using in-memory globe state"),
        }
    }

    state.spawn_seeder_health_collector();
    wwv_server::alert_eval::spawn_alert_evaluator(state.clone());
    if std::env::var("WWV_DISABLE_AI_INTELLIGENCE").as_deref() != Ok("true") {
        spawn_ai_intelligence(state.clone());
        info!("AI-first market intelligence enabled");
    }

    if std::env::var("WWV_ENABLE_LIVE_INGEST").as_deref() == Ok("true") {
        scheduler.start(state.store.clone(), state.bus.clone());
        info!("live ingestion enabled");
    } else {
        info!("live ingestion disabled; set WWV_ENABLE_LIVE_INGEST=true to enable public feed polling");
    }

    if let Some(count) = loadtest_entities {
        wwv_ingest::spawn_source_polling(
            SourceRegistration::new(
                wwv_ingest::SyntheticLoadSource::new(count),
                Duration::from_secs(3600),
            ),
            state.store.clone(),
            state.bus.clone(),
            std::sync::Arc::new(tokio::sync::Semaphore::new(1)),
        );
        info!(count, "synthetic load-test polling started");
    }

    let bind = std::env::var("WWV_BIND").unwrap_or_else(|_| "127.0.0.1:8080".into());
    let listener = tokio::net::TcpListener::bind(&bind).await?;
    info!(%bind, "WorldWideView Rust server listening");
    axum::serve(
        listener,
        router(state).into_make_service_with_connect_info::<std::net::SocketAddr>(),
    )
    .await?;
    Ok(())
}
