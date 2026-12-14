#![forbid(unsafe_code)]

mod aemo;
mod bitfinex;
mod bitget;
mod bitstamp;
mod bls;
mod caiso;
pub mod cboe;
mod cboe_volatility;
mod cftc;
mod clinicaltrials;
mod coinbase;
mod coingecko;
mod crypto_sentiment;
mod dol_claims;
mod dwell;
mod ecb_sdw;
mod edgeornot;
mod eia_weekly;
mod elexon;
mod energy;
mod ercot;
pub mod external;
mod faa;
mod federal_register;
mod finra;
mod forexfactory;
pub mod fred;
pub mod gateio;
mod gdelt;
mod hormuz;
mod htx;
mod ieso;
mod isone;
pub mod iss;
mod kalshi;
mod kucoin;
mod maritime_chokepoint;
mod market_microstructure;
pub mod metno_weather;
mod mexc;
pub mod miso;
mod miso_ace;
mod miso_ancillary;
mod miso_constraints;
mod miso_generation;
mod miso_interchange;
mod miso_load;
mod miso_outages;
mod miso_regional_transfer;
mod miso_renewables;
mod miso_reserve_margin;
mod nasdaq;
mod ndbc_realtime;
pub mod news;
mod news_geo;
mod noaa_coops;
mod nyfed;
mod nyiso;
mod openfda_enforcement;
mod openfda_regulatory;
mod openmeteo;
mod polymarket;
pub mod quarantine;
pub mod scheduler;
mod sec_company;
mod sec_edgar;
mod sec_ftd;
mod space_weather;
mod spdr_holdings;
mod spp;
pub mod support;
pub mod synthetic;
mod tradingview_calendar;
pub mod treasury;
mod treasury_fiscal;
pub mod usgs;
mod worldbank;
pub mod xml_feeds;
pub mod yahoo;

use async_trait::async_trait;
use wwv_core::{GeoEntity, PluginManifest};

pub use external::{
    external_source_roots, load_external_sources, load_source_package, register_external_sources,
    ExternalRegistrationReport, ExternalSource,
};
pub use iss::IssPositionSource;
pub use quarantine::{quarantine_payload, RowQuarantine};
pub use scheduler::{spawn_source_polling, IngestScheduler, SourceRegistration};
pub use support::HttpSource;
pub use synthetic::SyntheticLoadSource;
pub use usgs::UsgsEarthquakeSource;

#[derive(Debug, thiserror::Error)]
pub enum IngestError {
    #[error("HTTP request failed: {0}")]
    Http(#[from] reqwest::Error),
    #[error("HTTP request failed: {message}")]
    HttpRedacted {
        status: Option<reqwest::StatusCode>,
        message: String,
    },
    #[error("source payload malformed: {0}")]
    Malformed(String),
}

impl IngestError {
    /// Status code carried by HTTP failures, if any. Present on both the raw
    /// and redacted variants so callers can make status-based decisions
    /// without inspecting error text.
    pub fn http_status(&self) -> Option<reqwest::StatusCode> {
        match self {
            IngestError::Http(error) => error.status(),
            IngestError::HttpRedacted { status, .. } => *status,
            _ => None,
        }
    }
}

impl IngestError {
    /// Machine-readable error classification for seeder-health surfaces —
    /// error text alone made 429s indistinguishable from malformed payloads
    /// in the 2026-12-04 ingestion audit.
    pub fn kind(&self) -> &'static str {
        match self {
            IngestError::Http(error) => classify_http(error.status(), error.is_timeout()),
            IngestError::HttpRedacted { status, .. } => classify_http(*status, false),
            IngestError::Malformed(_) => "malformed-payload",
        }
    }
}

fn classify_http(status: Option<reqwest::StatusCode>, timeout: bool) -> &'static str {
    if timeout {
        return "timeout";
    }
    match status.map(|value| value.as_u16()) {
        Some(429) => "rate-limited",
        Some(403) => "forbidden",
        Some(404) => "not-found",
        Some(400) => "bad-request",
        Some(401) => "unauthorized",
        Some(code) if code >= 500 => "upstream-server-error",
        Some(_) => "http-error",
        None => "transport-error",
    }
}

#[async_trait]
pub trait EntitySource: Send + Sync {
    fn manifest(&self) -> &PluginManifest;
    async fn fetch_entities(&self) -> Result<Vec<GeoEntity>, IngestError>;

    fn layer_id(&self) -> &str {
        &self.manifest().id
    }
}
