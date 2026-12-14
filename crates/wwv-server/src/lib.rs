#![forbid(unsafe_code)]

pub mod agent_routes;
pub mod ai;
pub mod ai_routes;
pub mod alert_eval;
pub mod alert_routes;
pub mod auth_routes;
pub mod camera_proxy_routes;
pub mod camera_routes;
pub mod cross_service;
pub mod dev_routes;
pub mod execution_routes;
pub mod feedback_routes;
pub mod ingest_slo;
pub mod instance_routes;
pub mod marketplace_routes;
pub mod mcp_routes;
pub mod proxy;
pub mod public_data_routes;
pub mod rate_limit;
pub mod routes;
pub mod safe_fetch;
pub mod service_routes;
pub mod setup_routes;
pub mod state;
pub mod system_routes;
pub mod tier_routes;
pub mod user_routes;
mod ws;

pub use routes::{resolve_server_edition, router};
pub use state::AppState;

#[cfg(test)]
// Serializes tests that mutate or read process env (e.g. BETTER_AUTH_SECRET)
// so a set_var in one test cannot race a read in another running in parallel.
pub(crate) static TEST_ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
