#![forbid(unsafe_code)]

mod cli_config;
mod commands;

use clap::{Parser, Subcommand};
use std::path::PathBuf;
use wwv_ingest::{
    load_external_sources, load_source_package, EntitySource, IssPositionSource,
    UsgsEarthquakeSource,
};

#[derive(Parser)]
#[command(name = "wwv", about = "WorldWideView Rust operations CLI")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Scaffold a new WorldWideView plugin (flags skip the matching prompt;
    /// omit them for interactive mode)
    Create(commands::create::CreateArgs),
    /// Publish the plugin to NPM and notify the WWV Marketplace
    Publish(commands::publish::PublishArgs),
    /// Manage WWV CLI configuration
    Config(commands::config::ConfigArgs),
    /// Build local plugins from local-plugins/ and hydrate web/plugins-local/
    Sync(commands::sync::SyncArgs),
    /// Watch local-plugins/ and re-run the sync pipeline on changes
    Watch(commands::watch::WatchArgs),
    /// Write the shared vite.config.ts into packages/wwv-plugin-* core plugins
    Extract(commands::extract::ExtractArgs),
    /// Validate a plugin manifest JSON file.
    ValidateManifest { path: String },
    /// Fetch one snapshot from a built-in public source.
    Fetch { source: BuiltinSource },
    /// Validate and count loadable source packages under a root directory.
    ValidateSourceCatalog { root: PathBuf },
    /// Fetch one snapshot from a repo-style source package manifest.
    FetchPackage { path: PathBuf },
}

#[derive(Clone, clap::ValueEnum)]
enum BuiltinSource {
    Earthquakes,
    Iss,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();
    match cli.command {
        Commands::Create(args) => commands::create::run(args),
        Commands::Publish(args) => commands::publish::run(args),
        Commands::Config(args) => commands::config::run(args),
        Commands::Sync(args) => commands::sync::run(args),
        Commands::Watch(args) => commands::watch::run(args),
        Commands::Extract(args) => commands::extract::run(args),
        Commands::ValidateManifest { path } => {
            let raw = std::fs::read_to_string(path)?;
            let manifest: wwv_core::PluginManifest = serde_json::from_str(&raw)?;
            manifest.validate()?;
            println!("valid");
        }
        Commands::ValidateSourceCatalog { root } => {
            let loaded = load_external_sources(&root);
            println!("{}", serde_json::json!({"loadableSources": loaded.len()}));
        }
        Commands::FetchPackage { path } => {
            let package = load_source_package(&path).map_err(std::io::Error::other)?;
            let entities = package.source.fetch_entities().await?;
            println!("{}", serde_json::to_string_pretty(&entities)?);
        }
        Commands::Fetch { source } => {
            let entities = match source {
                BuiltinSource::Earthquakes => {
                    UsgsEarthquakeSource::new(wwv_ingest::usgs::DEFAULT_USGS_URL)
                        .fetch_entities()
                        .await?
                }
                BuiltinSource::Iss => {
                    IssPositionSource::new(wwv_ingest::iss::DEFAULT_ISS_URL)
                        .fetch_entities()
                        .await?
                }
            };
            println!("{}", serde_json::to_string_pretty(&entities)?);
        }
    }
    Ok(())
}
