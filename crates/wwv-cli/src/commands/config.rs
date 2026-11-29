//! Rust translation of upstream `packages/wwv-cli/src/commands/config.ts`.
//! Manages WWV CLI configuration persisted in `~/.wwvrc`.

use crate::cli_config::{save_config, WwvConfig};
use clap::Args;

#[derive(Args)]
pub struct ConfigArgs {
    /// Action to perform (e.g., set)
    pub action: String,
    /// Config key (e.g., org)
    pub key: String,
    /// Config value (e.g., your-username)
    pub value: String,
}

pub fn run(args: ConfigArgs) {
    if args.action != "set" {
        eprintln!("[wwv-cli] Unknown config action: {}", args.action);
        std::process::exit(1);
    }

    if args.key == "org" {
        let _ = save_config(WwvConfig {
            org: Some(args.value.clone()),
        });
        println!(
            "[wwv-cli] Successfully set default organization to @{}",
            args.value
        );
    } else {
        eprintln!(
            "[wwv-cli] Unknown config key: {}. Valid keys: org",
            args.key
        );
        std::process::exit(1);
    }
}
