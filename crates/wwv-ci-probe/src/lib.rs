//! Rust translation of upstream `packages/wwv-ci-probe`.
//!
//! Probe functions asserting plugin/seeder integration health for the
//! WorldWideView ecosystem (upstream ADR-0002, WS payload contract, Redis
//! snapshots — see docs/upstream/).
//! The `wwv-probe` binary in `main.rs` wraps these with the upstream CLI
//! contract and exit codes.

pub mod id_contract;
pub mod payload_shape;
pub mod seeder;
pub mod ws;

pub use id_contract::probe_id_contract;
pub use seeder::probe_seeder;
pub use ws::probe_ws;
