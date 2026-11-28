use serde_json::json;
use wwv_server::AppState;

#[tokio::test]
async fn redis_backed_globe_state_sessions_and_commands_round_trip() {
    let Ok(url) = std::env::var("REDIS_URL") else {
        eprintln!("REDIS_URL not set; skipping Redis integration test");
        return;
    };
    let Ok(client) = redis::Client::open(url) else {
        eprintln!("invalid REDIS_URL; skipping Redis integration test");
        return;
    };
    let Ok(manager) = redis::aio::ConnectionManager::new(client).await else {
        eprintln!("Redis unavailable; skipping Redis integration test");
        return;
    };
    let state = AppState::new(vec![]).with_redis(manager);
    let suffix = uuid::Uuid::new_v4().to_string();
    let user = format!("test-user-{suffix}");
    let session = uuid::Uuid::new_v4().to_string();
    let snapshot = json!({"viewport":{"lat":35.0,"lon":-78.0,"altitude":1000},"layers":{"earthquakes":{"enabled":true}}});

    state
        .write_globe_state(&user, &session, snapshot.clone())
        .await;
    let sessions = state.active_sessions(&user).await;
    assert!(sessions.iter().any(|(id, _)| id == &session));
    assert_eq!(
        state.resolve_active_session_id(&user).await.as_deref(),
        Some(session.as_str())
    );
    assert_eq!(
        state.read_globe_state(&user, &session).await,
        Some(snapshot)
    );

    let command = json!({"type":"pan","lat":35.0,"lon":-78.0,"alt":1000.0});
    state
        .enqueue_globe_command(&user, &session, command.clone())
        .await;
    assert_eq!(
        state.drain_globe_commands(&user, &session).await,
        vec![command]
    );
    assert!(state.drain_globe_commands(&user, &session).await.is_empty());

    if let Some(redis) = state.redis.as_ref() {
        let mut connection = redis.clone();
        let _: redis::RedisResult<()> = redis::cmd("DEL")
            .arg(format!("globe:state:{user}:{session}"))
            .arg(format!("globe:sessions:{user}"))
            .arg(format!("globe:commandqueue:{user}:{session}"))
            .query_async(&mut connection)
            .await;
    }
}
