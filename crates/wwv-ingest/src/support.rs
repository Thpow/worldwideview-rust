use crate::{EntitySource, IngestError, RowQuarantine};
use async_trait::async_trait;
use chrono::{DateTime, Datelike, NaiveDate, NaiveDateTime, TimeZone, Utc};
use chrono_tz::America::New_York;
use chrono_tz::Europe::London;
use serde_json::{json, Map, Value};
use std::borrow::Cow;
use std::sync::{Arc, OnceLock};
use wwv_core::{
    DataSourceConfig, GeoEntity, PluginCategory, PluginFormat, PluginManifest, PluginType,
    RenderingConfig, TrustTier,
};
use wwv_plugin_sdk::loaders::get_nested_value;

pub fn builtin_manifest(
    id: &str,
    name: &str,
    description: &str,
    category: PluginCategory,
    url: &str,
    poll_interval_ms: u64,
    format: &str,
    color: &str,
    max_entities: u32,
) -> PluginManifest {
    PluginManifest {
        id: id.into(),
        name: name.into(),
        version: "0.1.0".into(),
        description: Some(description.into()),
        plugin_type: PluginType::DataLayer,
        format: PluginFormat::Declarative,
        trust: TrustTier::BuiltIn,
        capabilities: vec!["data:own".into(), "network:fetch".into()],
        category: category.clone(),
        icon: None,
        compatibility: None,
        requires: None,
        data_source: Some(DataSourceConfig {
            url: url.into(),
            method: "GET".into(),
            poll_interval_ms,
            format: format.into(),
            headers: None,
            auth: None,
            body: None,
            array_path: None,
            stream_url: None,
        }),
        field_mapping: None,
        data_file: None,
        rendering: Some(RenderingConfig {
            entity_type: "point".into(),
            color: Some(color.into()),
            icon: None,
            icon_color: None,
            icon_scale: None,
            size_field: None,
            label_field: None,
            model_url: None,
            min_zoom_level: None,
            cluster_enabled: max_entities > 100,
            cluster_distance: Some(48),
            max_entities: Some(max_entities),
        }),
        entry: None,
        assets: vec![],
        extends: vec![],
        mcp_tools: vec![],
        mcp_capabilities: vec!["point-layer".into(), category.as_str().into()],
        local_data: vec![],
        source_metadata: None,
    }
}

pub type BytesParser = Arc<dyn Fn(&[u8]) -> Result<Vec<GeoEntity>, IngestError> + Send + Sync>;

pub struct HttpSource {
    client: reqwest::Client,
    url: String,
    manifest: PluginManifest,
    parser: BytesParser,
    headers: Vec<(String, String)>,
    secret_values: Vec<String>,
}

fn shared_http_client() -> reqwest::Client {
    static CLIENT: OnceLock<reqwest::Client> = OnceLock::new();
    CLIENT
        .get_or_init(|| {
            reqwest::Client::builder()
                .user_agent(concat!("WorldWideView-Rust/", env!("CARGO_PKG_VERSION")))
                .cookie_store(true)
                .timeout(std::time::Duration::from_millis(
                    std::env::var("WWV_SOURCE_HTTP_TIMEOUT_MS")
                        .ok()
                        .and_then(|value| value.parse::<u64>().ok())
                        .unwrap_or(30_000),
                ))
                .build()
                .unwrap_or_else(|_| reqwest::Client::new())
        })
        .clone()
}

fn yahoo_crumb_cache() -> &'static tokio::sync::Mutex<Option<String>> {
    static CACHE: OnceLock<tokio::sync::Mutex<Option<String>>> = OnceLock::new();
    CACHE.get_or_init(|| tokio::sync::Mutex::new(None))
}

/// Shared per-host rate limiter: every external fetch flows through here so
/// dozens of same-host sources (the 2026-12-01 Yahoo 429 blackout) cannot
/// burst a single upstream. Slots are reserved in-order under the lock, so
/// concurrent pollers serialize at the configured minimum interval per host.
/// Per-host slot state: the next free instant plus an adaptive backoff
/// multiplier. Fixed minimum spacing cannot protect per-IP quota hosts —
/// dozens of same-host sources (the 36 ADSB feeds in the 2026-12-04 cloud
/// audit) serialize politely yet still exceed the upstream's per-minute
/// quota every synchronized poll cycle. A 429 therefore raises the host's
/// interval multiplicatively; sustained success decays it back.
#[derive(Clone, Copy)]
struct HostSlot {
    next: tokio::time::Instant,
    backoff: f64,
}

fn host_rate_limiter() -> &'static tokio::sync::Mutex<std::collections::BTreeMap<String, HostSlot>>
{
    static LIMITER: OnceLock<tokio::sync::Mutex<std::collections::BTreeMap<String, HostSlot>>> =
        OnceLock::new();
    LIMITER.get_or_init(|| tokio::sync::Mutex::new(std::collections::BTreeMap::new()))
}

/// Terminal outcome classes for host adaptation.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum HostOutcome {
    /// 2xx/3xx — the only outcome allowed to decay backoff.
    Success,
    /// 429 — quota pressure; raises backoff.
    RateLimited,
    /// Any other failure (401/403/5xx/transport): backoff holds. A host
    /// that is still erroring is not evidence of recovery.
    Failure,
}

/// Record a terminal outcome for a host and adapt its minimum interval.
/// Backoff doubles per consecutive rate-limited outcome up to 64x; only
/// genuine success halves it back toward 1x.
pub async fn note_host_outcome(url: &str, outcome: HostOutcome) {
    let Some(host) = url::Url::parse(url)
        .ok()
        .and_then(|parsed| parsed.host_str().map(str::to_owned))
    else {
        return;
    };
    let mut slots = host_rate_limiter().lock().await;
    let now = tokio::time::Instant::now();
    let entry = slots.entry(host).or_insert(HostSlot {
        next: now,
        backoff: 1.0,
    });
    match outcome {
        HostOutcome::RateLimited => {
            entry.backoff = (entry.backoff * 2.0).min(64.0);
            // Push the watermark forward as well: reservations are serialized
            // copies taken at reservation time, so without this the queue keeps
            // firing at the old rate even after the multiplier rises.
            let penalty = host_rate_interval().mul_f64(entry.backoff);
            let pushed = now + penalty;
            if entry.next < pushed {
                entry.next = pushed;
            }
        }
        HostOutcome::Success => {
            if entry.backoff > 1.0 {
                entry.backoff = (entry.backoff / 2.0).max(1.0);
            }
        }
        HostOutcome::Failure => {}
    }
}

fn host_rate_interval() -> std::time::Duration {
    std::time::Duration::from_millis(
        std::env::var("WWV_INGEST_HOST_MIN_INTERVAL_MS")
            .ok()
            .and_then(|value| value.parse::<u64>().ok())
            .unwrap_or(500),
    )
}

/// Global bound on simultaneous in-flight HTTP requests across all sources.
/// Lives at the fetch layer (not the scheduler) so permits are only held
/// during actual transfers — never while a poller waits for its host slot,
/// which would starve unrelated hosts (review finding).
/// Acquire a global fetch permit for non-`HttpSource` native feeds
/// (ISS, USGS) that use their own clients — they count against the same
/// concurrency cap as every other ingestion transfer.
pub async fn acquire_fetch_permit() -> Option<tokio::sync::OwnedSemaphorePermit> {
    fetch_concurrency_permits()
        .clone()
        .acquire_owned()
        .await
        .ok()
}

fn fetch_concurrency_permits() -> &'static std::sync::Arc<tokio::sync::Semaphore> {
    static PERMITS: OnceLock<std::sync::Arc<tokio::sync::Semaphore>> = OnceLock::new();
    PERMITS.get_or_init(|| {
        let concurrency = std::env::var("WWV_INGEST_CONCURRENCY")
            .ok()
            .and_then(|value| value.parse::<usize>().ok())
            .filter(|value| *value > 0)
            .unwrap_or(8);
        std::sync::Arc::new(tokio::sync::Semaphore::new(concurrency))
    })
}

async fn wait_for_host_slot(url: &str) {
    let Some(host) = url::Url::parse(url)
        .ok()
        .and_then(|parsed| parsed.host_str().map(str::to_owned))
    else {
        return;
    };
    let mut slots = host_rate_limiter().lock().await;
    let now = tokio::time::Instant::now();
    let entry = slots.entry(host).or_insert(HostSlot {
        next: now,
        backoff: 1.0,
    });
    let interval = host_rate_interval().mul_f64(entry.backoff);
    let earliest = entry.next.max(now);
    entry.next = earliest + interval;
    let wait = earliest.saturating_duration_since(now);
    drop(slots);
    if !wait.is_zero() {
        tokio::time::sleep(wait).await;
    }
}

impl HttpSource {
    pub fn new(url: impl Into<String>, manifest: PluginManifest, parser: BytesParser) -> Self {
        Self {
            client: shared_http_client(),
            url: url.into(),
            manifest,
            parser,
            headers: vec![],
            secret_values: vec![],
        }
    }

    pub fn with_header(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.headers.push((name.into(), value.into()));
        self
    }

    /// Declare secret values that may appear inside request URLs (or
    /// request headers). Their occurrences are replaced with `[redacted]`
    /// in HTTP error text before it can reach logs, seeder health, or the
    /// broadcast bus.
    pub fn with_secret_values(mut self, values: impl IntoIterator<Item = String>) -> Self {
        for value in values {
            if value.len() >= 4 {
                self.secret_values.push(value.clone());
                let encoded = urlencoding::encode(&value).into_owned();
                if encoded != value {
                    self.secret_values.push(encoded);
                }
            }
        }
        self
    }

    fn http_error(&self, error: reqwest::Error) -> IngestError {
        if self.secret_values.is_empty() {
            IngestError::Http(error)
        } else {
            IngestError::HttpRedacted {
                status: error.status(),
                message: Self::redact_secret_values(&error.to_string(), &self.secret_values),
            }
        }
    }

    /// Every request goes through here: the per-host slot comes first, then
    /// the global concurrency permit is held for the whole transfer — the
    /// caller keeps the returned permit guard alive until the response body
    /// is fully consumed, so downloads count against the concurrency cap.
    ///
    /// Source-configured headers (which may carry credentials like API keys)
    /// are attached ONLY when the target host matches the source's own
    /// configured host — auxiliary fetches to other hosts (warmup endpoints,
    /// companion APIs) must never receive them.
    async fn send_rate_limited(
        &self,
        url: &str,
        extra_headers: &[(&str, &str)],
    ) -> Result<(reqwest::Response, tokio::sync::OwnedSemaphorePermit), IngestError> {
        wait_for_host_slot(url).await;
        let mut request = self.client.get(url);
        let source_host = reqwest::Url::parse(render_url_template(&self.url).as_ref())
            .ok()
            .and_then(|parsed| parsed.host_str().map(str::to_string));
        let target_host = reqwest::Url::parse(url)
            .ok()
            .and_then(|parsed| parsed.host_str().map(str::to_string));
        if source_host.is_some() && source_host == target_host {
            for (name, value) in &self.headers {
                request = request.header(name, value);
            }
        }
        for (name, value) in extra_headers {
            request = request.header(*name, *value);
        }
        let permit = fetch_concurrency_permits()
            .clone()
            .acquire_owned()
            .await
            .map_err(|_| {
                IngestError::Malformed("fetch concurrency semaphore closed".to_string())
            })?;
        let response = request
            .send()
            .await
            .map_err(|error| self.http_error(error))?;
        // Every terminal response is host-health evidence — including paths
        // that bypass fetch_bytes (crumb warmups, companion API calls). Each
        // 429 is real quota pressure regardless of any outer retry logic.
        // This is the single recording site: callers must not re-record.
        let status = response.status();
        let outcome = if status == reqwest::StatusCode::TOO_MANY_REQUESTS {
            HostOutcome::RateLimited
        } else if status.is_success() || status.is_redirection() {
            HostOutcome::Success
        } else {
            HostOutcome::Failure
        };
        note_host_outcome(url, outcome).await;
        Ok((response, permit))
    }

    async fn fetch_bytes(&self, url: &str) -> Result<Vec<u8>, IngestError> {
        let (response, _permit) = self.send_rate_limited(url, &[]).await?;
        Ok(response
            .error_for_status()
            .map_err(|error| self.http_error(error))?
            .bytes()
            .await
            .map_err(|error| self.http_error(error))?
            .to_vec())
    }

    fn redact_secret_values(text: &str, secrets: &[String]) -> String {
        let mut out = text.to_owned();
        for secret in secrets {
            out = out.replace(secret.as_str(), "[redacted]");
        }
        out
    }

    async fn fetch_bytes_respecting_retry_after(&self, url: &str) -> Result<Vec<u8>, IngestError> {
        for attempt in 0..3 {
            let (response, permit) = self.send_rate_limited(url, &[]).await?;
            if response.status() == reqwest::StatusCode::TOO_MANY_REQUESTS && attempt < 2 {
                // The permit must not be held across the retry-after sleep:
                // one rate-limited feed would otherwise occupy a global
                // concurrency slot for minutes, starving unrelated hosts.
                drop(permit);
                let wait_seconds = response
                    .headers()
                    .get("retry-after")
                    .and_then(|value| value.to_str().ok())
                    .and_then(|value| value.parse::<u64>().ok())
                    .unwrap_or(60)
                    .min(300);
                tokio::time::sleep(std::time::Duration::from_secs(wait_seconds)).await;
                continue;
            }
            return Ok(response
                .error_for_status()
                .map_err(|error| self.http_error(error))?
                .bytes()
                .await
                .map_err(|error| self.http_error(error))?
                .to_vec());
        }
        unreachable!("retry loop always returns")
    }

    async fn fetch_finra_short_volume_bytes(&self) -> Result<Vec<u8>, IngestError> {
        let mut date = (Utc::now() - chrono::Duration::hours(5)).date_naive();
        let mut last_error = None;
        for _ in 0..12 {
            if !matches!(date.weekday(), chrono::Weekday::Sat | chrono::Weekday::Sun) {
                let url = self.url.replace(
                    "{finra-short-volume-date}",
                    &date.format("%Y%m%d").to_string(),
                );
                match self.fetch_bytes(&url).await {
                    Ok(bytes) => return Ok(bytes),
                    Err(error) => last_error = Some(error),
                }
            }
            date -= chrono::Duration::days(1);
        }
        Err(last_error.unwrap_or_else(|| {
            IngestError::Malformed("no recent FINRA short-volume file was available".into())
        }))
    }

    async fn fetch_cboe_volatility_bytes(&self) -> Result<Vec<u8>, IngestError> {
        let rendered = render_url_template(&self.url);
        let base = rendered.strip_suffix("VIX_History.csv").ok_or_else(|| {
            IngestError::Malformed(
                "cboe-volatility-term-structure URL must end with VIX_History.csv".into(),
            )
        })?;
        let mut files = Map::new();
        for symbol in ["VIX", "VIX9D", "VIX3M", "VVIX", "VXN", "VXD", "SKEW"] {
            let url = format!("{base}{symbol}_History.csv");
            let bytes = self.fetch_bytes(&url).await?;
            let text = String::from_utf8(bytes).map_err(|error| {
                IngestError::Malformed(format!("invalid Cboe {symbol} CSV encoding: {error}"))
            })?;
            files.insert(symbol.into(), Value::String(text));
        }
        serde_json::to_vec(&json!({ "files": files })).map_err(|error| {
            IngestError::Malformed(format!("failed to merge Cboe volatility files: {error}"))
        })
    }

    async fn fetch_nasdaq_trader_bytes(&self) -> Result<Vec<u8>, IngestError> {
        let current = self
            .fetch_bytes(render_url_template(&self.url).as_ref())
            .await?;
        if !self.url.contains("feed=tradehalts") {
            return Ok(current);
        }
        let mut xml_payloads = vec![String::from_utf8_lossy(&current).into_owned()];
        let today = Utc::now().with_timezone(&New_York).date_naive();
        for offset in 0..=2 {
            let date = today - chrono::Duration::days(offset);
            let separator = if self.url.contains('?') { "&" } else { "?" };
            let url = format!(
                "{}{separator}resumedate={}",
                render_url_template(&self.url),
                date.format("%m%d%Y")
            );
            if let Ok(bytes) = self.fetch_bytes(&url).await {
                xml_payloads.push(String::from_utf8_lossy(&bytes).into_owned());
            }
        }
        let mut items = Vec::new();
        for xml in xml_payloads {
            let mut remainder = xml.as_str();
            while let Some(start) = remainder.find("<item>") {
                let Some(end) = remainder[start..].find("</item>") else {
                    break;
                };
                items.push(remainder[start..start + end + "</item>".len()].to_owned());
                remainder = &remainder[start + end + "</item>".len()..];
            }
        }
        let mut combined = String::from(
            r#"<?xml version="1.0" encoding="utf-8"?><rss version="2.0" xmlns:ndaq="http://www.nasdaqtrader.com/"><channel>"#,
        );
        let pub_time = |item: &str| {
            item.find("<pubDate>")
                .and_then(|start| {
                    let start = start + "<pubDate>".len();
                    item[start..].find("</pubDate>").and_then(|end| {
                        DateTime::parse_from_rfc2822(item[start..start + end].trim()).ok()
                    })
                })
                .map(|timestamp| timestamp.timestamp())
                .unwrap_or(0)
        };
        items.sort_by_key(|item| std::cmp::Reverse(pub_time(item)));
        for item in items {
            combined.push_str(&item);
        }
        combined.push_str("</channel></rss>");
        Ok(combined.into_bytes())
    }

    async fn fetch_elexon_json_with_fallback(
        &self,
        placeholder: &str,
        use_london_settlement_date: bool,
    ) -> Result<Vec<u8>, IngestError> {
        let generation_payload = placeholder == "{elexon-publish-date}";
        let mut date = if use_london_settlement_date {
            London
                .from_utc_datetime(&Utc::now().naive_utc())
                .date_naive()
        } else {
            Utc::now().date_naive()
        };
        let mut empty_fallback = None;
        let mut last_error = None;
        for _ in 0..3 {
            let url = self
                .url
                .replace(placeholder, &date.format("%Y-%m-%d").to_string());
            match self.fetch_bytes(&url).await {
                Ok(bytes) => {
                    let has_rows = serde_json::from_slice::<Value>(&bytes)
                        .ok()
                        .and_then(|payload| payload.get("data").cloned())
                        .and_then(|data| data.as_array().map(|rows| !rows.is_empty()))
                        .unwrap_or(false);
                    let usable_for_date = !generation_payload
                        || elexon_generation_payload_has_rows_for_date(&bytes, date);
                    if has_rows && usable_for_date {
                        return Ok(bytes);
                    }
                    if empty_fallback.is_none() && !has_rows {
                        empty_fallback = Some(bytes);
                    }
                }
                Err(error) => last_error = Some(error),
            }
            date -= chrono::Duration::days(1);
        }
        if let Some(bytes) = empty_fallback {
            return Ok(bytes);
        }
        Err(last_error.unwrap_or_else(|| {
            IngestError::Malformed("no recent Elexon data was available".into())
        }))
    }

    async fn fetch_elexon_system_prices_bytes(&self) -> Result<Vec<u8>, IngestError> {
        self.fetch_elexon_json_with_fallback("{elexon-settlement-date}", true)
            .await
    }

    async fn fetch_elexon_generation_bytes(&self) -> Result<Vec<u8>, IngestError> {
        self.fetch_elexon_json_with_fallback("{elexon-publish-date}", false)
            .await
    }

    async fn fetch_aemo_tradingis_bytes(&self) -> Result<Vec<u8>, IngestError> {
        let index_url = render_url_template(&self.url);
        let index = self.fetch_bytes(index_url.as_ref()).await?;
        let html = String::from_utf8_lossy(&index);
        let mut latest_link = None;
        let mut offset = 0;
        loop {
            let remainder = &html[offset..];
            let upper = remainder.find("HREF=\"");
            let lower = remainder.find("href=\"");
            let Some(relative) = (match (upper, lower) {
                (Some(left), Some(right)) => Some(left.min(right)),
                (Some(left), None) => Some(left),
                (None, Some(right)) => Some(right),
                (None, None) => None,
            }) else {
                break;
            };
            let start = offset + relative + 6;
            let Some(end) = html[start..].find('\"') else {
                break;
            };
            let candidate = &html[start..start + end];
            if candidate.to_ascii_lowercase().ends_with(".zip") {
                latest_link = Some(candidate.to_owned());
            }
            offset = start + end + 1;
        }
        let Some(link) = latest_link else {
            return Err(IngestError::Malformed(
                "AEMO NEMWEB directory did not contain a TradingIS zip link".into(),
            ));
        };
        let base = url::Url::parse(index_url.as_ref()).map_err(|error| {
            IngestError::Malformed(format!("invalid AEMO directory URL: {error}"))
        })?;
        let zip_url = base
            .join(&link)
            .map_err(|error| IngestError::Malformed(format!("invalid AEMO zip URL: {error}")))?;
        let zip_bytes = self.fetch_bytes(zip_url.as_str()).await?;
        let mut archive =
            zip::ZipArchive::new(std::io::Cursor::new(zip_bytes)).map_err(|error| {
                IngestError::Malformed(format!("invalid AEMO zip archive: {error}"))
            })?;
        let mut file = archive.by_index(0).map_err(|error| {
            IngestError::Malformed(format!("AEMO zip archive is empty: {error}"))
        })?;
        let mut inner = Vec::new();
        std::io::Read::read_to_end(&mut file, &mut inner).map_err(|error| {
            IngestError::Malformed(format!("could not read AEMO zip member: {error}"))
        })?;
        Ok(inner)
    }

    async fn fetch_sec_ftd_bytes(&self) -> Result<Vec<u8>, IngestError> {
        let index_url = render_url_template(&self.url);
        let index = self.fetch_bytes(index_url.as_ref()).await?;
        let html = String::from_utf8_lossy(&index);
        let mut candidates = Vec::new();
        let mut offset = 0;
        loop {
            let remainder = &html[offset..];
            let upper = remainder.find("HREF=\"");
            let lower = remainder.find("href=\"");
            let Some(relative) = (match (upper, lower) {
                (Some(left), Some(right)) => Some(left.min(right)),
                (Some(left), None) => Some(left),
                (None, Some(right)) => Some(right),
                (None, None) => None,
            }) else {
                break;
            };
            let start = offset + relative + 6;
            let Some(end) = html[start..].find('\"') else {
                break;
            };
            let candidate = &html[start..start + end];
            let lower_candidate = candidate.to_ascii_lowercase();
            if lower_candidate.contains("cnsfails") && lower_candidate.ends_with(".zip") {
                candidates.push(candidate.to_owned());
            }
            offset = start + end + 1;
        }
        let Some(link) = candidates.into_iter().max_by_key(|candidate| {
            candidate
                .rsplit('/')
                .next()
                .unwrap_or(candidate)
                .to_ascii_lowercase()
        }) else {
            return Err(IngestError::Malformed(
                "SEC fails-to-deliver index did not contain a cnsfails zip link".into(),
            ));
        };
        let base = url::Url::parse(index_url.as_ref()).map_err(|error| {
            IngestError::Malformed(format!("invalid SEC fails-to-deliver index URL: {error}"))
        })?;
        let zip_url = base.join(&link).map_err(|error| {
            IngestError::Malformed(format!("invalid SEC fails-to-deliver zip URL: {error}"))
        })?;
        let zip_bytes = self.fetch_bytes(zip_url.as_str()).await?;
        let mut archive =
            zip::ZipArchive::new(std::io::Cursor::new(zip_bytes)).map_err(|error| {
                IngestError::Malformed(format!("invalid SEC fails-to-deliver zip archive: {error}"))
            })?;
        let mut file = archive.by_index(0).map_err(|error| {
            IngestError::Malformed(format!(
                "SEC fails-to-deliver zip archive is empty: {error}"
            ))
        })?;
        let mut inner = Vec::new();
        std::io::Read::read_to_end(&mut file, &mut inner).map_err(|error| {
            IngestError::Malformed(format!(
                "could not read SEC fails-to-deliver zip member: {error}"
            ))
        })?;
        Ok(inner)
    }

    async fn fetch_isone_csv_bytes(&self) -> Result<Vec<u8>, IngestError> {
        // ISO-NE's report download endpoint returns 403 unless the anonymous
        // load-balancer/session cookies issued by the public reports page are sent.
        // warmup inside a scope: response AND its permit drop before the CSV
        // fetch acquires a permit of its own — otherwise concurrency=1 deadlocks
        let cookies = {
            let (response, _permit) = self
                .send_rate_limited("https://www.iso-ne.com/isoexpress/web/reports/pricing", &[])
                .await?;
            let response = response
                .error_for_status()
                .map_err(|error| self.http_error(error))?;
            response
                .headers()
                .get_all(reqwest::header::SET_COOKIE)
                .iter()
                .filter_map(|value| value.to_str().ok())
                .filter_map(|value| value.split(';').next())
                .filter(|value| !value.trim().is_empty())
                .collect::<Vec<_>>()
                .join("; ")
        };
        let mut request = self.client.get(render_url_template(&self.url).as_ref());
        for (name, value) in &self.headers {
            request = request.header(name, value);
        }
        if !cookies.is_empty() {
            request = request.header(reqwest::header::COOKIE, cookies);
        }
        // built manually above (cookie injection), but still rate-limited
        wait_for_host_slot(render_url_template(&self.url).as_ref()).await;
        let _permit = fetch_concurrency_permits()
            .clone()
            .acquire_owned()
            .await
            .map_err(|_| {
                IngestError::Malformed("fetch concurrency semaphore closed".to_string())
            })?;
        let send_result = request.send().await;
        Ok(send_result
            .map_err(|error| self.http_error(error))?
            .error_for_status()
            .map_err(|error| self.http_error(error))?
            .bytes()
            .await
            .map_err(|error| self.http_error(error))?
            .to_vec())
    }

    async fn fetch_nyiso_lbmp_bytes(&self) -> Result<Vec<u8>, IngestError> {
        let today = New_York
            .from_utc_datetime(&Utc::now().naive_utc())
            .date_naive();
        let mut last_error = None;
        for offset in [1, 0, -1, -2, -3] {
            let date = today + chrono::Duration::days(offset);
            let url = self
                .url
                .replace("{nyiso-date}", &date.format("%Y%m%d").to_string());
            match self.fetch_bytes(&url).await {
                Ok(bytes) => return Ok(bytes),
                Err(error) => last_error = Some(error),
            }
        }
        Err(last_error.unwrap_or_else(|| {
            IngestError::Malformed("no recent NYISO LBMP file was available".into())
        }))
    }

    async fn prepare_yahoo_options_url(&self) -> Result<String, IngestError> {
        let mut cached = yahoo_crumb_cache().lock().await;
        if cached.is_none() {
            // Yahoo sets the required consent cookies even though fc.yahoo.com itself
            // returns a 404 response body, so intentionally do not error-for-status here.
            let _ = self
                .send_rate_limited("https://fc.yahoo.com", &[("user-agent", "Mozilla/5.0")])
                .await;
            let mut last_error = None;
            for host in ["query1.finance.yahoo.com", "query2.finance.yahoo.com"] {
                let url = format!("https://{host}/v1/test/getcrumb");
                let result = self
                    .send_rate_limited(&url, &[("user-agent", "Mozilla/5.0")])
                    .await;
                match result {
                    Ok((response, _permit)) if response.status().is_success() => {
                        let crumb = response
                            .text()
                            .await
                            .map_err(IngestError::Http)?
                            .trim()
                            .to_owned();
                        if !crumb.is_empty() {
                            *cached = Some(crumb);
                            break;
                        }
                    }
                    Ok((response, _permit)) => {
                        last_error = Some(format!("{} returned {}", url, response.status()));
                    }
                    Err(error) => last_error = Some(error.to_string()),
                }
            }
            if cached.is_none() {
                return Err(IngestError::Malformed(format!(
                    "Yahoo did not return an options crumb: {}",
                    last_error.unwrap_or_else(|| "empty response".into())
                )));
            }
        }
        let crumb = cached.as_deref().unwrap_or_default();
        let separator = if self.url.contains('?') { '&' } else { '?' };
        Ok(format!(
            "{}{separator}crumb={}",
            self.url,
            urlencoding::encode(crumb)
        ))
    }
}

fn elexon_generation_payload_has_rows_for_date(bytes: &[u8], date: NaiveDate) -> bool {
    serde_json::from_slice::<Value>(bytes)
        .ok()
        .and_then(|payload| payload.get("data").cloned())
        .and_then(|data| data.as_array().cloned())
        .is_some_and(|rows| {
            rows.iter().any(|row| {
                row.get("startTime")
                    .and_then(Value::as_str)
                    .and_then(parse_timestamp_str)
                    .is_some_and(|timestamp| timestamp.date_naive() == date)
            })
        })
}

fn render_url_template(url: &str) -> Cow<'_, str> {
    if !url.contains("{year}")
        && !url.contains("{caiso-date}")
        && !url.contains("{utc-date}")
        && !url.contains("{isone-eastern-date}")
        && !url.contains("{isone-eastern-date-minus1}")
        && !url.contains("{isone-eastern-date-plus1}")
        && !url.contains("{isone-eastern-date-plus2}")
        && !url.contains("{now-unix-ms}")
        && !url.contains("{now-unix-ms-minus48h}")
        && !url.contains("{yyyy-mm-dd}")
        && !url.contains("{yyyy-mm-dd-minus1d}")
        && !url.contains("{yyyy-mm-dd-plus1d}")
        && !url.contains("{yyyy-mm-dd-plus2d}")
        && !url.contains("{yyyy-mm-dd-plus7d}")
    {
        return Cow::Borrowed(url);
    }
    let mut rendered = url.to_owned();
    if rendered.contains("{now-unix-ms}") {
        rendered = rendered.replace("{now-unix-ms}", &Utc::now().timestamp_millis().to_string());
    }
    if rendered.contains("{now-unix-ms-minus48h}") {
        rendered = rendered.replace(
            "{now-unix-ms-minus48h}",
            &(Utc::now().timestamp_millis() - 172800000).to_string(),
        );
    }
    if rendered.contains("{year}") {
        // At the UTC year boundary it is still the prior evening in US Eastern time;
        // Treasury archives are organized by the US calendar year.
        let year = (Utc::now() - chrono::Duration::hours(5)).year().to_string();
        rendered = rendered.replace("{year}", &year);
    }
    if rendered.contains("{yyyy-mm-dd-plus1d}") {
        rendered = rendered.replace(
            "{yyyy-mm-dd-plus1d}",
            &(Utc::now().with_timezone(&New_York).date_naive() + chrono::Duration::days(1))
                .format("%Y-%m-%d")
                .to_string(),
        );
    }
    if rendered.contains("{yyyy-mm-dd-plus2d}") {
        rendered = rendered.replace(
            "{yyyy-mm-dd-plus2d}",
            &(Utc::now().with_timezone(&New_York).date_naive() + chrono::Duration::days(2))
                .format("%Y-%m-%d")
                .to_string(),
        );
    }
    if rendered.contains("{yyyy-mm-dd-plus7d}") {
        rendered = rendered.replace(
            "{yyyy-mm-dd-plus7d}",
            &(Utc::now().with_timezone(&New_York).date_naive() + chrono::Duration::days(7))
                .format("%Y-%m-%d")
                .to_string(),
        );
    }
    if rendered.contains("{yyyy-mm-dd-minus1d}") {
        rendered = rendered.replace(
            "{yyyy-mm-dd-minus1d}",
            &(Utc::now().with_timezone(&New_York).date_naive() - chrono::Duration::days(1))
                .format("%Y-%m-%d")
                .to_string(),
        );
    }
    if rendered.contains("{yyyy-mm-dd}") {
        rendered = rendered.replace(
            "{yyyy-mm-dd}",
            &Utc::now()
                .with_timezone(&New_York)
                .date_naive()
                .format("%Y-%m-%d")
                .to_string(),
        );
    }
    if rendered.contains("{caiso-date}") {
        rendered = rendered.replace(
            "{caiso-date}",
            &Utc::now().date_naive().format("%Y%m%d").to_string(),
        );
    }
    if rendered.contains("{utc-date}") {
        rendered = rendered.replace(
            "{utc-date}",
            &Utc::now().date_naive().format("%Y-%m-%d").to_string(),
        );
    }
    if rendered.contains("{isone-eastern-date}") {
        rendered = rendered.replace(
            "{isone-eastern-date}",
            &Utc::now()
                .with_timezone(&New_York)
                .format("%Y%m%d")
                .to_string(),
        );
    }
    if rendered.contains("{isone-eastern-date-minus1}") {
        rendered = rendered.replace(
            "{isone-eastern-date-minus1}",
            &(Utc::now().with_timezone(&New_York).date_naive() - chrono::Duration::days(1))
                .format("%Y%m%d")
                .to_string(),
        );
    }
    if rendered.contains("{isone-eastern-date-plus1}") {
        rendered = rendered.replace(
            "{isone-eastern-date-plus1}",
            &(Utc::now().with_timezone(&New_York).date_naive() + chrono::Duration::days(1))
                .format("%Y%m%d")
                .to_string(),
        );
    }
    if rendered.contains("{isone-eastern-date-plus2}") {
        rendered = rendered.replace(
            "{isone-eastern-date-plus2}",
            &(Utc::now().with_timezone(&New_York).date_naive() + chrono::Duration::days(2))
                .format("%Y%m%d")
                .to_string(),
        );
    }
    Cow::Owned(rendered)
}

#[async_trait]
impl EntitySource for HttpSource {
    fn manifest(&self) -> &PluginManifest {
        &self.manifest
    }

    async fn fetch_entities(&self) -> Result<Vec<GeoEntity>, IngestError> {
        let format = self
            .manifest
            .data_source
            .as_ref()
            .map(|source| source.format.to_ascii_lowercase())
            .unwrap_or_default();
        let mut bytes = if format == "yahoo-options" {
            let url = self.prepare_yahoo_options_url().await?;
            match self.fetch_bytes(&url).await {
                Ok(bytes) => bytes,
                Err(error)
                    if matches!(
                        error.http_status(),
                        Some(reqwest::StatusCode::UNAUTHORIZED | reqwest::StatusCode::FORBIDDEN)
                    ) =>
                {
                    *yahoo_crumb_cache().lock().await = None;
                    let retry_url = self.prepare_yahoo_options_url().await?;
                    self.fetch_bytes(&retry_url).await?
                }
                Err(error) => return Err(error),
            }
        } else if format == "cboe-volatility-term-structure" {
            self.fetch_cboe_volatility_bytes().await?
        } else if format == "nasdaq-trader-rss" {
            self.fetch_nasdaq_trader_bytes().await?
        } else if format == "finra-short-volume" && self.url.contains("{finra-short-volume-date}") {
            self.fetch_finra_short_volume_bytes().await?
        } else if format == "elexon-system-prices" && self.url.contains("{elexon-settlement-date}")
        {
            self.fetch_elexon_system_prices_bytes().await?
        } else if format == "elexon-generation-mix" && self.url.contains("{elexon-publish-date}") {
            self.fetch_elexon_generation_bytes().await?
        } else if format == "isone-fiveminute-lmp"
            || format == "isone-single-source-contingency"
            || format == "isone-transfer-capability"
            || format == "isone-fiveminute-system-load"
            || format == "isone-zonal-load"
            || format == "isone-dayahead-demand"
            || format == "isone-dayahead-lmp"
            || format == "isone-dispatch-fuel-mix"
            || format == "isone-reliability-load-forecast"
            || format == "isone-hourly-system-demand"
            || format == "isone-dart-lmp"
            || format == "isone-transmission-outages"
        {
            self.fetch_isone_csv_bytes().await?
        } else if matches!(
            format.as_str(),
            "aemo-tradingis" | "aemo-dispatchis" | "aemo-predispatch"
        ) {
            self.fetch_aemo_tradingis_bytes().await?
        } else if format == "gateio-futures-positioning" {
            let tickers = self
                .fetch_bytes(render_url_template(&self.url).as_ref())
                .await?;
            let contracts = self
                .fetch_bytes("https://api.gateio.ws/api/v4/futures/usdt/contracts")
                .await?;
            let spot = self
                .fetch_bytes("https://api.gateio.ws/api/v4/spot/tickers")
                .await?;
            let tickers: Value = serde_json::from_slice(&tickers).map_err(|error| {
                IngestError::Malformed(format!("invalid Gate.io futures ticker JSON: {error}"))
            })?;
            let contracts: Value = serde_json::from_slice(&contracts).map_err(|error| {
                IngestError::Malformed(format!("invalid Gate.io futures contract JSON: {error}"))
            })?;
            let spot: Value = serde_json::from_slice(&spot).map_err(|error| {
                IngestError::Malformed(format!("invalid Gate.io spot ticker JSON: {error}"))
            })?;
            serde_json::to_vec(&json!({
                "tickers": tickers,
                "contracts": contracts,
                "spotTickers": spot
            }))
            .map_err(|error| {
                IngestError::Malformed(format!("failed to merge Gate.io payloads: {error}"))
            })?
        } else if format == "coingecko-derivatives-positioning" {
            let mut tickers = Vec::new();
            for page in 1..=10 {
                let mut page_url = reqwest::Url::parse(render_url_template(&self.url).as_ref())
                    .map_err(|error| {
                        IngestError::Malformed(format!(
                            "invalid CoinGecko derivatives URL: {error}"
                        ))
                    })?;
                page_url
                    .query_pairs_mut()
                    .append_pair("per_page", "250")
                    .append_pair("page", &page.to_string());
                let page_bytes = self
                    .fetch_bytes_respecting_retry_after(page_url.as_str())
                    .await?;
                tokio::time::sleep(std::time::Duration::from_secs(15)).await;
                let page_rows: Vec<Value> =
                    serde_json::from_slice(&page_bytes).map_err(|error| {
                        IngestError::Malformed(format!(
                            "invalid CoinGecko derivatives JSON: {error}"
                        ))
                    })?;
                let row_count = page_rows.len();
                tickers.extend(page_rows);
                if row_count < 250 {
                    break;
                }
            }
            serde_json::to_vec(&tickers).map_err(|error| {
                IngestError::Malformed(format!(
                    "failed to merge CoinGecko derivatives pages: {error}"
                ))
            })?
        } else if format == "crypto-sentiment-positioning" {
            let global = self
                .fetch_bytes(render_url_template(&self.url).as_ref())
                .await?;
            let (fng_response, _permit) = self
                .send_rate_limited("https://api.alternative.me/fng/?limit=10", &[])
                .await?;
            let fear_greed = fng_response
                .error_for_status()
                .map_err(|error| self.http_error(error))?
                .bytes()
                .await
                .map_err(|error| self.http_error(error))?
                .to_vec();
            let global: Value = serde_json::from_slice(&global).map_err(|error| {
                IngestError::Malformed(format!("invalid CoinGecko global JSON: {error}"))
            })?;
            let fear_greed: Value = serde_json::from_slice(&fear_greed).map_err(|error| {
                IngestError::Malformed(format!("invalid fear/greed JSON: {error}"))
            })?;
            serde_json::to_vec(&json!({
                "globalPayload": global,
                "fearGreedPayload": fear_greed
            }))
            .map_err(|error| {
                IngestError::Malformed(format!(
                    "failed to merge crypto sentiment payloads: {error}"
                ))
            })?
        } else if format == "htx-futures-positioning" {
            let tickers = self
                .fetch_bytes(render_url_template(&self.url).as_ref())
                .await?;
            let contracts = self
                .fetch_bytes("https://api.hbdm.com/linear-swap-api/v1/swap_contract_info")
                .await?;
            let open_interest = self
                .fetch_bytes("https://api.hbdm.com/linear-swap-api/v1/swap_open_interest")
                .await?;
            let funding = self
                .fetch_bytes("https://api.hbdm.com/linear-swap-api/v1/swap_batch_funding_rate")
                .await?;
            let tickers: Value = serde_json::from_slice(&tickers).map_err(|error| {
                IngestError::Malformed(format!("invalid HTX market JSON: {error}"))
            })?;
            let contracts: Value = serde_json::from_slice(&contracts).map_err(|error| {
                IngestError::Malformed(format!("invalid HTX contract JSON: {error}"))
            })?;
            let open_interest: Value = serde_json::from_slice(&open_interest).map_err(|error| {
                IngestError::Malformed(format!("invalid HTX open-interest JSON: {error}"))
            })?;
            let funding: Value = serde_json::from_slice(&funding).map_err(|error| {
                IngestError::Malformed(format!("invalid HTX funding JSON: {error}"))
            })?;
            serde_json::to_vec(&json!({"tickerPayload":tickers,"contractPayload":contracts,"openInterestPayload":open_interest,"fundingPayload":funding})).map_err(|error| IngestError::Malformed(format!("failed to merge HTX payloads: {error}")))?
        } else if format == "bitget-futures-positioning" {
            let tickers = self
                .fetch_bytes(render_url_template(&self.url).as_ref())
                .await?;
            let contracts = self
                .fetch_bytes(
                    "https://api.bitget.com/api/v2/mix/market/contracts?productType=USDT-FUTURES",
                )
                .await?;
            let tickers: Value = serde_json::from_slice(&tickers).map_err(|error| {
                IngestError::Malformed(format!("invalid Bitget futures ticker JSON: {error}"))
            })?;
            let contracts: Value = serde_json::from_slice(&contracts).map_err(|error| {
                IngestError::Malformed(format!("invalid Bitget contract JSON: {error}"))
            })?;
            serde_json::to_vec(&json!({
                "tickerPayload": tickers,
                "contractPayload": contracts
            }))
            .map_err(|error| {
                IngestError::Malformed(format!("failed to merge Bitget payloads: {error}"))
            })?
        } else if format == "mexc-futures-positioning" {
            let tickers = self
                .fetch_bytes(render_url_template(&self.url).as_ref())
                .await?;
            let contracts = self
                .fetch_bytes("https://contract.mexc.com/api/v1/contract/detail")
                .await?;
            let tickers: Value = serde_json::from_slice(&tickers).map_err(|error| {
                IngestError::Malformed(format!("invalid MEXC futures ticker JSON: {error}"))
            })?;
            let funding = self
                .fetch_bytes("https://contract.mexc.com/api/v1/contract/funding_rate")
                .await?;
            let contracts: Value = serde_json::from_slice(&contracts).map_err(|error| {
                IngestError::Malformed(format!("invalid MEXC contract detail JSON: {error}"))
            })?;
            let funding: Value = serde_json::from_slice(&funding).map_err(|error| {
                IngestError::Malformed(format!("invalid MEXC funding-rate JSON: {error}"))
            })?;
            serde_json::to_vec(&json!({
                "tickerPayload": tickers,
                "contractPayload": contracts,
                "fundingPayload": funding
            }))
            .map_err(|error| {
                IngestError::Malformed(format!("failed to merge MEXC payloads: {error}"))
            })?
        } else if format == "sec-ftd" {
            self.fetch_sec_ftd_bytes().await?
        } else if matches!(
            format.as_str(),
            "nyiso-lbmp" | "nyiso-fuel-mix" | "nyiso-load-forecast"
        ) && self.url.contains("{nyiso-date}")
        {
            self.fetch_nyiso_lbmp_bytes().await?
        } else {
            self.fetch_bytes(render_url_template(&self.url).as_ref())
                .await?
        };
        if format == "gdelt-events" {
            if let Some(url) = crate::gdelt::latest_export_url(&bytes) {
                bytes = self.fetch_bytes(&url).await?;
            }
        }
        let result = (self.parser)(&bytes);
        if let Err(IngestError::Malformed(message)) = &result {
            crate::quarantine::quarantine_payload(
                &self.manifest.id,
                message,
                &bytes,
                &self.secret_values,
            );
        }
        result
    }
}

pub fn as_f64(value: Option<&Value>) -> Option<f64> {
    let number = match value? {
        Value::Number(number) => number.as_f64(),
        Value::String(raw) => raw.trim().parse::<f64>().ok(),
        _ => None,
    }?;
    number.is_finite().then_some(number)
}

pub fn as_string(value: Option<&Value>) -> Option<String> {
    match value? {
        Value::String(raw) if !raw.trim().is_empty() => Some(raw.trim().to_owned()),
        Value::Number(number) => Some(number.to_string()),
        _ => None,
    }
}

pub fn parse_timestamp(value: Option<&Value>) -> DateTime<Utc> {
    let Some(value) = value else {
        return Utc::now();
    };
    match value {
        Value::Number(number) => {
            let Some(raw) = number.as_i64() else {
                return Utc::now();
            };
            if raw.abs() >= 100_000_000_000 {
                DateTime::from_timestamp_millis(raw).unwrap_or_else(Utc::now)
            } else {
                DateTime::from_timestamp(raw, 0).unwrap_or_else(Utc::now)
            }
        }
        Value::String(raw) => parse_timestamp_str(raw).unwrap_or_else(Utc::now),
        _ => Utc::now(),
    }
}

pub fn parse_timestamp_str(raw: &str) -> Option<DateTime<Utc>> {
    let raw = raw.trim();
    if raw.is_empty() {
        return None;
    }
    if let Ok(timestamp) = DateTime::parse_from_rfc3339(raw) {
        return Some(timestamp.with_timezone(&Utc));
    }
    for format in [
        "%Y-%m-%dT%H:%M%:z",
        "%Y-%m-%dT%H:%M%z",
        "%a, %d %b %y %H:%M:%S %z",
    ] {
        if let Ok(timestamp) = DateTime::parse_from_str(raw, format) {
            return Some(timestamp.with_timezone(&Utc));
        }
    }
    for format in [
        "%Y-%m-%dT%H:%M:%S%.f",
        "%Y-%m-%d %H:%M:%S",
        "%Y-%m-%d %H:%M",
        "%a, %d %b %Y %H:%M:%S GMT",
        "%a, %m/%d/%Y - %H:%M",
    ] {
        if let Ok(timestamp) = NaiveDateTime::parse_from_str(raw, format) {
            return Some(DateTime::from_naive_utc_and_offset(timestamp, Utc));
        }
    }
    if let Ok(date) = NaiveDate::parse_from_str(raw, "%Y-%m-%d") {
        return date
            .and_hms_opt(0, 0, 0)
            .map(|timestamp| DateTime::from_naive_utc_and_offset(timestamp, Utc));
    }
    if let Ok(date) = NaiveDate::parse_from_str(raw, "%b %d, %Y") {
        return date
            .and_hms_opt(12, 0, 0)
            .map(|timestamp| DateTime::from_naive_utc_and_offset(timestamp, Utc));
    }
    None
}

pub fn count_zero_crossings(values: &[f64]) -> usize {
    let mut crossings = 0;
    let mut previous_sign = None;
    for value in values {
        if *value == 0.0 {
            continue;
        }
        let sign = value.signum();
        if previous_sign.is_some_and(|previous| previous != sign) {
            crossings += 1;
        }
        previous_sign = Some(sign);
    }
    crossings
}

pub fn valid_coordinates(latitude: f64, longitude: f64) -> bool {
    (-90.0..=90.0).contains(&latitude) && (-180.0..=180.0).contains(&longitude)
}

pub fn copy_properties(object: Option<&Value>) -> Map<String, Value> {
    object
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default()
}

#[derive(Debug, Clone)]
pub struct JsonRecordMapping {
    pub array_path: Option<Cow<'static, str>>,
    pub id: Cow<'static, str>,
    pub latitude: Cow<'static, str>,
    pub longitude: Cow<'static, str>,
    pub label: Option<Cow<'static, str>>,
    pub timestamp: Option<Cow<'static, str>>,
    pub altitude: Option<Cow<'static, str>>,
    pub heading: Option<Cow<'static, str>>,
    pub speed: Option<Cow<'static, str>>,
    pub properties: Vec<(Cow<'static, str>, Cow<'static, str>)>,
    pub limit: usize,
}

pub fn parse_json_records(
    payload: &Value,
    mapping: &JsonRecordMapping,
    plugin_id: &str,
) -> Result<Vec<GeoEntity>, IngestError> {
    let empty = Vec::new();
    let items = if payload.is_array() && mapping.array_path.is_none() {
        payload.as_array().unwrap()
    } else if let Some(path) = &mapping.array_path {
        get_nested_value(payload, path.as_ref())
            .and_then(Value::as_array)
            .unwrap_or(&empty)
    } else {
        &empty
    };

    let mut quarantine = RowQuarantine::new(plugin_id);
    let entities = items
        .iter()
        .take(mapping.limit)
        .enumerate()
        .filter_map(|(index, item)| {
            let Some(latitude) = as_f64(get_nested_value(item, &mapping.latitude)) else {
                quarantine.note(index, "missing-or-invalid-latitude", item);
                return None;
            };
            let Some(longitude) = as_f64(get_nested_value(item, &mapping.longitude)) else {
                quarantine.note(index, "missing-or-invalid-longitude", item);
                return None;
            };
            if !valid_coordinates(latitude, longitude) {
                quarantine.note(index, "out-of-range-coordinates", item);
                return None;
            }
            let raw_id = as_string(get_nested_value(item, &mapping.id))
                .or_else(|| {
                    as_string(
                        mapping
                            .label
                            .as_ref()
                            .and_then(|path| get_nested_value(item, path.as_ref())),
                    )
                })
                .unwrap_or_else(|| index.to_string());
            let mut entity = GeoEntity::new(
                format!("{plugin_id}-{raw_id}"),
                plugin_id,
                latitude,
                longitude,
                parse_timestamp(
                    mapping
                        .timestamp
                        .as_ref()
                        .and_then(|path| get_nested_value(item, path.as_ref())),
                ),
            );
            entity.altitude = mapping
                .altitude
                .as_ref()
                .and_then(|path| as_f64(get_nested_value(item, path.as_ref())));
            entity.heading = mapping
                .heading
                .as_ref()
                .and_then(|path| as_f64(get_nested_value(item, path.as_ref())));
            entity.speed = mapping
                .speed
                .as_ref()
                .and_then(|path| as_f64(get_nested_value(item, path.as_ref())));
            entity.label = mapping
                .label
                .as_ref()
                .and_then(|path| as_string(get_nested_value(item, path.as_ref())));
            entity.properties = if mapping.properties.is_empty() {
                copy_properties(Some(item))
            } else {
                let mut properties = serde_json::Map::new();
                for (output_name, path) in &mapping.properties {
                    if let Some(value) = get_nested_value(item, path.as_ref()) {
                        properties.insert(output_name.to_string(), value.clone());
                    }
                }
                properties
            };
            Some(entity)
        })
        .collect::<Vec<_>>();
    if entities.is_empty() && quarantine.malformed_rows() > 0 {
        return Err(IngestError::Malformed(
            "all mapped JSON rows were malformed; preserving previous layer".into(),
        ));
    }
    Ok(entities)
}

fn first_coordinate_pair(value: &Value) -> Option<(f64, f64, Option<f64>)> {
    let array = value.as_array()?;
    if array.len() >= 2 {
        if let (Some(longitude), Some(latitude)) = (array[0].as_f64(), array[1].as_f64()) {
            return Some((longitude, latitude, array.get(2).and_then(Value::as_f64)));
        }
    }
    array.iter().find_map(first_coordinate_pair)
}

fn coordinate_bounds(value: &Value) -> Option<(f64, f64, f64, f64)> {
    let array = value.as_array()?;
    if array.len() >= 2 {
        if let (Some(longitude), Some(latitude)) = (array[0].as_f64(), array[1].as_f64()) {
            return Some((longitude, latitude, longitude, latitude));
        }
    }
    let mut bounds: Option<(f64, f64, f64, f64)> = None;
    for child in array {
        if let Some((min_lon, min_lat, max_lon, max_lat)) = coordinate_bounds(child) {
            bounds = Some(match bounds {
                None => (min_lon, min_lat, max_lon, max_lat),
                Some((a, b, c, d)) => (
                    a.min(min_lon),
                    b.min(min_lat),
                    c.max(max_lon),
                    d.max(max_lat),
                ),
            });
        }
    }
    bounds
}

fn representative_coordinate(
    value: &Value,
    is_point: bool,
) -> Option<(f64, f64, Option<f64>, bool)> {
    if let Some((longitude, latitude, altitude)) = first_coordinate_pair(value) {
        if is_point {
            return Some((longitude, latitude, altitude, false));
        }
        if let Some((min_lon, min_lat, max_lon, max_lat)) = coordinate_bounds(value) {
            return Some((
                (min_lon + max_lon) / 2.0,
                (min_lat + max_lat) / 2.0,
                altitude,
                true,
            ));
        }
        return Some((longitude, latitude, altitude, true));
    }
    None
}

pub fn parse_geojson_features(payload: &Value, plugin_id: &str, limit: usize) -> Vec<GeoEntity> {
    let Some(features) = payload.get("features").and_then(Value::as_array) else {
        return vec![];
    };
    features
        .iter()
        .take(limit)
        .enumerate()
        .filter_map(|(index, feature)| {
            let is_point = feature
                .pointer("/geometry/type")
                .and_then(Value::as_str)
                .is_some_and(|kind| kind == "Point");
            let (longitude, latitude, altitude, representative) =
                representative_coordinate(feature.pointer("/geometry/coordinates")?, is_point)?;
            if !valid_coordinates(latitude, longitude) {
                return None;
            }
            let properties = feature.get("properties").cloned().unwrap_or(Value::Null);
            let id = as_string(feature.get("id"))
                .or_else(|| as_string(properties.get("id")))
                .or_else(|| as_string(properties.get("mmsi")))
                .or_else(|| as_string(properties.get("trainNumber")))
                .or_else(|| as_string(properties.get("hex")))
                .or_else(|| as_string(properties.get("name")))
                .or_else(|| as_string(properties.get("title")))
                .unwrap_or_else(|| index.to_string());
            let timestamp = [
                "timestampExternal",
                "timestamp",
                "time",
                "date",
                "updated",
                "created",
                "pubDate",
            ]
            .iter()
            .find_map(|key| properties.get(key))
            .map(Some)
            .unwrap_or(None);
            let mut entity = GeoEntity::new(
                format!("{plugin_id}-{id}"),
                plugin_id,
                latitude,
                longitude,
                parse_timestamp(timestamp),
            );
            entity.altitude = altitude;
            entity.label = as_string(properties.get("name"))
                .or_else(|| as_string(properties.get("title")))
                .or_else(|| as_string(properties.get("event")))
                .or_else(|| as_string(properties.get("mmsi")))
                .or_else(|| as_string(properties.get("trainNumber")))
                .or_else(|| as_string(properties.get("hex")));
            entity.heading = ["heading", "track", "course", "cog", "bearing"]
                .iter()
                .find_map(|key| properties.get(key))
                .and_then(|value| as_f64(Some(value)));
            entity.speed = ["speed", "velocity", "gs", "ground_speed", "sog"]
                .iter()
                .find_map(|key| properties.get(key))
                .and_then(|value| as_f64(Some(value)));
            entity.properties = copy_properties(Some(&properties));
            if representative {
                entity
                    .properties
                    .insert("_representativePoint".into(), Value::Bool(true));
                if let Some(kind) = feature.pointer("/geometry/type").and_then(Value::as_str) {
                    entity
                        .properties
                        .insert("_geometryType".into(), Value::String(kind.to_owned()));
                }
            }
            Some(entity)
        })
        .collect()
}

#[derive(Debug, Clone)]
pub struct CsvRecordMapping {
    pub id: Cow<'static, str>,
    pub latitude: Cow<'static, str>,
    pub longitude: Cow<'static, str>,
    pub label: Option<Cow<'static, str>>,
    pub altitude: Option<Cow<'static, str>>,
    pub timestamp: Option<Cow<'static, str>>,
    pub limit: usize,
}

fn csv_value(raw: &str) -> Value {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Value::Null;
    }
    if let Ok(number) = trimmed.parse::<f64>() {
        if number.is_finite() {
            return Value::from(number);
        }
    }
    Value::String(trimmed.to_owned())
}

fn sniff_csv_delimiter(bytes: &[u8]) -> u8 {
    let sample = bytes
        .iter()
        .take(8192)
        .position(|byte| *byte == b'\n')
        .map(|end| &bytes[..end.min(8192)])
        .unwrap_or(&bytes[..bytes.len().min(8192)]);
    let comma = sample.iter().filter(|byte| **byte == b',').count();
    let semicolon = sample.iter().filter(|byte| **byte == b';').count();
    let tab = sample.iter().filter(|byte| **byte == b'\t').count();
    if semicolon > comma && semicolon >= tab {
        b';'
    } else if tab > comma && tab > semicolon {
        b'\t'
    } else {
        b','
    }
}

fn csv_reader(bytes: &[u8]) -> csv::Reader<&[u8]> {
    csv::ReaderBuilder::new()
        .delimiter(sniff_csv_delimiter(bytes))
        .from_reader(bytes)
}

pub fn parse_csv_records(
    bytes: &[u8],
    mapping: &CsvRecordMapping,
    plugin_id: &str,
) -> Result<Vec<GeoEntity>, IngestError> {
    let normalized_text = String::from_utf8_lossy(bytes);
    let mut reader = csv_reader(normalized_text.as_bytes());
    let headers = reader
        .headers()
        .map_err(|err| IngestError::Malformed(err.to_string()))?
        .clone();
    let mut entities = Vec::new();
    let mut quarantine = RowQuarantine::new(plugin_id);
    for (index, row) in reader.records().enumerate().take(mapping.limit) {
        let row = match row {
            Ok(row) => row,
            Err(error) => {
                quarantine.note_error(index, "csv-parse-error", error);
                continue;
            }
        };
        let mut object = Map::new();
        for (header, value) in headers.iter().zip(row.iter()) {
            object.insert(header.to_owned(), csv_value(value));
        }
        let item = Value::Object(object);
        let Some(latitude) = as_f64(item.get(mapping.latitude.as_ref())) else {
            quarantine.note(index, "missing-or-invalid-latitude", &item);
            continue;
        };
        let Some(longitude) = as_f64(item.get(mapping.longitude.as_ref())) else {
            quarantine.note(index, "missing-or-invalid-longitude", &item);
            continue;
        };
        if !valid_coordinates(latitude, longitude) {
            quarantine.note(index, "out-of-range-coordinates", &item);
            continue;
        }
        let raw_id = as_string(item.get(mapping.id.as_ref()))
            .or_else(|| {
                mapping
                    .label
                    .as_ref()
                    .and_then(|key| as_string(item.get(key.as_ref())))
            })
            .unwrap_or_else(|| index.to_string());
        let mut entity = GeoEntity::new(
            format!("{plugin_id}-{raw_id}"),
            plugin_id,
            latitude,
            longitude,
            parse_timestamp(
                mapping
                    .timestamp
                    .as_ref()
                    .and_then(|key| item.get(key.as_ref())),
            ),
        );
        entity.altitude = mapping
            .altitude
            .as_ref()
            .and_then(|key| as_f64(item.get(key.as_ref())));
        entity.label = mapping
            .label
            .as_ref()
            .and_then(|key| as_string(item.get(key.as_ref())));
        entity.properties = copy_properties(Some(&item));
        entities.push(entity);
    }
    if entities.is_empty() && quarantine.malformed_rows() > 0 {
        return Err(IngestError::Malformed(
            "all CSV rows were malformed; preserving previous layer".into(),
        ));
    }
    Ok(entities)
}

pub fn parse_arcgis_features(payload: &Value, plugin_id: &str, limit: usize) -> Vec<GeoEntity> {
    let Some(features) = payload.get("features").and_then(Value::as_array) else {
        return vec![];
    };
    features
        .iter()
        .take(limit)
        .enumerate()
        .filter_map(|(index, feature)| {
            if feature.get("geometry").is_some() && feature.get("properties").is_some() {
                return parse_geojson_features(
                    &serde_json::json!({"features":[feature]}),
                    plugin_id,
                    1,
                )
                .into_iter()
                .next();
            }
            let geometry = feature.get("geometry")?;
            let attributes = feature.get("attributes").unwrap_or(feature);
            let (latitude, longitude) = if let (Some(lat), Some(lon)) = (
                as_f64(geometry.get("y")).or_else(|| as_f64(geometry.get("latitude"))),
                as_f64(geometry.get("x")).or_else(|| as_f64(geometry.get("longitude"))),
            ) {
                (lat, lon)
            } else if let Some((lon, lat, _, _)) = geometry
                .get("points")
                .or_else(|| geometry.get("paths"))
                .or_else(|| geometry.get("rings"))
                .and_then(|coordinates| representative_coordinate(coordinates, false))
            {
                (lat, lon)
            } else {
                return None;
            };
            if !valid_coordinates(latitude, longitude) {
                return None;
            }
            let props = copy_properties(Some(attributes));
            let id = ["OBJECTID", "objectid", "id", "ID", "name", "Name", "NAME"]
                .iter()
                .find_map(|key| as_string(props.get(*key)))
                .unwrap_or_else(|| index.to_string());
            let timestamp = [
                "timestamp",
                "datetime",
                "date",
                "updated",
                "modified",
                "last_edited_date",
                "EditDate",
                "ModifiedOnDateTime",
                "FireDiscoveryDateTime",
                "ICS209ReportDateTime",
                "CreationDate",
                "lastupdate",
                "last_update",
            ]
            .iter()
            .find_map(|key| props.get(*key))
            .map(Some)
            .unwrap_or(None);
            let mut entity = GeoEntity::new(
                format!("{plugin_id}-{id}"),
                plugin_id,
                latitude,
                longitude,
                parse_timestamp(timestamp),
            );
            entity.label = [
                "name",
                "Name",
                "NAME",
                "title",
                "TITLE",
                "IncidentName",
                "site_name",
            ]
            .iter()
            .find_map(|key| as_string(props.get(*key)));
            entity.altitude = as_f64(geometry.get("z"));
            entity.properties = props;
            if geometry.get("x").is_none() {
                entity
                    .properties
                    .insert("_representativePoint".into(), Value::Bool(true));
                if let Some(kind) = payload.get("geometryType").and_then(Value::as_str) {
                    entity
                        .properties
                        .insert("_geometryType".into(), Value::String(kind.to_owned()));
                }
            }
            Some(entity)
        })
        .collect()
}

fn first_present<'a>(item: &'a Value, keys: &[&str]) -> Option<&'a Value> {
    keys.iter().find_map(|key| item.get(key))
}

fn coordinate_values(item: &Value) -> Option<(f64, f64)> {
    if let Some(object) = item.as_object() {
        let lower: std::collections::HashMap<String, &Value> = object
            .iter()
            .map(|(key, value)| (key.to_ascii_lowercase(), value))
            .collect();
        let lat_keys = ["latitude", "lat", "latitude_deg", "lat_deg", "y"];
        let lon_keys = [
            "longitude",
            "lon",
            "lng",
            "long",
            "longitude_deg",
            "lon_deg",
            "x",
        ];
        let lat = lat_keys
            .iter()
            .find_map(|key| as_f64(lower.get(*key).copied()));
        let lon = lon_keys
            .iter()
            .find_map(|key| as_f64(lower.get(*key).copied()));
        if let (Some(lat), Some(lon)) = (lat, lon) {
            return Some((lat, lon));
        }
        for nested_key in ["location", "geometry", "point", "coordinates", "position"] {
            if let Some(nested) = object.get(nested_key) {
                if let Some(pair) = coordinate_values(nested) {
                    return Some(pair);
                }
                if let Some((lon, lat, _)) =
                    nested.get("coordinates").and_then(first_coordinate_pair)
                {
                    return Some((lat, lon));
                }
            }
        }
    } else if let Some((lon, lat, _)) = first_coordinate_pair(item) {
        return Some((lat, lon));
    }
    None
}

fn likely_geo_array(value: &Value) -> Option<&Vec<Value>> {
    let array = value.as_array()?;
    if array
        .iter()
        .take(5)
        .any(|item| coordinate_values(item).is_some())
    {
        return Some(array);
    }
    None
}

fn find_geo_array<'a>(value: &'a Value, depth: usize) -> Option<&'a Vec<Value>> {
    if depth > 5 {
        return None;
    }
    if let Some(array) = likely_geo_array(value) {
        return Some(array);
    }
    if let Some(object) = value.as_object() {
        for key in [
            "results",
            "data",
            "features",
            "records",
            "items",
            "stations",
            "locations",
            "states",
            "ac",
            "rows",
            "response",
        ] {
            if let Some(nested) = object.get(key) {
                if let Some(array) = find_geo_array(nested, depth + 1) {
                    return Some(array);
                }
            }
        }
        return object
            .values()
            .find_map(|nested| find_geo_array(nested, depth + 1));
    }
    None
}

pub fn parse_auto_json(payload: &Value, plugin_id: &str, limit: usize) -> Vec<GeoEntity> {
    let Some(items) = find_geo_array(payload, 0) else {
        return vec![];
    };
    items
        .iter()
        .take(limit)
        .enumerate()
        .filter_map(|(index, item)| {
            let (latitude, longitude) = coordinate_values(item)?;
            if !valid_coordinates(latitude, longitude) {
                return None;
            }
            let props = copy_properties(Some(item));
            let id = first_present(
                item,
                &[
                    "id", "ID", "objectid", "OBJECTID", "uuid", "guid", "hex", "ident",
                ],
            )
            .and_then(|value| as_string(Some(value)))
            .or_else(|| {
                first_present(item, &["name", "title", "label", "flight", "callsign"])
                    .and_then(|value| as_string(Some(value)))
            })
            .unwrap_or_else(|| index.to_string());
            let mut entity = GeoEntity::new(
                format!("{plugin_id}-{id}"),
                plugin_id,
                latitude,
                longitude,
                parse_timestamp(first_present(
                    item,
                    &[
                        "timestamp",
                        "time",
                        "updated",
                        "updated_at",
                        "created",
                        "created_at",
                        "date",
                        "datetime",
                        "last_seen",
                        "lastconnected",
                        "last_connected",
                    ],
                )),
            );
            entity.label = first_present(item, &["name", "title", "label", "flight", "callsign"])
                .and_then(|value| as_string(Some(value)));
            entity.altitude = first_present(
                item,
                &[
                    "altitude",
                    "alt",
                    "alt_baro",
                    "alt_geom",
                    "elevation",
                    "elevation_m",
                ],
            )
            .and_then(|value| as_f64(Some(value)));
            entity.heading = first_present(item, &["heading", "track", "course", "bearing"])
                .and_then(|value| as_f64(Some(value)));
            entity.speed = first_present(item, &["speed", "velocity", "gs", "ground_speed"])
                .and_then(|value| as_f64(Some(value)));
            entity.properties = props;
            Some(entity)
        })
        .collect()
}

pub fn parse_auto_csv(
    bytes: &[u8],
    plugin_id: &str,
    limit: usize,
) -> Result<Vec<GeoEntity>, IngestError> {
    let normalized_text = String::from_utf8_lossy(bytes);
    let mut reader = csv_reader(normalized_text.as_bytes());
    let headers = reader
        .headers()
        .map_err(|err| IngestError::Malformed(err.to_string()))?
        .clone();
    let normalized: Vec<String> = headers
        .iter()
        .map(|header| header.trim().to_ascii_lowercase())
        .collect();
    let find = |candidates: &[&str]| {
        normalized
            .iter()
            .position(|header| candidates.contains(&header.as_str()))
    };
    let Some(lat_index) = find(&["latitude", "lat", "latitude_deg", "lat_deg", "y"]) else {
        return Ok(vec![]);
    };
    let Some(lon_index) = find(&[
        "longitude",
        "lon",
        "lng",
        "long",
        "longitude_deg",
        "lon_deg",
        "x",
    ]) else {
        return Ok(vec![]);
    };
    let id_index = find(&["id", "objectid", "uuid", "guid", "ident"]);
    let label_index = find(&["name", "title", "label", "site_name", "station"]);
    let altitude_index = find(&[
        "altitude",
        "alt",
        "elevation",
        "elevation_m",
        "elevation_ft",
    ]);
    let time_index = find(&[
        "timestamp",
        "time",
        "date",
        "datetime",
        "updated",
        "updated_at",
    ]);
    let mut entities = Vec::new();
    let mut quarantine = RowQuarantine::new(plugin_id);
    for (index, row) in reader.records().enumerate().take(limit) {
        let row = match row {
            Ok(row) => row,
            Err(error) => {
                quarantine.note_error(index, "csv-parse-error", error);
                continue;
            }
        };
        let Some(latitude) = row
            .get(lat_index)
            .and_then(|value| value.trim().parse::<f64>().ok())
        else {
            quarantine.note(
                index,
                "missing-or-invalid-latitude",
                &json!({"row": row.iter().collect::<Vec<_>>()}),
            );
            continue;
        };
        let Some(longitude) = row
            .get(lon_index)
            .and_then(|value| value.trim().parse::<f64>().ok())
        else {
            quarantine.note(
                index,
                "missing-or-invalid-longitude",
                &json!({"row": row.iter().collect::<Vec<_>>()}),
            );
            continue;
        };
        if !valid_coordinates(latitude, longitude) {
            quarantine.note(
                index,
                "out-of-range-coordinates",
                &json!({"row": row.iter().collect::<Vec<_>>()}),
            );
            continue;
        }
        let raw_id = id_index
            .and_then(|position| row.get(position))
            .filter(|value| !value.trim().is_empty())
            .or_else(|| label_index.and_then(|position| row.get(position)))
            .unwrap_or("row");
        let mut entity = GeoEntity::new(
            format!("{plugin_id}-{raw_id}-{index}"),
            plugin_id,
            latitude,
            longitude,
            time_index
                .and_then(|position| row.get(position))
                .and_then(parse_timestamp_str)
                .unwrap_or_else(Utc::now),
        );
        entity.label = label_index
            .and_then(|position| row.get(position))
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned);
        entity.altitude = altitude_index
            .and_then(|position| row.get(position))
            .and_then(|value| value.trim().parse::<f64>().ok());
        let mut properties = Map::new();
        for (position, header) in headers.iter().enumerate() {
            if let Some(value) = row.get(position) {
                properties.insert(header.to_owned(), csv_value(value));
            }
        }
        entity.properties = properties;
        entities.push(entity);
    }
    if entities.is_empty() && quarantine.malformed_rows() > 0 {
        return Err(IngestError::Malformed(
            "all CSV rows were malformed; preserving previous layer".into(),
        ));
    }
    Ok(entities)
}

pub fn parse_json_bytes(
    bytes: &[u8],
    plugin_id: &str,
    format: &str,
    mapping: Option<&JsonRecordMapping>,
    limit: usize,
) -> Result<Vec<GeoEntity>, IngestError> {
    let payload: Value = serde_json::from_slice(bytes)
        .map_err(|err| IngestError::Malformed(format!("invalid JSON payload: {err}")))?;
    let entities = match format {
        "geojson" | "application/geo+json" => parse_geojson_features(&payload, plugin_id, limit),
        "arcgis" | "arcgis-json" | "esri-json" => parse_arcgis_features(&payload, plugin_id, limit),
        "json-mapped" => mapping
            .map(|mapping| parse_json_records(&payload, mapping, plugin_id))
            .transpose()?
            .unwrap_or_default(),
        _ => parse_auto_json(&payload, plugin_id, limit),
    };
    Ok(entities)
}

pub fn parser_error(error: impl std::fmt::Display) -> IngestError {
    IngestError::Malformed(error.to_string())
}

#[cfg(test)]
mod tests {

    #[tokio::test]
    async fn host_rate_limiter_spaces_same_host_requests() {
        // unique host per test run — the limiter registry is process-wide
        let host = format!(
            "rate-limit-test-{}.example.com",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        );
        let url = format!("https://{host}/feed");
        let started = tokio::time::Instant::now();
        wait_for_host_slot(&url).await;
        wait_for_host_slot(&url).await;
        wait_for_host_slot(&url).await;
        let elapsed = started.elapsed();
        // three sequential slots at the default 500ms spacing must take >= 1s
        assert!(
            elapsed >= std::time::Duration::from_millis(900),
            "same-host slots were not serialized: {elapsed:?}"
        );
    }

    #[tokio::test]
    async fn host_rate_limiter_does_not_couple_distinct_hosts() {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let first = format!("https://host-a-{nonce}.example.com/feed");
        let second = format!("https://host-b-{nonce}.example.com/feed");
        let started = tokio::time::Instant::now();
        wait_for_host_slot(&first).await;
        wait_for_host_slot(&second).await;
        assert!(
            started.elapsed() < std::time::Duration::from_millis(450),
            "distinct hosts must not wait on each other"
        );
    }
    use super::*;
    use serde_json::json;

    #[test]
    fn arcgis_parser_reads_points_and_timestamps() {
        let payload = json!({"features":[{"attributes":{"OBJECTID":7,"IncidentName":"Test Fire","ModifiedOnDateTime":1_700_000_000_000_i64},"geometry":{"x":-120.5,"y":40.25}}]});
        let entities = parse_arcgis_features(&payload, "test.arcgis", 10);
        assert_eq!(entities.len(), 1);
        assert_eq!(entities[0].id, "test.arcgis-7");
        assert_eq!(entities[0].latitude, 40.25);
        assert_eq!(entities[0].longitude, -120.5);
        assert_eq!(entities[0].label.as_deref(), Some("Test Fire"));
    }

    #[test]
    fn auto_json_detects_nested_result_coordinates() {
        let payload = json!({"response":{"results":[{"id":"a","name":"Station","latitude":"10.5","longitude":"-20.25"}]}});
        let entities = parse_auto_json(&payload, "test.auto", 10);
        assert_eq!(entities.len(), 1);
        assert_eq!(entities[0].latitude, 10.5);
        assert_eq!(entities[0].longitude, -20.25);
    }

    #[test]
    fn auto_csv_detects_common_coordinate_headers() {
        let csv = b"id,name,latitude_deg,longitude_deg,elevation_ft\n1,Test,10.5,-20.25,100\n";
        let entities = parse_auto_csv(csv, "test.csv", 10).unwrap();
        assert_eq!(entities.len(), 1);
        assert_eq!(entities[0].label.as_deref(), Some("Test"));
        assert_eq!(entities[0].altitude, Some(100.0));
    }

    #[test]
    fn auto_csv_detects_semicolon_coordinate_headers() {
        let csv = b"id;name;latitude;longitude\n1;Test;10.5;-20.25\n";
        let entities = parse_auto_csv(csv, "test.csv", 10).unwrap();
        assert_eq!(entities.len(), 1);
        assert_eq!(entities[0].latitude, 10.5);
        assert_eq!(entities[0].longitude, -20.25);
    }

    #[tokio::test]
    async fn http_errors_redact_declared_secret_values() {
        let manifest = builtin_manifest(
            "test.secret-source",
            "Secret Source",
            "redaction test",
            PluginCategory::Custom,
            "http://127.0.0.1:1/hidden",
            60_000,
            "auto-json",
            "#ffffff",
            10,
        );
        let parser: BytesParser = Arc::new(|_| Ok(Vec::new()));
        let source = HttpSource::new(
            "http://127.0.0.1:1/hidden?apikey=sekret-token-123",
            manifest,
            parser,
        )
        .with_secret_values(["sekret-token-123".to_string()]);
        let error = source
            .fetch_bytes("http://127.0.0.1:1/hidden?apikey=sekret-token-123")
            .await
            .unwrap_err();
        let text = error.to_string();
        assert!(
            !text.contains("sekret-token-123"),
            "secret value leaked into error text: {text}"
        );
        assert!(text.contains("[redacted]"));
    }

    #[test]
    fn sources_without_declared_secrets_keep_plain_errors() {
        let parser: BytesParser = Arc::new(|_| Ok(Vec::new()));
        let manifest = builtin_manifest(
            "test.plain-source",
            "Plain Source",
            "redaction test",
            PluginCategory::Custom,
            "http://127.0.0.1:1/plain",
            60_000,
            "auto-json",
            "#ffffff",
            10,
        );
        let source = HttpSource::new("http://127.0.0.1:1/plain", manifest, parser);
        assert!(source.secret_values.is_empty());
        assert_eq!(
            HttpSource::redact_secret_values("url has sekret-x inside", &["sekret-x".to_string()]),
            "url has [redacted] inside"
        );
    }
}

#[cfg(test)]
mod url_template_tests {
    use super::*;

    #[test]
    fn rendered_templates_roll_forward() {
        let rendered = render_url_template("https://example.test/{year}/data").into_owned();
        assert!(!rendered.contains("{year}"));
        let unchanged = render_url_template("https://example.test/data");
        assert!(matches!(unchanged, Cow::Borrowed(_)));
    }

    #[test]
    fn malformed_auto_csv_rows_are_quarantined_without_poisoning_valid_rows() {
        let _guard = crate::quarantine::quarantine_test_lock().lock().unwrap();
        let dir = std::env::temp_dir().join(format!(
            "wwv-csv-quarantine-test-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::env::set_var("WWV_INGEST_QUARANTINE_DIR", &dir);
        std::env::set_var("WWV_INGEST_QUARANTINE_MODE", "row");
        let csv = b"latitude,longitude,name\nbad,8.0,poison\n50.0,8.0,valid\n";
        let entities = parse_auto_csv(csv, "earth.quarantine-test", 10).unwrap();
        assert_eq!(entities.len(), 1);
        assert_eq!(entities[0].label.as_deref(), Some("valid"));
        let file = std::fs::read_dir(dir.join("earth.quarantine-test"))
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path();
        let content = std::fs::read_to_string(file).unwrap();
        assert!(content.contains("missing-or-invalid-latitude"));
        assert!(content.contains("poison"));
        std::env::remove_var("WWV_INGEST_QUARANTINE_DIR");
        std::env::remove_var("WWV_INGEST_QUARANTINE_MODE");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn fully_malformed_auto_csv_fails_instead_of_replacing_layer_with_empty_success() {
        let csv = b"latitude,longitude,name\nbad,8.0,poison\nworse,9.0,poison-two\n";
        let error = parse_auto_csv(csv, "earth.fully-malformed-test", 10).unwrap_err();
        assert!(error.to_string().contains("preserving previous layer"));
    }

    #[test]
    fn parses_offset_timestamp_without_seconds() {
        let parsed = parse_timestamp_str("2026-11-06T10:45+11:00").unwrap();
        assert_eq!(parsed.to_rfc3339(), "2026-11-05T23:45:00+00:00");
    }

    #[test]
    fn elexon_generation_payload_requires_rows_from_requested_utc_date() {
        let date = NaiveDate::from_ymd_opt(2026, 11, 28).unwrap();
        let rollover_only = br#"{"data":[{"startTime":"2026-11-27T23:55:00Z"}]}"#;
        let current_day = br#"{"data":[{"startTime":"2026-11-28T00:00:00Z"}]}"#;
        assert!(!elexon_generation_payload_has_rows_for_date(
            rollover_only,
            date
        ));
        assert!(elexon_generation_payload_has_rows_for_date(
            current_day,
            date
        ));
    }
}
