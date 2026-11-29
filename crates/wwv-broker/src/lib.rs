#![forbid(unsafe_code)]

pub mod mcp;
mod store;

pub use store::{PgBrokerStore, RobinhoodCredential};

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use chrono::{DateTime, Utc};
use rand::RngCore;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::sync::{Arc, RwLock};
use uuid::Uuid;

use crate::mcp::RobinhoodMcpClient;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TradingMode {
    Off,
    Paper,
    Robinhood,
}

impl TradingMode {
    pub fn parse(value: &str) -> Self {
        match value.trim().to_ascii_lowercase().as_str() {
            "off" | "disabled" => Self::Off,
            "robinhood" | "live" => Self::Robinhood,
            _ => Self::Paper,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Paper => "paper",
            Self::Robinhood => "robinhood",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExecutionConfig {
    pub mode: TradingMode,
    pub autonomy_enabled: bool,
    pub min_confidence: f64,
    pub max_premium_usd: f64,
    pub max_daily_premium_usd: f64,
    pub max_open_positions: u32,
    pub max_contracts_per_signal: u32,
    pub max_new_orders_per_cycle: u32,
    pub max_spread_percent: f64,
    pub min_open_interest: u64,
    pub min_days_to_expiration: u32,
    pub max_days_to_expiration: u32,
}

impl Default for ExecutionConfig {
    fn default() -> Self {
        Self {
            mode: TradingMode::Paper,
            autonomy_enabled: true,
            min_confidence: 0.72,
            max_premium_usd: 1_000.0,
            max_daily_premium_usd: 2_500.0,
            max_open_positions: 5,
            max_contracts_per_signal: 2,
            max_new_orders_per_cycle: 1,
            max_spread_percent: 25.0,
            min_open_interest: 50,
            min_days_to_expiration: 21,
            max_days_to_expiration: 45,
        }
    }
}

impl ExecutionConfig {
    pub fn from_env() -> Self {
        let mut config = Self::default();
        if let Ok(value) = std::env::var("WWV_TRADING_MODE") {
            config.mode = TradingMode::parse(&value);
        }
        if let Ok(value) = std::env::var("WWV_TRADING_AUTONOMY") {
            config.autonomy_enabled = !matches!(value.as_str(), "0" | "false" | "off" | "disabled");
        }
        for (name, apply) in [
            ("WWV_TRADING_MIN_CONFIDENCE", 0),
            ("WWV_TRADING_MAX_PREMIUM_USD", 1),
            ("WWV_TRADING_MAX_DAILY_PREMIUM_USD", 2),
            ("WWV_TRADING_MAX_SPREAD_PERCENT", 3),
        ] {
            if let Some(value) = std::env::var(name)
                .ok()
                .and_then(|value| value.parse::<f64>().ok())
            {
                match apply {
                    0 => config.min_confidence = value.clamp(0.0, 1.0),
                    1 => config.max_premium_usd = value.max(0.0),
                    2 => config.max_daily_premium_usd = value.max(0.0),
                    3 => config.max_spread_percent = value.max(0.0),
                    _ => {}
                }
            }
        }
        for (name, apply) in [
            ("WWV_TRADING_MAX_OPEN_POSITIONS", 0),
            ("WWV_TRADING_MAX_CONTRACTS_PER_SIGNAL", 1),
            ("WWV_TRADING_MAX_NEW_ORDERS_PER_CYCLE", 2),
            ("WWV_TRADING_MIN_OPEN_INTEREST", 3),
            ("WWV_TRADING_MIN_DTE", 4),
            ("WWV_TRADING_MAX_DTE", 5),
        ] {
            if let Some(value) = std::env::var(name)
                .ok()
                .and_then(|value| value.parse::<u32>().ok())
            {
                match apply {
                    0 => config.max_open_positions = value,
                    1 => config.max_contracts_per_signal = value.max(1),
                    2 => config.max_new_orders_per_cycle = value.max(1),
                    3 => config.min_open_interest = value as u64,
                    4 => config.min_days_to_expiration = value,
                    5 => config.max_days_to_expiration = value.max(config.min_days_to_expiration),
                    _ => {}
                }
            }
        }
        if config.mode == TradingMode::Robinhood {
            config.autonomy_enabled = std::env::var("WWV_TRADING_AUTONOMY")
                .map(|value| matches!(value.as_str(), "1" | "true" | "on" | "enabled"))
                .unwrap_or(false);
        }
        config
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TradeSignal {
    pub id: String,
    pub underlying: String,
    pub direction: String,
    pub strategy: String,
    pub confidence: f64,
    pub score: f64,
    pub thesis: String,
    pub market_confirmation: String,
    pub underlying_price: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BrokerOrderRecord {
    pub id: String,
    pub ref_id: String,
    pub signal_id: String,
    pub broker: String,
    pub underlying: String,
    pub option_type: String,
    pub strategy: String,
    pub quantity: u32,
    pub limit_price: Option<f64>,
    pub estimated_premium_usd: f64,
    pub status: String,
    pub mode: TradingMode,
    pub thesis: String,
    pub request: serde_json::Value,
    pub response: serde_json::Value,
    pub error: Option<String>,
    #[serde(with = "wwv_core::serde_millis::datetime")]
    pub created_at: DateTime<Utc>,
    #[serde(with = "wwv_core::serde_millis::datetime")]
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BrokerAuditEvent {
    pub id: String,
    pub event_type: String,
    pub message: String,
    pub signal_id: Option<String>,
    pub order_id: Option<String>,
    pub details: serde_json::Value,
    #[serde(with = "wwv_core::serde_millis::datetime")]
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BrokerExecutionState {
    pub mode: TradingMode,
    pub autonomy_enabled: bool,
    pub connection_status: String,
    pub account_number_masked: Option<String>,
    pub buying_power: Option<f64>,
    pub open_positions: usize,
    pub daily_premium_usd: f64,
    pub orders: Vec<BrokerOrderRecord>,
    pub audit: Vec<BrokerAuditEvent>,
    pub last_error: Option<String>,
    #[serde(with = "wwv_core::serde_millis::option_datetime")]
    pub updated_at: Option<DateTime<Utc>>,
}

impl Default for BrokerExecutionState {
    fn default() -> Self {
        Self {
            mode: TradingMode::Paper,
            autonomy_enabled: true,
            connection_status: "paper".into(),
            account_number_masked: None,
            buying_power: None,
            open_positions: 0,
            daily_premium_usd: 0.0,
            orders: vec![],
            audit: vec![],
            last_error: None,
            updated_at: None,
        }
    }
}

#[derive(Clone)]
pub struct BrokerRuntime {
    config: Arc<RwLock<ExecutionConfig>>,
    state: Arc<RwLock<BrokerExecutionState>>,
    http: reqwest::Client,
    mcp: Arc<tokio::sync::Mutex<RobinhoodMcpClient>>,
    token_lock: Arc<tokio::sync::Mutex<()>>,
    store: Arc<RwLock<Option<PgBrokerStore>>>,
    credential: Arc<RwLock<Option<RobinhoodCredential>>>,
    pending_oauth: Arc<RwLock<Option<PendingOAuth>>>,
}

impl Default for BrokerRuntime {
    fn default() -> Self {
        Self::new(ExecutionConfig::from_env())
    }
}

impl BrokerRuntime {
    pub fn new(config: ExecutionConfig) -> Self {
        let state = BrokerExecutionState {
            mode: config.mode,
            autonomy_enabled: config.autonomy_enabled,
            connection_status: match config.mode {
                TradingMode::Off => "disabled".into(),
                TradingMode::Paper => "paper".into(),
                TradingMode::Robinhood => "not_connected".into(),
            },
            ..BrokerExecutionState::default()
        };
        Self {
            config: Arc::new(RwLock::new(config)),
            state: Arc::new(RwLock::new(state)),
            http: reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(20))
                .user_agent("worldwideview-rust broker")
                .build()
                .unwrap_or_else(|_| reqwest::Client::new()),
            mcp: Arc::new(tokio::sync::Mutex::new(RobinhoodMcpClient::default())),
            token_lock: Arc::new(tokio::sync::Mutex::new(())),
            store: Arc::new(RwLock::new(None)),
            credential: Arc::new(RwLock::new(None)),
            pending_oauth: Arc::new(RwLock::new(None)),
        }
    }

    pub fn config(&self) -> ExecutionConfig {
        self.config.read().expect("broker config poisoned").clone()
    }

    pub fn snapshot(&self) -> BrokerExecutionState {
        self.state.read().expect("broker state poisoned").clone()
    }

    pub fn set_autonomy_enabled(&self, enabled: bool) {
        self.config
            .write()
            .expect("broker config poisoned")
            .autonomy_enabled = enabled;
        let mut state = self.state.write().expect("broker state poisoned");
        state.autonomy_enabled = enabled;
        state.updated_at = Some(Utc::now());
        push_audit(
            &mut state,
            if enabled {
                "autonomy_enabled"
            } else {
                "autonomy_disabled"
            },
            if enabled {
                "Autonomous execution enabled"
            } else {
                "Autonomous execution disabled"
            },
            None,
            None,
            serde_json::json!({}),
        );
    }

    pub fn update_risk_config(&self, patch: ExecutionConfigPatch) -> ExecutionConfig {
        let mut config = self.config.write().expect("broker config poisoned");
        if let Some(value) = patch.min_confidence {
            config.min_confidence = value.clamp(0.0, 1.0);
        }
        if let Some(value) = patch.max_premium_usd {
            config.max_premium_usd = value.max(0.0);
        }
        if let Some(value) = patch.max_daily_premium_usd {
            config.max_daily_premium_usd = value.max(0.0);
        }
        if let Some(value) = patch.max_open_positions {
            config.max_open_positions = value;
        }
        if let Some(value) = patch.max_contracts_per_signal {
            config.max_contracts_per_signal = value.max(1);
        }
        if let Some(value) = patch.max_new_orders_per_cycle {
            config.max_new_orders_per_cycle = value.max(1);
        }
        if let Some(value) = patch.max_spread_percent {
            config.max_spread_percent = value.max(0.0);
        }
        if let Some(value) = patch.min_open_interest {
            config.min_open_interest = value;
        }
        if let Some(value) = patch.min_days_to_expiration {
            config.min_days_to_expiration = value;
        }
        if let Some(value) = patch.max_days_to_expiration {
            config.max_days_to_expiration = value.max(config.min_days_to_expiration);
        }
        config.clone()
    }

    pub async fn process_signals(&self, signals: Vec<TradeSignal>) -> Vec<BrokerOrderRecord> {
        let config = self.config();
        if config.mode == TradingMode::Off || !config.autonomy_enabled {
            return vec![];
        }
        let mut created = Vec::new();
        for signal in signals {
            if created.len() >= config.max_new_orders_per_cycle as usize {
                break;
            }
            if let Some(order) = self.evaluate_signal(&signal, &config).await {
                created.push(order);
            }
        }
        created
    }

    async fn evaluate_signal(
        &self,
        signal: &TradeSignal,
        config: &ExecutionConfig,
    ) -> Option<BrokerOrderRecord> {
        if signal.confidence < config.min_confidence {
            self.audit(
                "signal_skipped",
                "Signal confidence below execution threshold",
                Some(signal.id.clone()),
                None,
                serde_json::json!({"confidence":signal.confidence,"minimum":config.min_confidence}),
            );
            return None;
        }
        let option_type = match signal.direction.as_str() {
            "bullish" => "call",
            "bearish" => "put",
            _ => {
                self.audit(
                    "signal_skipped",
                    "Volatility signal skipped because autonomous execution currently uses defined-risk single-leg options",
                    Some(signal.id.clone()),
                    None,
                    serde_json::json!({"direction":signal.direction}),
                );
                return None;
            }
        };
        if self.has_active_signal(&signal.id) {
            return None;
        }
        let underlying_price = signal.underlying_price.unwrap_or(100.0).max(1.0);
        let estimated_contract_price = (underlying_price * 0.012).clamp(0.5, 15.0);
        let contract_cost = estimated_contract_price * 100.0;
        let quantity = (config.max_premium_usd / contract_cost)
            .floor()
            .min(config.max_contracts_per_signal as f64) as u32;
        if quantity == 0 {
            self.audit(
                "risk_rejected",
                "Estimated contract cost exceeds per-trade premium limit",
                Some(signal.id.clone()),
                None,
                serde_json::json!({"estimatedContractCost":contract_cost,"maxPremiumUsd":config.max_premium_usd}),
            );
            return None;
        }
        let estimated_premium = contract_cost * quantity as f64;
        if !self.risk_budget_allows(estimated_premium, config) {
            self.audit(
                "risk_rejected",
                "Daily premium or open-position risk limit blocked execution",
                Some(signal.id.clone()),
                None,
                serde_json::json!({"estimatedPremiumUsd":estimated_premium}),
            );
            return None;
        }
        match config.mode {
            TradingMode::Paper => Some(self.execute_paper(
                signal,
                option_type,
                quantity,
                estimated_contract_price,
                estimated_premium,
            )),
            TradingMode::Robinhood => self.execute_robinhood(signal, option_type, config).await,
            TradingMode::Off => None,
        }
    }

    fn execute_paper(
        &self,
        signal: &TradeSignal,
        option_type: &str,
        quantity: u32,
        contract_price: f64,
        estimated_premium: f64,
    ) -> BrokerOrderRecord {
        let now = Utc::now();
        let order = BrokerOrderRecord {
            id: Uuid::new_v4().to_string(),
            ref_id: Uuid::new_v4().to_string(),
            signal_id: signal.id.clone(),
            broker: "paper".into(),
            underlying: signal.underlying.clone(),
            option_type: option_type.into(),
            strategy: signal.strategy.clone(),
            quantity,
            limit_price: Some(contract_price),
            estimated_premium_usd: estimated_premium,
            status: "paper_accepted".into(),
            mode: TradingMode::Paper,
            thesis: signal.thesis.clone(),
            request: serde_json::json!({
                "instrument":"option",
                "underlying":signal.underlying,
                "optionType":option_type,
                "side":"buy",
                "positionEffect":"open",
                "quantity":quantity,
                "type":"limit",
                "price":contract_price,
            }),
            response: serde_json::json!({"paper":true,"status":"accepted"}),
            error: None,
            created_at: now,
            updated_at: now,
        };
        self.record_order(order.clone());
        order
    }

    fn has_active_signal(&self, signal_id: &str) -> bool {
        self.state
            .read()
            .expect("broker state poisoned")
            .orders
            .iter()
            .any(|order| {
                order.signal_id == signal_id
                    && !matches!(
                        order.status.as_str(),
                        "rejected" | "failed" | "cancelled" | "error"
                    )
            })
    }

    fn risk_budget_allows(&self, estimated_premium: f64, config: &ExecutionConfig) -> bool {
        let state = self.state.read().expect("broker state poisoned");
        let today = Utc::now().date_naive();
        let daily_premium: f64 = state
            .orders
            .iter()
            .filter(|order| order.created_at.date_naive() == today)
            .map(|order| order.estimated_premium_usd)
            .sum();
        state.open_positions < config.max_open_positions as usize
            && daily_premium + estimated_premium <= config.max_daily_premium_usd
    }

    fn record_order(&self, order: BrokerOrderRecord) {
        let mut state = self.state.write().expect("broker state poisoned");
        state.open_positions = state
            .orders
            .iter()
            .filter(|existing| {
                matches!(
                    existing.status.as_str(),
                    "paper_accepted" | "queued" | "confirmed" | "partially_filled" | "filled"
                )
            })
            .count()
            + 1;
        state.last_error = None;
        state.updated_at = Some(Utc::now());
        push_audit(
            &mut state,
            "order_submitted",
            "Autonomous order accepted by execution engine",
            Some(order.signal_id.clone()),
            Some(order.id.clone()),
            order.request.clone(),
        );
        state.orders.insert(0, order.clone());
        state.orders.truncate(100);
        let today = Utc::now().date_naive();
        state.daily_premium_usd = state
            .orders
            .iter()
            .filter(|existing| existing.created_at.date_naive() == today)
            .map(|existing| existing.estimated_premium_usd)
            .sum();
        drop(state);
        self.persist_order(order);
    }

    fn set_error(&self, error: String) {
        let mut state = self.state.write().expect("broker state poisoned");
        state.last_error = Some(error);
        state.updated_at = Some(Utc::now());
    }

    fn audit(
        &self,
        event_type: &str,
        message: &str,
        signal_id: Option<String>,
        order_id: Option<String>,
        details: serde_json::Value,
    ) {
        let mut state = self.state.write().expect("broker state poisoned");
        let event = push_audit(
            &mut state, event_type, message, signal_id, order_id, details,
        );
        state.updated_at = Some(Utc::now());
        drop(state);
        self.persist_audit(event);
    }
}

fn push_audit(
    state: &mut BrokerExecutionState,
    event_type: &str,
    message: &str,
    signal_id: Option<String>,
    order_id: Option<String>,
    details: serde_json::Value,
) -> BrokerAuditEvent {
    let event = BrokerAuditEvent {
        id: Uuid::new_v4().to_string(),
        event_type: event_type.into(),
        message: message.into(),
        signal_id,
        order_id,
        details,
        created_at: Utc::now(),
    };
    state.audit.insert(0, event.clone());
    state.audit.truncate(200);
    event
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExecutionConfigPatch {
    pub min_confidence: Option<f64>,
    pub max_premium_usd: Option<f64>,
    pub max_daily_premium_usd: Option<f64>,
    pub max_open_positions: Option<u32>,
    pub max_contracts_per_signal: Option<u32>,
    pub max_new_orders_per_cycle: Option<u32>,
    pub max_spread_percent: Option<f64>,
    pub min_open_interest: Option<u64>,
    pub min_days_to_expiration: Option<u32>,
    pub max_days_to_expiration: Option<u32>,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn signal(confidence: f64) -> TradeSignal {
        TradeSignal {
            id: "s1".into(),
            underlying: "SPY".into(),
            direction: "bullish".into(),
            strategy: "long_call".into(),
            confidence,
            score: 8.0,
            thesis: "test thesis".into(),
            market_confirmation: "confirmed".into(),
            underlying_price: Some(500.0),
        }
    }

    #[tokio::test]
    async fn paper_execution_creates_defined_risk_order() {
        let runtime = BrokerRuntime::new(ExecutionConfig::default());
        let orders = runtime.process_signals(vec![signal(0.9)]).await;
        assert_eq!(orders.len(), 1);
        assert_eq!(orders[0].status, "paper_accepted");
        assert_eq!(orders[0].option_type, "call");
        assert!(orders[0].estimated_premium_usd <= 1000.0);
    }

    #[tokio::test]
    async fn duplicate_signal_is_not_traded_twice() {
        let runtime = BrokerRuntime::new(ExecutionConfig::default());
        assert_eq!(runtime.process_signals(vec![signal(0.9)]).await.len(), 1);
        assert_eq!(runtime.process_signals(vec![signal(0.9)]).await.len(), 0);
    }

    #[tokio::test]
    async fn confidence_threshold_blocks_order() {
        let runtime = BrokerRuntime::new(ExecutionConfig::default());
        assert_eq!(runtime.process_signals(vec![signal(0.4)]).await.len(), 0);
        assert!(runtime
            .snapshot()
            .audit
            .iter()
            .any(|event| event.event_type == "signal_skipped"));
    }
}

#[derive(Debug, Clone)]
struct PendingOAuth {
    state: String,
    verifier: String,
    client_id: String,
    redirect_uri: String,
    created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OAuthBegin {
    pub authorization_url: String,
    pub state: String,
    pub redirect_uri: String,
    #[serde(with = "wwv_core::serde_millis::datetime")]
    pub expires_at: DateTime<Utc>,
}

const ROBINHOOD_REGISTER_URL: &str = "https://agent.robinhood.com/oauth/trading/register";
const ROBINHOOD_AUTHORIZE_URL: &str = "https://robinhood.com/oauth";
const ROBINHOOD_TOKEN_URL: &str = "https://api.robinhood.com/oauth2/token/";
const ROBINHOOD_SCOPE: &str = "internal";
const REFRESH_SKEW_SEC: i64 = 3600;

fn parse_number(value: Option<&Value>) -> Option<f64> {
    value
        .and_then(|value| {
            value
                .as_str()
                .map(str::to_owned)
                .or_else(|| value.as_f64().map(|v| v.to_string()))
        })
        .and_then(|value| value.parse::<f64>().ok())
}

fn data_object(value: &Value) -> &Value {
    value.get("data").unwrap_or(value)
}

fn object_array<'a>(value: &'a Value, name: &str) -> Vec<&'a Value> {
    data_object(value)
        .get(name)
        .and_then(Value::as_array)
        .map(|items| items.iter().filter(|item| item.is_object()).collect())
        .unwrap_or_default()
}

impl BrokerRuntime {
    pub async fn attach_store(&self, store: PgBrokerStore) {
        let orders = store.load_recent_orders(100).await.unwrap_or_default();
        let audit = store.load_recent_audit(200).await.unwrap_or_default();
        if !orders.is_empty() || !audit.is_empty() {
            let mut state = self.state.write().expect("broker state poisoned");
            state.orders = orders;
            state.audit = audit;
            let today = Utc::now().date_naive();
            state.daily_premium_usd = state
                .orders
                .iter()
                .filter(|order| order.created_at.date_naive() == today)
                .map(|order| order.estimated_premium_usd)
                .sum();
            state.open_positions = state
                .orders
                .iter()
                .filter(|order| {
                    matches!(
                        order.status.as_str(),
                        "paper_accepted" | "queued" | "confirmed" | "partially_filled" | "filled"
                    )
                })
                .count();
            state.updated_at = Some(Utc::now());
        }
        match store.load_credential("robinhood").await {
            Ok(Some(credential)) => {
                *self.credential.write().expect("broker credential poisoned") = Some(credential);
                if self.config().mode == TradingMode::Robinhood {
                    let mut state = self.state.write().expect("broker state poisoned");
                    state.connection_status = "connected".into();
                    state.updated_at = Some(Utc::now());
                }
            }
            Ok(None) => {}
            Err(error) => self.set_error(error),
        }
        *self.store.write().expect("broker store poisoned") = Some(store);
    }

    pub fn robinhood_connected(&self) -> bool {
        self.credential
            .read()
            .expect("broker credential poisoned")
            .is_some()
    }

    pub async fn begin_robinhood_oauth(&self, redirect_uri: String) -> Result<OAuthBegin, String> {
        let mut state_bytes = [0u8; 24];
        let mut verifier_bytes = [0u8; 48];
        rand::rng().fill_bytes(&mut state_bytes);
        rand::rng().fill_bytes(&mut verifier_bytes);
        let state = URL_SAFE_NO_PAD.encode(state_bytes);
        let verifier = URL_SAFE_NO_PAD.encode(verifier_bytes);
        let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
        let registration = self
            .http
            .post(ROBINHOOD_REGISTER_URL)
            .json(&json!({
                "client_name":"WorldWideView Rust",
                "redirect_uris":[redirect_uri],
                "grant_types":["authorization_code","refresh_token"],
                "response_types":["code"],
                "token_endpoint_auth_method":"none",
                "application_type":"web",
                "scope":ROBINHOOD_SCOPE
            }))
            .send()
            .await
            .map_err(|error| format!("client registration failed: {error}"))?;
        if !registration.status().is_success() {
            return Err(format!(
                "client registration failed: HTTP {}",
                registration.status()
            ));
        }
        let registration: Value = registration
            .json()
            .await
            .map_err(|error| format!("client registration decode failed: {error}"))?;
        let client_id = registration
            .get("client_id")
            .and_then(Value::as_str)
            .ok_or_else(|| "client registration returned no client_id".to_owned())?
            .to_owned();
        let authorization_url = format!(
            "{}?response_type=code&client_id={}&redirect_uri={}&scope={}&state={}&code_challenge={}&code_challenge_method=S256",
            ROBINHOOD_AUTHORIZE_URL,
            urlencoding(&client_id),
            urlencoding(&redirect_uri),
            urlencoding(ROBINHOOD_SCOPE),
            urlencoding(&state),
            urlencoding(&challenge)
        );
        let expires_at = Utc::now() + chrono::Duration::minutes(10);
        *self.pending_oauth.write().expect("broker oauth poisoned") = Some(PendingOAuth {
            state: state.clone(),
            verifier,
            client_id,
            redirect_uri: redirect_uri.clone(),
            created_at: Utc::now(),
        });
        Ok(OAuthBegin {
            authorization_url,
            state,
            redirect_uri,
            expires_at,
        })
    }

    pub async fn complete_robinhood_oauth(
        &self,
        code: &str,
        state_value: &str,
    ) -> Result<(), String> {
        let pending = self
            .pending_oauth
            .write()
            .expect("broker oauth poisoned")
            .take()
            .ok_or_else(|| "no pending Robinhood sign-in".to_owned())?;
        if pending.state != state_value {
            return Err("OAuth state mismatch".into());
        }
        if Utc::now() - pending.created_at > chrono::Duration::minutes(10) {
            return Err("OAuth sign-in expired".into());
        }
        let body = self
            .token_grant(&[
                ("grant_type", "authorization_code"),
                ("code", code),
                ("redirect_uri", &pending.redirect_uri),
                ("client_id", &pending.client_id),
                ("code_verifier", &pending.verifier),
            ])
            .await?;
        let credential = credential_from(&pending.client_id, &body)?;
        self.save_credential(credential).await?;
        self.audit(
            "broker_connected",
            "Robinhood agentic account connected through official MCP OAuth",
            None,
            None,
            json!({"broker":"robinhood"}),
        );
        let mut state = self.state.write().expect("broker state poisoned");
        state.connection_status = "connected".into();
        state.mode = TradingMode::Robinhood;
        state.autonomy_enabled = true;
        state.last_error = None;
        state.updated_at = Some(Utc::now());
        drop(state);
        let mut config = self.config.write().expect("broker config poisoned");
        config.mode = TradingMode::Robinhood;
        config.autonomy_enabled = true;
        Ok(())
    }

    async fn token_grant(&self, form: &[(&str, &str)]) -> Result<Value, String> {
        let response = self
            .http
            .post(ROBINHOOD_TOKEN_URL)
            .form(form)
            .header(reqwest::header::ACCEPT, "application/json")
            .send()
            .await
            .map_err(|error| format!("token grant transport failed: {error}"))?;
        if !response.status().is_success() {
            return Err(format!("token grant failed: HTTP {}", response.status()));
        }
        response
            .json()
            .await
            .map_err(|error| format!("token grant decode failed: {error}"))
    }

    async fn save_credential(&self, credential: RobinhoodCredential) -> Result<(), String> {
        let store = self.store.read().expect("broker store poisoned").clone();
        if let Some(store) = store {
            store.save_credential("robinhood", &credential).await?;
        }
        *self.credential.write().expect("broker credential poisoned") = Some(credential);
        Ok(())
    }

    pub async fn disconnect_robinhood(&self) -> Result<(), String> {
        let store = self.store.read().expect("broker store poisoned").clone();
        if let Some(store) = store {
            store.delete_credential("robinhood").await?;
        }
        *self.credential.write().expect("broker credential poisoned") = None;
        let mut state = self.state.write().expect("broker state poisoned");
        state.connection_status = "not_connected".into();
        state.mode = TradingMode::Paper;
        state.autonomy_enabled = true;
        state.account_number_masked = None;
        state.buying_power = None;
        state.updated_at = Some(Utc::now());
        drop(state);
        let mut config = self.config.write().expect("broker config poisoned");
        config.mode = TradingMode::Paper;
        config.autonomy_enabled = true;
        Ok(())
    }

    pub async fn fresh_robinhood_access_token(&self) -> Result<String, String> {
        let _guard = self.token_lock.lock().await;
        let credential = self
            .credential
            .read()
            .expect("broker credential poisoned")
            .clone()
            .ok_or_else(|| "Robinhood is not connected".to_owned())?;
        let now = Utc::now().timestamp();
        if credential.expires_at - now > REFRESH_SKEW_SEC {
            return Ok(credential.access_token);
        }
        let body = self
            .token_grant(&[
                ("grant_type", "refresh_token"),
                ("refresh_token", &credential.refresh_token),
                ("client_id", &credential.client_id),
            ])
            .await?;
        let next = credential_from(&credential.client_id, &body)?;
        let token = next.access_token.clone();
        self.save_credential(next).await?;
        Ok(token)
    }

    async fn mcp_call(&self, name: &str, arguments: Value) -> Result<Value, String> {
        let token = self.fresh_robinhood_access_token().await?;
        let mut mcp = self.mcp.lock().await;
        mcp.call_tool(&self.http, &token, name, arguments).await
    }

    async fn execute_robinhood(
        &self,
        signal: &TradeSignal,
        option_type: &str,
        config: &ExecutionConfig,
    ) -> Option<BrokerOrderRecord> {
        match self
            .execute_robinhood_inner(signal, option_type, config)
            .await
        {
            Ok(order) => {
                self.record_order(order.clone());
                Some(order)
            }
            Err(error) => {
                self.audit(
                    "order_rejected",
                    "Robinhood autonomous order was not placed",
                    Some(signal.id.clone()),
                    None,
                    json!({"error":error}),
                );
                self.set_error(error.clone());
                None
            }
        }
    }

    async fn execute_robinhood_inner(
        &self,
        signal: &TradeSignal,
        option_type: &str,
        config: &ExecutionConfig,
    ) -> Result<BrokerOrderRecord, String> {
        if !self.robinhood_connected() {
            return Err("Robinhood is not connected; complete official MCP OAuth first".into());
        }
        let accounts = self.mcp_call("get_accounts", json!({})).await?;
        let account = object_array(&accounts, "accounts")
            .into_iter()
            .find(|account| {
                account
                    .get("agentic_allowed")
                    .and_then(Value::as_bool)
                    .unwrap_or(false)
                    && account
                        .get("state")
                        .and_then(Value::as_str)
                        .map(|state| state == "active")
                        .unwrap_or(true)
                    && !account
                        .get("deactivated")
                        .and_then(Value::as_bool)
                        .unwrap_or(false)
                    && matches!(
                        account.get("option_level").and_then(Value::as_str),
                        Some("option_level_2") | Some("option_level_3")
                    )
            })
            .cloned()
            .ok_or_else(|| {
                "no active Robinhood agentic account allows this credential".to_owned()
            })?;
        let account_number = account
            .get("account_number")
            .and_then(Value::as_str)
            .ok_or_else(|| "agentic account response missing account_number".to_owned())?
            .to_owned();
        let portfolio = self
            .mcp_call("get_portfolio", json!({"account_number":account_number}))
            .await?;
        let portfolio_data = data_object(&portfolio);
        let buying_power = portfolio_data
            .get("buying_power")
            .and_then(|value| value.get("buying_power"))
            .and_then(Value::as_str)
            .and_then(|value| value.parse::<f64>().ok())
            .or_else(|| parse_number(portfolio_data.get("buying_power")))
            .unwrap_or(0.0);
        let positions = self
            .mcp_call(
                "get_option_positions",
                json!({"account_number":account_number,"nonzero":true}),
            )
            .await
            .unwrap_or_else(|_| json!({}));
        let open_positions = object_array(&positions, "positions").len();
        {
            let mut state = self.state.write().expect("broker state poisoned");
            state.account_number_masked = Some(mask_account(&account_number));
            state.buying_power = Some(buying_power);
            state.open_positions = open_positions;
            state.updated_at = Some(Utc::now());
        }
        if open_positions >= config.max_open_positions as usize {
            return Err(format!("open-position limit reached: {open_positions}"));
        }
        if buying_power <= 0.0 {
            return Err("agentic account has no positive buying power".into());
        }

        let chains = self
            .mcp_call(
                "get_option_chains",
                json!({"underlying_symbol":signal.underlying}),
            )
            .await?;
        let chain = object_array(&chains, "chains")
            .into_iter()
            .find(|chain| {
                chain
                    .get("can_open_position")
                    .and_then(Value::as_bool)
                    .unwrap_or(true)
            })
            .cloned()
            .ok_or_else(|| format!("no openable option chain for {}", signal.underlying))?;
        let chain_id = chain
            .get("id")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        let chain_symbol = chain
            .get("symbol")
            .and_then(Value::as_str)
            .unwrap_or(&signal.underlying)
            .to_owned();
        let underlying_type = chain
            .get("underlying_type")
            .and_then(Value::as_str)
            .map(str::to_owned)
            .unwrap_or_else(|| {
                if chain
                    .get("underlying_instruments")
                    .and_then(Value::as_array)
                    .map(|items| items.is_empty())
                    .unwrap_or(false)
                {
                    "index".into()
                } else {
                    "equity".into()
                }
            });
        let expiration_dates = chain
            .get("expiration_dates")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let target_days =
            ((config.min_days_to_expiration + config.max_days_to_expiration) / 2) as i64;
        let expiration = expiration_dates
            .iter()
            .filter_map(|value| value.as_str())
            .filter_map(|date| {
                chrono::NaiveDate::parse_from_str(date, "%Y-%m-%d")
                    .ok()
                    .map(|parsed| {
                        let days = (parsed - Utc::now().date_naive()).num_days();
                        (date.to_owned(), days)
                    })
            })
            .filter(|(_, days)| {
                *days >= config.min_days_to_expiration as i64
                    && *days <= config.max_days_to_expiration as i64
            })
            .min_by_key(|(_, days)| (days - target_days).abs())
            .map(|(date, _)| date)
            .ok_or_else(|| {
                format!(
                    "no expiration in {}-{} DTE range",
                    config.min_days_to_expiration, config.max_days_to_expiration
                )
            })?;

        let instruments = self
            .mcp_call(
                "get_option_instruments",
                if chain_id.is_empty() {
                    json!({
                        "chain_symbol":chain_symbol,
                        "expiration_dates":expiration,
                        "type":option_type,
                        "state":"active",
                        "tradability":"tradable"
                    })
                } else {
                    json!({
                        "chain_id":chain_id,
                        "expiration_dates":expiration,
                        "type":option_type,
                        "state":"active",
                        "tradability":"tradable"
                    })
                },
            )
            .await?;
        let underlying_price = signal.underlying_price.unwrap_or(100.0).max(1.0);
        let target_strike = if option_type == "call" {
            underlying_price * 1.03
        } else {
            underlying_price * 0.97
        };
        let mut candidates = object_array(&instruments, "instruments")
            .into_iter()
            .filter(|item| item.get("tradability").and_then(Value::as_str) == Some("tradable"))
            .filter_map(|item| {
                let id = item.get("id").and_then(Value::as_str)?.to_owned();
                let strike = parse_number(item.get("strike_price"))?;
                let multiplier = parse_number(item.get("trade_value_multiplier"))
                    .unwrap_or(100.0)
                    .max(1.0);
                Some((id, strike, multiplier, item.clone()))
            })
            .collect::<Vec<_>>();
        candidates.sort_by(|a, b| {
            (a.1 - target_strike)
                .abs()
                .partial_cmp(&(b.1 - target_strike).abs())
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        candidates.truncate(12);
        if candidates.is_empty() {
            return Err(format!(
                "no tradable {option_type} contracts at selected expiration"
            ));
        }
        let ids = candidates
            .iter()
            .map(|(id, _, _, _)| id.clone())
            .collect::<Vec<_>>();
        let quotes = self
            .mcp_call("get_option_quotes", json!({"instrument_ids":ids}))
            .await?;
        let mut best: Option<(String, f64, f64, f64, u64, Value)> = None;
        for quote_item in object_array(&quotes, "results") {
            let quote = quote_item.get("quote").unwrap_or(quote_item);
            let instrument_id = quote
                .get("instrument_id")
                .and_then(Value::as_str)
                .unwrap_or("");
            let Some((id, strike, multiplier, instrument)) =
                candidates.iter().find(|(id, _, _, _)| id == instrument_id)
            else {
                continue;
            };
            let ask = parse_number(quote.get("ask_price")).unwrap_or(0.0);
            let bid = parse_number(quote.get("bid_price")).unwrap_or(0.0);
            let open_interest = quote
                .get("open_interest")
                .and_then(Value::as_u64)
                .or_else(|| parse_number(quote.get("open_interest")).map(|value| value as u64))
                .unwrap_or(0);
            if ask <= 0.0 || bid < 0.0 {
                continue;
            }
            let spread_percent = if ask > 0.0 {
                ((ask - bid) / ask) * 100.0
            } else {
                100.0
            };
            if spread_percent > config.max_spread_percent
                || open_interest < config.min_open_interest
            {
                continue;
            }
            let fill_price = parse_number(quote.get("high_fill_rate_buy_price"))
                .unwrap_or(ask)
                .max(ask.min(fill_tick_round(ask)));
            let contract_cost = fill_price * multiplier;
            if contract_cost <= 0.0 || contract_cost > config.max_premium_usd {
                continue;
            }
            let rank = (strike - target_strike).abs() + spread_percent / 100.0;
            let candidate = (
                id.clone(),
                fill_price,
                contract_cost,
                rank,
                open_interest,
                instrument.clone(),
            );
            if best
                .as_ref()
                .map(|(_, _, _, old_rank, _, _)| rank < *old_rank)
                .unwrap_or(true)
            {
                best = Some(candidate);
            }
        }
        let Some((instrument_id, fill_price, contract_cost, _, _, instrument)) = best else {
            return Err(
                "no liquid contract passed spread/open-interest/premium risk controls".into(),
            );
        };
        let multiplier = parse_number(instrument.get("trade_value_multiplier")).unwrap_or(100.0);
        let quantity = (config.max_premium_usd / contract_cost)
            .floor()
            .min(config.max_contracts_per_signal as f64)
            .max(0.0) as u32;
        if quantity == 0 {
            return Err("contract cost exceeds per-trade premium limit".into());
        }
        let estimated_premium = fill_price * multiplier * quantity as f64;
        if estimated_premium > buying_power.min(config.max_premium_usd).max(0.0) {
            return Err(format!(
                "estimated premium {estimated_premium:.2} exceeds capped buying power"
            ));
        }
        if estimated_premium + self.snapshot().daily_premium_usd > config.max_daily_premium_usd {
            return Err("daily premium risk cap reached".into());
        }
        let expiration_value = instrument
            .get("expiration_date")
            .and_then(Value::as_str)
            .unwrap_or("");
        let strike_value = instrument
            .get("strike_price")
            .and_then(Value::as_str)
            .unwrap_or("");
        let ref_id = Uuid::new_v4().to_string();
        let order_payload = json!({
            "account_number":account_number,
            "legs":[{"option_id":instrument_id,"side":"buy","position_effect":"open","ratio_quantity":1}],
            "type":"limit",
            "quantity":quantity.to_string(),
            "price":format!("{fill_price:.2}"),
            "time_in_force":"gfd",
            "market_hours":"regular_hours",
            "chain_symbol":chain_symbol,
            "underlying_type":underlying_type
        });
        let review = self
            .mcp_call("review_option_order", order_payload.clone())
            .await?;
        let review_data = data_object(&review);
        let checks = review_data
            .get("order_checks")
            .or_else(|| review_data.get("checks"))
            .cloned()
            .unwrap_or_else(|| json!({}));
        let checks_nonempty = match &checks {
            Value::Object(map) => !map.is_empty(),
            Value::Array(items) => !items.is_empty(),
            Value::Null => false,
            _ => true,
        };
        if checks_nonempty {
            return Err(format!(
                "review_option_order returned order checks: {}",
                serde_json::to_string(&checks).unwrap_or_default()
            ));
        }
        let mut place_payload = order_payload.clone();
        place_payload
            .as_object_mut()
            .expect("order object")
            .insert("ref_id".into(), json!(ref_id));
        place_payload
            .as_object_mut()
            .expect("order object")
            .remove("chain_symbol");
        place_payload
            .as_object_mut()
            .expect("order object")
            .remove("underlying_type");
        let placed = self.mcp_call("place_option_order", place_payload).await?;
        let order_object = data_object(&placed)
            .get("order")
            .cloned()
            .unwrap_or_else(|| data_object(&placed).clone());
        let status = order_object
            .get("state")
            .and_then(Value::as_str)
            .unwrap_or("submitted")
            .to_owned();
        let now = Utc::now();
        Ok(BrokerOrderRecord {
            id: order_object
                .get("id")
                .and_then(Value::as_str)
                .unwrap_or(&ref_id)
                .to_owned(),
            ref_id,
            signal_id: signal.id.clone(),
            broker: "robinhood".into(),
            underlying: signal.underlying.clone(),
            option_type: option_type.into(),
            strategy: signal.strategy.clone(),
            quantity,
            limit_price: Some(fill_price),
            estimated_premium_usd: estimated_premium,
            status,
            mode: TradingMode::Robinhood,
            thesis: signal.thesis.clone(),
            request: json!({
                "signalConfidence":signal.confidence,
                "signalScore":signal.score,
                "contract":{"instrumentId":instrument_id,"expiration":expiration_value,"strike":strike_value,"type":option_type},
                "order":order_payload,
                "marketConfirmation":signal.market_confirmation
            }),
            response: json!({"review":review,"placed":placed}),
            error: None,
            created_at: now,
            updated_at: now,
        })
    }
}

fn credential_from(client_id: &str, body: &Value) -> Result<RobinhoodCredential, String> {
    let access_token = body
        .get("access_token")
        .and_then(Value::as_str)
        .ok_or_else(|| "token response missing access_token".to_owned())?
        .to_owned();
    let refresh_token = body
        .get("refresh_token")
        .and_then(Value::as_str)
        .ok_or_else(|| "token response missing refresh_token".to_owned())?
        .to_owned();
    let expires_in = body.get("expires_in").and_then(Value::as_i64).unwrap_or(0);
    Ok(RobinhoodCredential {
        client_id: client_id.into(),
        access_token,
        refresh_token,
        expires_at: Utc::now().timestamp() + expires_in,
    })
}

fn urlencoding(value: &str) -> String {
    value
        .bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (byte as char).to_string()
            }
            _ => format!("%{byte:02X}"),
        })
        .collect()
}

fn mask_account(account: &str) -> String {
    let suffix = account
        .chars()
        .rev()
        .take(4)
        .collect::<String>()
        .chars()
        .rev()
        .collect::<String>();
    format!("••••{suffix}")
}

fn fill_tick_round(value: f64) -> f64 {
    (value * 100.0).ceil() / 100.0
}

impl BrokerRuntime {
    fn persist_order(&self, order: BrokerOrderRecord) {
        let store = self.store.read().expect("broker store poisoned").clone();
        if let Some(store) = store {
            tokio::spawn(async move {
                if let Err(error) = store.save_order(order).await {
                    tracing::warn!("broker order persistence failed: {error}");
                }
            });
        }
    }

    fn persist_audit(&self, event: BrokerAuditEvent) {
        let store = self.store.read().expect("broker store poisoned").clone();
        if let Some(store) = store {
            tokio::spawn(async move {
                if let Err(error) = store.save_audit(event).await {
                    tracing::warn!("broker audit persistence failed: {error}");
                }
            });
        }
    }
}
