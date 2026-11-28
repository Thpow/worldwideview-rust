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

    state.redis_set_ex_string("test:cache", "cached", 5).await;
    assert_eq!(
        state.redis_get_string("test:cache").await.as_deref(),
        Some("cached")
    );
    let rate_key = format!("test:ratelimit:{suffix}");
    assert_eq!(
        state.redis_sliding_window(&rate_key, 1, 60_000).await,
        Some((true, 0))
    );
    let second = state.redis_sliding_window(&rate_key, 1, 60_000).await;
    assert!(matches!(second, Some((false, retry)) if retry > 0));

    let catalog = json!({"tools":[],"capabilities":[],"filterDefinitions":{}});
    state
        .publish_session_catalog(&user, &session, catalog.clone())
        .await;
    assert_eq!(
        state.read_session_catalog(&user, &session).await,
        Some(catalog)
    );

    let invocation = json!({"requestId":"req-1","tool":"demo.tool","args":{}});
    state
        .enqueue_tool_invocation(&user, &session, invocation.clone())
        .await;
    assert!(state.owns_tool_invocation(&user, &session, "req-1").await);
    assert_eq!(
        state.drain_tool_invocations(&user, &session).await,
        vec![invocation]
    );
    let result = json!({"ok":true});
    state
        .write_tool_result(&user, &session, "req-1", result.clone())
        .await;
    assert_eq!(
        state
            .wait_tool_result(&user, &session, "req-1", std::time::Duration::from_secs(1))
            .await,
        Some(result)
    );

    if let Some(redis) = state.redis.as_ref() {
        let mut connection = redis.clone();
        let _: redis::RedisResult<()> = redis::cmd("DEL")
            .arg(format!("globe:state:{user}:{session}"))
            .arg(format!("globe:sessions:{user}"))
            .arg(format!("globe:commandqueue:{user}:{session}"))
            .arg("test:cache")
            .arg(format!("test:ratelimit:{suffix}"))
            .arg(format!("mcp:catalog:{user}:{session}"))
            .arg(format!("mcp:invocations:{user}:{session}"))
            .arg(format!("mcp:inv-owner:{user}:{session}:req-1"))
            .arg(format!("mcp:result:{user}:{session}:req-1"))
            .query_async(&mut connection)
            .await;
    }
}
