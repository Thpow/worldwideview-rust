use chrono::Utc;
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::sync::atomic::AtomicUsize;
use std::sync::{Arc, RwLock};
use std::time::Instant;
use tokio::sync::broadcast;
use wwv_core::{DataBus, EntityStore, LayerEvent, PluginManifest, SeederHealth};

use crate::ai::SharedAiIntelligence;
use wwv_persistence::{ApiKeySigner, Database};

#[derive(Clone)]
pub struct GlobeSessionState {
    pub snapshot: Value,
    pub last_seen_ms: i64,
}

pub struct QueuedGlobeCommand {
    pub command: Value,
    pub queued_at_ms: i64,
}

#[derive(Clone)]
pub struct WorkspaceGateInfo {
    pub status: String,
    pub locked: bool,
    pub locked_reason: Option<String>,
    pub expires_at_ms: i64,
}

#[derive(Clone)]
pub struct AppState {
    pub store: EntityStore,
    pub bus: DataBus,
    pub manifests: Arc<Vec<PluginManifest>>,
    pub data_source_catalog: Arc<Value>,
    pub activated_source_ids: Arc<RwLock<HashSet<String>>>,
    pub source_registrations: Arc<HashMap<String, wwv_ingest::SourceRegistration>>,
    pub commands: Arc<RwLock<Vec<Value>>>,
    pub globe_states: Arc<RwLock<HashMap<(String, String), GlobeSessionState>>>,
    pub command_queues: Arc<RwLock<HashMap<(String, String), Vec<QueuedGlobeCommand>>>>,
    pub session_catalogs: Arc<RwLock<HashMap<(String, String), (Value, i64)>>>,
    pub tool_invocations: Arc<RwLock<HashMap<(String, String), Vec<Value>>>>,
    pub tool_results: Arc<RwLock<HashMap<(String, String, String), (Value, i64)>>>,
    pub invocation_owners: Arc<RwLock<HashMap<(String, String, String), i64>>>,
    pub agent_buses: Arc<RwLock<HashMap<String, broadcast::Sender<Value>>>>,
    pub cross_service_nonce_fallback: Arc<RwLock<HashMap<String, i64>>>,
    pub geocode_cache: Arc<RwLock<HashMap<String, (String, i64)>>>,
    pub workspace_gate_cache: Arc<RwLock<HashMap<String, WorkspaceGateInfo>>>,
    pub geocode_user_rate: Arc<RwLock<HashMap<String, i64>>>,
    pub nominatim_gate: Arc<tokio::sync::Mutex<i64>>,
    pub nominatim_waiters: Arc<AtomicUsize>,
    pub seeder_health: Arc<RwLock<HashMap<String, SeederHealth>>>,
    pub ai_intelligence: SharedAiIntelligence,
    pub broker_runtime: wwv_broker::BrokerRuntime,
    pub started_at: Instant,
    pub http_client: reqwest::Client,
    pub database: Option<Database>,
    pub redis: Option<redis::aio::ConnectionManager>,
    pub api_key_signer: Option<ApiKeySigner>,
    pub secure_cookies: bool,
    pub demo_mode: bool,
}

impl AppState {
    pub fn new(manifests: Vec<PluginManifest>) -> Self {
        Self {
            store: EntityStore::default(),
            bus: DataBus::default(),
            manifests: Arc::new(manifests),
            data_source_catalog: Arc::new(Value::Null),
            activated_source_ids: Arc::new(RwLock::new(HashSet::new())),
            source_registrations: Arc::new(HashMap::new()),
            commands: Arc::new(RwLock::new(vec![])),
            globe_states: Arc::new(RwLock::new(HashMap::new())),
            command_queues: Arc::new(RwLock::new(HashMap::new())),
            session_catalogs: Arc::new(RwLock::new(HashMap::new())),
            tool_invocations: Arc::new(RwLock::new(HashMap::new())),
            tool_results: Arc::new(RwLock::new(HashMap::new())),
            invocation_owners: Arc::new(RwLock::new(HashMap::new())),
            agent_buses: Arc::new(RwLock::new(HashMap::new())),
            cross_service_nonce_fallback: Arc::new(RwLock::new(HashMap::new())),
            geocode_cache: Arc::new(RwLock::new(HashMap::new())),
            workspace_gate_cache: Arc::new(RwLock::new(HashMap::new())),
            geocode_user_rate: Arc::new(RwLock::new(HashMap::new())),
            nominatim_gate: Arc::new(tokio::sync::Mutex::new(0)),
            nominatim_waiters: Arc::new(AtomicUsize::new(0)),
            seeder_health: Arc::new(RwLock::new(HashMap::new())),
            ai_intelligence: Arc::new(RwLock::new(crate::ai::AiIntelligenceSnapshot::default())),
            broker_runtime: wwv_broker::BrokerRuntime::default(),
            started_at: Instant::now(),
            http_client: reqwest::Client::new(),
            database: None,
            redis: None,
            api_key_signer: None,
            secure_cookies: false,
            demo_mode: false,
        }
    }

    pub fn with_auth(
        mut self,
        database: Database,
        signer: ApiKeySigner,
        secure_cookies: bool,
    ) -> Self {
        self.database = Some(database);
        self.api_key_signer = Some(signer);
        self.secure_cookies = secure_cookies;
        self
    }

    pub fn with_redis(mut self, redis: redis::aio::ConnectionManager) -> Self {
        self.redis = Some(redis);
        self
    }

    pub fn update_seeder_health(&self, health: SeederHealth) {
        self.seeder_health
            .write()
            .expect("seeder health poisoned")
            .insert(health.plugin_id.clone(), health);
    }

    pub fn seeder_health_snapshot(&self) -> HashMap<String, SeederHealth> {
        self.seeder_health
            .read()
            .expect("seeder health poisoned")
            .clone()
    }

    pub fn spawn_seeder_health_collector(&self) {
        let mut receiver = self.bus.subscribe();
        let registry = self.seeder_health.clone();
        tokio::spawn(async move {
            while let Ok(event) = receiver.recv().await {
                if let LayerEvent::SeederHealth { health, .. } = event {
                    registry
                        .write()
                        .expect("seeder health poisoned")
                        .insert(health.plugin_id.clone(), *health);
                }
            }
        });
    }

    fn agent_bus(&self, user_id: &str) -> broadcast::Sender<Value> {
        self.agent_buses
            .write()
            .expect("agent buses poisoned")
            .entry(user_id.into())
            .or_insert_with(|| broadcast::channel(100).0)
            .clone()
    }

    pub fn publish_agent_action(&self, user_id: &str, action: Value) -> (usize, usize) {
        let bus = self.agent_bus(user_id);
        let subscribers = bus.receiver_count();
        let delivered = bus.send(action).unwrap_or(0);
        (delivered, subscribers)
    }

    pub fn subscribe_agent_actions(&self, user_id: &str) -> broadcast::Receiver<Value> {
        self.agent_bus(user_id).subscribe()
    }

    pub fn agent_subscribers(&self, user_id: &str) -> usize {
        self.agent_bus(user_id).receiver_count()
    }

    pub async fn publish_session_catalog(&self, user_id: &str, session_id: &str, catalog: Value) {
        let serialized = serde_json::to_string(&catalog).unwrap_or_else(|_| "{}".into());
        if serialized.len() > 64 * 1024 {
            tracing::warn!(user_id, "MCP session catalog rejected oversized payload");
            return;
        }
        if let Some(redis) = self.redis.as_ref() {
            let mut connection = redis.clone();
            let key = format!("mcp:catalog:{user_id}:{session_id}");
            let result: redis::RedisResult<()> = redis::cmd("SET")
                .arg(key)
                .arg(serialized)
                .arg("EX")
                .arg(120)
                .query_async(&mut connection)
                .await;
            if let Err(error) = result {
                tracing::warn!(%error, "Redis MCP catalog write failed");
            }
            return;
        }
        self.session_catalogs
            .write()
            .expect("session catalogs poisoned")
            .insert(
                (user_id.into(), session_id.into()),
                (catalog, Utc::now().timestamp_millis()),
            );
    }

    pub async fn read_session_catalog(&self, user_id: &str, session_id: &str) -> Option<Value> {
        if let Some(redis) = self.redis.as_ref() {
            let mut connection = redis.clone();
            let raw: redis::RedisResult<Option<String>> = redis::cmd("GET")
                .arg(format!("mcp:catalog:{user_id}:{session_id}"))
                .query_async(&mut connection)
                .await;
            return raw
                .ok()
                .flatten()
                .and_then(|text| serde_json::from_str::<Value>(&text).ok())
                .filter(|catalog| {
                    catalog.get("tools").is_some_and(Value::is_array)
                        && catalog.get("capabilities").is_some_and(Value::is_array)
                });
        }
        let now = Utc::now().timestamp_millis();
        self.session_catalogs
            .read()
            .expect("session catalogs poisoned")
            .get(&(user_id.into(), session_id.into()))
            .filter(|(_, published_at)| now - *published_at < 120_000)
            .map(|(catalog, _)| catalog.clone())
    }

    pub async fn enqueue_tool_invocation(
        &self,
        user_id: &str,
        session_id: &str,
        invocation: Value,
    ) {
        let serialized = serde_json::to_string(&invocation).unwrap_or_else(|_| "{}".into());
        if let Some(redis) = self.redis.as_ref() {
            let request_id = invocation
                .get("requestId")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let queue_key = format!("mcp:invocations:{user_id}:{session_id}");
            let owner_key = format!("mcp:inv-owner:{user_id}:{session_id}:{request_id}");
            let mut connection = redis.clone();
            let result: redis::RedisResult<()> = redis::pipe()
                .cmd("RPUSH")
                .arg(queue_key.clone())
                .arg(serialized)
                .ignore()
                .cmd("EXPIRE")
                .arg(queue_key)
                .arg(120)
                .ignore()
                .cmd("SET")
                .arg(owner_key)
                .arg("1")
                .arg("EX")
                .arg(300)
                .ignore()
                .query_async(&mut connection)
                .await;
            if let Err(error) = result {
                tracing::warn!(%error, "Redis tool invocation enqueue failed");
            }
            return;
        }
        if let Some(request_id) = invocation.get("requestId").and_then(Value::as_str) {
            self.invocation_owners
                .write()
                .expect("invocation owners poisoned")
                .insert(
                    (user_id.into(), session_id.into(), request_id.into()),
                    Utc::now().timestamp_millis(),
                );
        }
        self.tool_invocations
            .write()
            .expect("tool invocations poisoned")
            .entry((user_id.into(), session_id.into()))
            .or_default()
            .push(invocation);
    }

    pub async fn drain_tool_invocations(&self, user_id: &str, session_id: &str) -> Vec<Value> {
        if let Some(redis) = self.redis.as_ref() {
            let key = format!("mcp:invocations:{user_id}:{session_id}");
            let mut connection = redis.clone();
            let result: redis::RedisResult<(Vec<String>,)> = redis::pipe()
                .atomic()
                .cmd("LRANGE")
                .arg(&key)
                .arg(0)
                .arg(-1)
                .cmd("DEL")
                .arg(key)
                .ignore()
                .query_async(&mut connection)
                .await;
            return result
                .map(|(raw,)| {
                    raw.into_iter()
                        .filter_map(|entry| serde_json::from_str::<Value>(&entry).ok())
                        .filter(|entry| {
                            entry.get("requestId").is_some_and(Value::is_string)
                                && entry.get("tool").is_some_and(Value::is_string)
                                && entry.get("args").is_some_and(Value::is_object)
                        })
                        .collect()
                })
                .unwrap_or_default();
        }
        self.tool_invocations
            .write()
            .expect("tool invocations poisoned")
            .remove(&(user_id.into(), session_id.into()))
            .unwrap_or_default()
    }

    pub async fn owns_tool_invocation(
        &self,
        user_id: &str,
        session_id: &str,
        request_id: &str,
    ) -> bool {
        if let Some(redis) = self.redis.as_ref() {
            let key = format!("mcp:inv-owner:{user_id}:{session_id}:{request_id}");
            let mut connection = redis.clone();
            return redis::cmd("EXISTS")
                .arg(key)
                .query_async::<usize>(&mut connection)
                .await
                .map(|count| count == 1)
                .unwrap_or(false);
        }
        let now = Utc::now().timestamp_millis();
        self.invocation_owners
            .read()
            .expect("invocation owners poisoned")
            .get(&(user_id.into(), session_id.into(), request_id.into()))
            .is_some_and(|owned_at| now - *owned_at < 300_000)
    }

    pub async fn write_tool_result(
        &self,
        user_id: &str,
        session_id: &str,
        request_id: &str,
        result: Value,
    ) {
        if let Some(redis) = self.redis.as_ref() {
            let key = format!("mcp:result:{user_id}:{session_id}:{request_id}");
            let serialized = serde_json::to_string(&result).unwrap_or_else(|_| "null".into());
            let mut connection = redis.clone();
            let write: redis::RedisResult<()> = redis::pipe()
                .cmd("RPUSH")
                .arg(key.clone())
                .arg(serialized)
                .ignore()
                .cmd("EXPIRE")
                .arg(key)
                .arg(120)
                .ignore()
                .query_async(&mut connection)
                .await;
            if let Err(error) = write {
                tracing::warn!(%error, "Redis tool result write failed");
            }
            return;
        }
        self.tool_results
            .write()
            .expect("tool results poisoned")
            .insert(
                (user_id.into(), session_id.into(), request_id.into()),
                (result, Utc::now().timestamp_millis()),
            );
    }

    pub async fn wait_tool_result(
        &self,
        user_id: &str,
        session_id: &str,
        request_id: &str,
        timeout: std::time::Duration,
    ) -> Option<Value> {
        if let Some(redis) = self.redis.as_ref() {
            let key = format!("mcp:result:{user_id}:{session_id}:{request_id}");
            let mut connection = redis.clone();
            let seconds = timeout.as_secs().max(1);
            let result: redis::RedisResult<Option<Vec<String>>> = redis::cmd("BLPOP")
                .arg(key)
                .arg(seconds)
                .query_async(&mut connection)
                .await;
            return result.ok().flatten().and_then(|reply| {
                reply
                    .get(1)
                    .and_then(|raw| serde_json::from_str::<Value>(raw).ok())
            });
        }
        let started = std::time::Instant::now();
        loop {
            let existing = self
                .tool_results
                .write()
                .expect("tool results poisoned")
                .remove(&(user_id.into(), session_id.into(), request_id.into()))
                .map(|(result, _)| result);
            if existing.is_some() || started.elapsed() >= timeout {
                return existing;
            }
            tokio::time::sleep(std::time::Duration::from_millis(250)).await;
        }
    }

    pub async fn redis_get_string(&self, key: &str) -> Option<String> {
        let redis = self.redis.as_ref()?;
        let mut connection = redis.clone();
        redis::cmd("GET")
            .arg(key)
            .query_async::<Option<String>>(&mut connection)
            .await
            .ok()
            .flatten()
    }

    pub async fn redis_set_ex_string(&self, key: &str, value: &str, ttl_seconds: usize) {
        if let Some(redis) = self.redis.as_ref() {
            let mut connection = redis.clone();
            let result: redis::RedisResult<()> = redis::cmd("SET")
                .arg(key)
                .arg(value)
                .arg("EX")
                .arg(ttl_seconds)
                .query_async(&mut connection)
                .await;
            if let Err(error) = result {
                tracing::warn!(%error, "Redis cache write failed");
            }
        }
    }

    /// Redis ZSET sliding-window rate limiter. Returns None when Redis is not configured
    /// or fails; callers use that fail-open signal to apply their local fallback.
    pub async fn redis_sliding_window(
        &self,
        key: &str,
        limit: usize,
        window_ms: i64,
    ) -> Option<(bool, i64)> {
        let redis = self.redis.as_ref()?;
        let mut connection = redis.clone();
        let now = chrono::Utc::now().timestamp_millis();
        let window_start = now - window_ms;
        let ttl_seconds = (window_ms as f64 / 1000.0).ceil() as usize + 1;
        let member = format!("{}:{}", now, uuid::Uuid::new_v4().simple());
        let result: redis::RedisResult<(usize,)> = redis::pipe()
            .cmd("ZREMRANGEBYSCORE")
            .arg(key)
            .arg("-inf")
            .arg(window_start)
            .ignore()
            .cmd("ZADD")
            .arg(key)
            .arg(now)
            .arg(member)
            .ignore()
            .cmd("EXPIRE")
            .arg(key)
            .arg(ttl_seconds)
            .ignore()
            .cmd("ZCARD")
            .arg(key)
            .query_async(&mut connection)
            .await;
        let Ok((count,)) = result else {
            return None;
        };
        if count <= limit {
            return Some((true, 0));
        }
        let oldest: redis::RedisResult<Vec<String>> = redis::cmd("ZRANGE")
            .arg(key)
            .arg(0)
            .arg(0)
            .arg("WITHSCORES")
            .query_async(&mut connection)
            .await;
        let oldest_score = oldest
            .ok()
            .and_then(|flat| flat.get(1)?.parse::<i64>().ok())
            .unwrap_or(now);
        Some((false, (oldest_score + window_ms - now).max(1)))
    }

    /// Read-only Redis sliding-window occupancy check used for throttle polling.
    pub async fn redis_sliding_window_peek(
        &self,
        key: &str,
        window_ms: i64,
    ) -> Option<(usize, i64)> {
        let redis = self.redis.as_ref()?;
        let mut connection = redis.clone();
        let now = chrono::Utc::now().timestamp_millis();
        let window_start = now - window_ms;
        let ttl_seconds = (window_ms as f64 / 1000.0).ceil() as usize + 1;
        let result: redis::RedisResult<(usize,)> = redis::pipe()
            .cmd("ZREMRANGEBYSCORE")
            .arg(key)
            .arg("-inf")
            .arg(window_start)
            .ignore()
            .cmd("EXPIRE")
            .arg(key)
            .arg(ttl_seconds)
            .ignore()
            .cmd("ZCARD")
            .arg(key)
            .query_async(&mut connection)
            .await;
        let Ok((count,)) = result else {
            return None;
        };
        if count == 0 {
            return Some((0, 0));
        }
        let oldest: redis::RedisResult<Vec<String>> = redis::cmd("ZRANGE")
            .arg(key)
            .arg(0)
            .arg(0)
            .arg("WITHSCORES")
            .query_async(&mut connection)
            .await;
        let oldest_score = oldest
            .ok()
            .and_then(|flat| flat.get(1)?.parse::<i64>().ok())
            .unwrap_or(now);
        Some((count, (oldest_score + window_ms - now).max(1)))
    }

    fn globe_state_key(user_id: &str, session_id: &str) -> String {
        format!("globe:state:{user_id}:{session_id}")
    }

    fn globe_sessions_key(user_id: &str) -> String {
        format!("globe:sessions:{user_id}")
    }

    fn command_queue_key(user_id: &str, session_id: &str) -> String {
        format!("globe:commandqueue:{user_id}:{session_id}")
    }

    pub async fn write_globe_state(&self, user_id: &str, session_id: &str, snapshot: Value) {
        let now = Utc::now().timestamp_millis();
        if let Some(redis) = self.redis.as_ref() {
            let mut connection = redis.clone();
            let state_key = Self::globe_state_key(user_id, session_id);
            let sessions_key = Self::globe_sessions_key(user_id);
            let serialized = serde_json::to_string(&snapshot).unwrap_or_else(|_| "{}".into());
            let result: redis::RedisResult<()> = redis::pipe()
                .cmd("SET")
                .arg(state_key)
                .arg(serialized)
                .arg("EX")
                .arg(30)
                .ignore()
                .cmd("ZADD")
                .arg(sessions_key)
                .arg(now)
                .arg(session_id)
                .ignore()
                .query_async(&mut connection)
                .await;
            if let Err(error) = result {
                tracing::warn!(%error, "Redis globe state write failed");
            }
        }
        self.globe_states
            .write()
            .expect("globe state poisoned")
            .insert(
                (user_id.into(), session_id.into()),
                GlobeSessionState {
                    snapshot,
                    last_seen_ms: now,
                },
            );
    }

    pub async fn read_globe_state(&self, user_id: &str, session_id: &str) -> Option<Value> {
        if let Some(redis) = self.redis.as_ref() {
            let mut connection = redis.clone();
            let raw: redis::RedisResult<Option<String>> = redis::cmd("GET")
                .arg(Self::globe_state_key(user_id, session_id))
                .query_async(&mut connection)
                .await;
            return raw
                .ok()
                .flatten()
                .and_then(|text| serde_json::from_str::<Value>(&text).ok());
        }
        let now = Utc::now().timestamp_millis();
        self.globe_states
            .read()
            .expect("globe state poisoned")
            .get(&(user_id.into(), session_id.into()))
            .filter(|state| now - state.last_seen_ms < 30_000)
            .map(|state| state.snapshot.clone())
    }

    pub async fn active_sessions(&self, user_id: &str) -> Vec<(String, i64)> {
        let now = Utc::now().timestamp_millis();
        if let Some(redis) = self.redis.as_ref() {
            let mut connection = redis.clone();
            let key = Self::globe_sessions_key(user_id);
            let flat: redis::RedisResult<Vec<String>> = redis::cmd("ZRANGE")
                .arg(&key)
                .arg(0)
                .arg(-1)
                .arg("WITHSCORES")
                .query_async(&mut connection)
                .await;
            let Ok(flat) = flat else {
                return vec![];
            };
            let mut active = Vec::new();
            let mut stale = Vec::new();
            for pair in flat.chunks_exact(2) {
                let session_id = pair[0].clone();
                let last_seen = pair[1].parse::<i64>().unwrap_or(0);
                if now - last_seen < 45_000 {
                    active.push((session_id, last_seen));
                } else {
                    stale.push(session_id);
                }
            }
            if !stale.is_empty() {
                let mut cleanup_connection = redis.clone();
                let cleanup_key = key.clone();
                tokio::spawn(async move {
                    let _: redis::RedisResult<()> = redis::cmd("ZREM")
                        .arg(cleanup_key)
                        .arg(stale)
                        .query_async(&mut cleanup_connection)
                        .await;
                });
            }
            return active;
        }
        self.globe_states
            .read()
            .expect("globe state poisoned")
            .iter()
            .filter(|((owner, _), state)| owner == user_id && now - state.last_seen_ms < 45_000)
            .map(|((_, session), state)| (session.clone(), state.last_seen_ms))
            .collect()
    }

    pub async fn resolve_active_session_id(&self, user_id: &str) -> Option<String> {
        self.active_sessions(user_id)
            .await
            .into_iter()
            .max_by_key(|(_, last_seen)| *last_seen)
            .map(|(session, _)| session)
    }

    pub async fn enqueue_globe_command(&self, user_id: &str, session_id: &str, command: Value) {
        if let Some(redis) = self.redis.as_ref() {
            let mut connection = redis.clone();
            let key = Self::command_queue_key(user_id, session_id);
            let serialized = serde_json::to_string(&command).unwrap_or_else(|_| "{}".into());
            let result: redis::RedisResult<()> = redis::pipe()
                .cmd("RPUSH")
                .arg(key)
                .arg(serialized)
                .ignore()
                .cmd("EXPIRE")
                .arg(Self::command_queue_key(user_id, session_id))
                .arg(60)
                .ignore()
                .query_async(&mut connection)
                .await;
            if let Err(error) = result {
                tracing::warn!(%error, "Redis globe command enqueue failed");
            }
            return;
        }
        let mut queues = self
            .command_queues
            .write()
            .expect("command queues poisoned");
        let queue = queues
            .entry((user_id.into(), session_id.into()))
            .or_default();
        queue.push(QueuedGlobeCommand {
            command,
            queued_at_ms: Utc::now().timestamp_millis(),
        });
        if queue.len() > 256 {
            let excess = queue.len() - 256;
            queue.drain(..excess);
        }
    }

    pub async fn drain_globe_commands(&self, user_id: &str, session_id: &str) -> Vec<Value> {
        if let Some(redis) = self.redis.as_ref() {
            let mut connection = redis.clone();
            let key = Self::command_queue_key(user_id, session_id);
            let result: redis::RedisResult<(Vec<String>,)> = redis::pipe()
                .atomic()
                .cmd("LRANGE")
                .arg(key)
                .arg(0)
                .arg(-1)
                .cmd("DEL")
                .arg(Self::command_queue_key(user_id, session_id))
                .ignore()
                .query_async(&mut connection)
                .await;
            return result
                .map(|(raw,)| {
                    raw.into_iter()
                        .filter_map(|entry| serde_json::from_str::<Value>(&entry).ok())
                        .filter(|entry| wwv_core::globe_command::is_valid_globe_command(entry))
                        .collect()
                })
                .unwrap_or_default();
        }
        let now = Utc::now().timestamp_millis();
        self.command_queues
            .write()
            .expect("command queues poisoned")
            .remove(&(user_id.into(), session_id.into()))
            .unwrap_or_default()
            .into_iter()
            .filter(|entry| now - entry.queued_at_ms < 60_000)
            .map(|entry| entry.command)
            .filter(|entry| wwv_core::globe_command::is_valid_globe_command(entry))
            .collect()
    }

    pub fn record_command(&self, command: Value) {
        self.bus
            .publish(wwv_core::LayerEvent::globe_command(command.clone()));
        let mut commands = self.commands.write().expect("command log poisoned");
        commands.push(command);
        if commands.len() > 256 {
            let excess = commands.len() - 256;
            commands.drain(..excess);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::AppState;
    use serde_json::json;

    #[tokio::test]
    async fn memory_command_drain_filters_invalid_commands() {
        let state = AppState::new(vec![]);
        state
            .enqueue_globe_command(
                "user",
                "session",
                json!({"type":"pan","lat":91,"lon":0,"alt":1000}),
            )
            .await;
        assert!(state
            .drain_globe_commands("user", "session")
            .await
            .is_empty());
    }

    #[tokio::test]
    async fn memory_globe_state_expires_after_thirty_seconds() {
        let state = AppState::new(vec![]);
        state
            .write_globe_state("user", "session", json!({"ok":true}))
            .await;
        assert!(state.read_globe_state("user", "session").await.is_some());
        state
            .globe_states
            .write()
            .expect("globe state poisoned")
            .get_mut(&("user".into(), "session".into()))
            .expect("state inserted")
            .last_seen_ms -= 31_000;
        assert!(state.read_globe_state("user", "session").await.is_none());
    }
}
