pub mod agent_routes;
pub mod alert_routes;
pub mod auth_routes;
pub mod camera_routes;
pub mod dev_routes;
pub mod feedback_routes;
pub mod marketplace_routes;
pub mod mcp_routes;
pub mod proxy;
pub mod public_data_routes;
pub mod routes;
pub mod state;
pub mod system_routes;
pub mod user_routes;
mod ws;

pub use routes::router;
pub use state::AppState;
