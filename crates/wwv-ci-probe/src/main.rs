//! Rust translation of upstream `packages/wwv-ci-probe`.
//!
//! `wwv-probe` — CI probe asserting plugin/seeder integration health for the
//! WorldWideView ecosystem (upstream ADR-0002, WS payload contract, Redis
//! snapshots — see docs/upstream/).
//!
//! Exit codes:
//! - `0` — assertion passed within the timeout
//! - `1` — assertion failed (timeout exceeded, invalid payload shape, or contract violation)
//! - `2` — fatal probe error (unhandled exception)

use clap::{Parser, Subcommand};
use wwv_ci_probe::{probe_id_contract, probe_seeder, probe_ws};

#[derive(Parser)]
#[command(
    name = "wwv-probe",
    about = "WorldWideView CI probe — asserts plugin/seeder integration health",
    version
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Wait for Redis key data:<name>:live to be populated and validate payload shape
    Seeder {
        /// Canonical plugin id (kebab-case)
        name: String,
        /// Redis URL
        #[arg(long, default_value = "redis://localhost:6379")]
        redis: String,
        /// Timeout in milliseconds
        #[arg(long, default_value_t = 60000)]
        timeout: u64,
    },
    /// Connect to engine /stream and wait for a data payload for the given pluginId
    Ws {
        /// Canonical plugin id (kebab-case)
        name: String,
        /// WebSocket URL (defaults to WWV_ENGINE_URL, then local engine)
        #[arg(long)]
        url: Option<String>,
        /// Timeout in milliseconds
        #[arg(long, default_value_t = 30000)]
        timeout: u64,
    },
    /// Verify seeder dist exports a kebab-case name matching the expected plugin id (upstream ADR-0002)
    IdContract {
        /// Path to compiled seeder dist/index.mjs
        seeder_dist: String,
        /// Expected plugin id (if omitted, only validates kebab-case)
        #[arg(long)]
        expect: Option<String>,
    },
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();
    let result = match cli.command {
        Commands::Seeder {
            name,
            redis,
            timeout,
        } => probe_seeder(&name, &redis, timeout).await,
        Commands::Ws { name, url, timeout } => {
            let url = url.unwrap_or_else(|| {
                std::env::var("WWV_ENGINE_URL")
                    .unwrap_or_else(|_| "ws://localhost:5000/stream".into())
            });
            probe_ws(&name, &url, timeout).await
        }
        Commands::IdContract {
            seeder_dist,
            expect,
        } => Ok(probe_id_contract(&seeder_dist, expect.as_deref())),
    };

    match result {
        Ok(ok) => std::process::exit(if ok { 0 } else { 1 }),
        Err(err) => {
            eprintln!("[wwv-probe] fatal: {err}");
            std::process::exit(2);
        }
    }
}
