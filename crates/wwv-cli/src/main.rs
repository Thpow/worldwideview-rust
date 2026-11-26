use clap::{Parser, Subcommand};
use wwv_ingest::{EntitySource, IssPositionSource, UsgsEarthquakeSource};

#[derive(Parser)]
#[command(name = "wwv", about = "WorldWideView Rust operations CLI")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Validate a plugin manifest JSON file.
    ValidateManifest { path: String },
    /// Fetch one snapshot from a built-in public source.
    Fetch { source: BuiltinSource },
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
        Commands::ValidateManifest { path } => {
            let raw = std::fs::read_to_string(path)?;
            let manifest: wwv_core::PluginManifest = serde_json::from_str(&raw)?;
            manifest.validate()?;
            println!("valid");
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
