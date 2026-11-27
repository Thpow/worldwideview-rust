use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, RwLock};
use uuid::Uuid;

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
    pub created_at: DateTime<Utc>,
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
            TradingMode::Robinhood => {
                self.audit(
                    "broker_unavailable",
                    "Robinhood MCP execution connector is not connected yet",
                    Some(signal.id.clone()),
                    None,
                    serde_json::json!({}),
                );
                self.set_error("Robinhood MCP execution connector is not connected yet".into());
                None
            }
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
        state.open_positions < config.max_open_positions as usize
            && state.daily_premium_usd + estimated_premium <= config.max_daily_premium_usd
    }

    fn record_order(&self, order: BrokerOrderRecord) {
        let mut state = self.state.write().expect("broker state poisoned");
        state.daily_premium_usd += order.estimated_premium_usd;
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
        state.orders.insert(0, order);
        state.orders.truncate(100);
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
        push_audit(
            &mut state, event_type, message, signal_id, order_id, details,
        );
        state.updated_at = Some(Utc::now());
    }
}

fn push_audit(
    state: &mut BrokerExecutionState,
    event_type: &str,
    message: &str,
    signal_id: Option<String>,
    order_id: Option<String>,
    details: serde_json::Value,
) {
    state.audit.insert(
        0,
        BrokerAuditEvent {
            id: Uuid::new_v4().to_string(),
            event_type: event_type.into(),
            message: message.into(),
            signal_id,
            order_id,
            details,
            created_at: Utc::now(),
        },
    );
    state.audit.truncate(200);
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
