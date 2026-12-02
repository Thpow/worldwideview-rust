use chrono::{DateTime, Duration, Utc};
use futures_util::future::join_all;
use roxmltree::Node;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, RwLock};
use wwv_broker::TradeSignal;
use wwv_core::GeoEntity;

use crate::state::AppState;

const DEFAULT_REFRESH_SECONDS: u64 = 120;

pub type SharedAiIntelligence = Arc<RwLock<AiIntelligenceSnapshot>>;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct AiIntelligenceSnapshot {
    #[serde(with = "wwv_core::serde_millis::option_datetime")]
    pub generated_at: Option<DateTime<Utc>>,
    pub status: String,
    pub quotes: Vec<MarketQuote>,
    pub news: Vec<NewsItem>,
    pub world_events: Vec<WorldEvent>,
    pub correlations: Vec<EventCorrelation>,
    pub option_signals: Vec<OptionSignal>,
    pub errors: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MarketQuote {
    pub symbol: String,
    pub name: String,
    pub sector: String,
    pub price: f64,
    pub change_percent: f64,
    pub volume: Option<f64>,
    #[serde(with = "wwv_core::serde_millis::option_datetime")]
    pub timestamp: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewsItem {
    pub id: String,
    pub source: String,
    pub title: String,
    pub summary: String,
    pub link: String,
    #[serde(with = "wwv_core::serde_millis::datetime")]
    pub published_at: DateTime<Utc>,
    pub topics: Vec<String>,
    pub impacted_assets: Vec<String>,
    pub impacted_sectors: Vec<String>,
    pub directional_score: f64,
    pub impact_score: f64,
    /// Per-asset directional contribution, keyed by asset symbol. Roundup
    /// items can cover topics with opposing directions (oil supply shock +
    /// chip investigation); a single scalar nets them and then applies that
    /// net-zero to every impacted asset. Falls back to directional_score
    /// when absent.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub asset_directions: BTreeMap<String, f64>,
    /// True when the feed item carried no usable date — parse_feed stamps
    /// such items with the poll time, which would keep them fresh forever
    /// on every repoll. Aggregation skips them.
    #[serde(default)]
    pub undated: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorldEvent {
    pub entity_id: String,
    pub plugin_id: String,
    pub label: String,
    pub latitude: f64,
    pub longitude: f64,
    #[serde(with = "wwv_core::serde_millis::datetime")]
    pub timestamp: DateTime<Utc>,
    pub kind: String,
    pub severity: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EventCorrelation {
    pub news_id: String,
    pub news_title: String,
    pub entity_id: String,
    pub entity_label: String,
    pub plugin_id: String,
    pub reason: String,
    pub strength: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OptionSignal {
    pub id: String,
    pub underlying: String,
    pub direction: String,
    pub strategy: String,
    pub confidence: f64,
    pub score: f64,
    #[serde(with = "wwv_core::serde_millis::datetime")]
    pub generated_at: DateTime<Utc>,
    pub timeframe_days: u32,
    pub thesis: String,
    pub catalysts: Vec<String>,
    pub correlated_events: Vec<String>,
    pub risk_notes: Vec<String>,
    pub evidence: Vec<EvidenceLink>,
    pub market_confirmation: String,
    pub robinhood_intent: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EvidenceLink {
    pub news_id: String,
    pub source: String,
    pub title: String,
    pub link: String,
    #[serde(with = "wwv_core::serde_millis::datetime")]
    pub published_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
struct SymbolProfile {
    symbol: &'static str,
    name: &'static str,
    sector: &'static str,
}

fn symbol_profiles() -> Vec<SymbolProfile> {
    vec![
        SymbolProfile {
            symbol: "SPY",
            name: "S&P 500 ETF",
            sector: "broad-market",
        },
        SymbolProfile {
            symbol: "QQQ",
            name: "Nasdaq 100 ETF",
            sector: "technology",
        },
        SymbolProfile {
            symbol: "IWM",
            name: "Russell 2000 ETF",
            sector: "small-cap",
        },
        SymbolProfile {
            symbol: "SMH",
            name: "Semiconductor ETF",
            sector: "semiconductors",
        },
        SymbolProfile {
            symbol: "XLK",
            name: "Technology Sector ETF",
            sector: "technology",
        },
        SymbolProfile {
            symbol: "XLE",
            name: "Energy Sector ETF",
            sector: "energy",
        },
        SymbolProfile {
            symbol: "USO",
            name: "Crude Oil ETF",
            sector: "energy",
        },
        SymbolProfile {
            symbol: "XLF",
            name: "Financial Sector ETF",
            sector: "financials",
        },
        SymbolProfile {
            symbol: "XLV",
            name: "Health Care Sector ETF",
            sector: "healthcare",
        },
        SymbolProfile {
            symbol: "XLI",
            name: "Industrial Sector ETF",
            sector: "industrials",
        },
        SymbolProfile {
            symbol: "ITA",
            name: "Aerospace & Defense ETF",
            sector: "defense",
        },
        SymbolProfile {
            symbol: "JETS",
            name: "Airlines ETF",
            sector: "airlines",
        },
        SymbolProfile {
            symbol: "GLD",
            name: "Gold ETF",
            sector: "precious-metals",
        },
        SymbolProfile {
            symbol: "SLV",
            name: "Silver ETF",
            sector: "precious-metals",
        },
        SymbolProfile {
            symbol: "TLT",
            name: "20+ Year Treasury ETF",
            sector: "rates",
        },
        SymbolProfile {
            symbol: "HYG",
            name: "High Yield Bond ETF",
            sector: "credit",
        },
        SymbolProfile {
            symbol: "UUP",
            name: "US Dollar ETF",
            sector: "currency",
        },
        SymbolProfile {
            symbol: "DBA",
            name: "Agriculture ETF",
            sector: "agriculture",
        },
        SymbolProfile {
            symbol: "XLP",
            name: "Consumer Staples ETF",
            sector: "consumer-staples",
        },
        SymbolProfile {
            symbol: "XLU",
            name: "Utilities ETF",
            sector: "utilities",
        },
        SymbolProfile {
            symbol: "XLB",
            name: "Materials ETF",
            sector: "materials",
        },
        SymbolProfile {
            symbol: "XLRE",
            name: "Real Estate ETF",
            sector: "real-estate",
        },
        SymbolProfile {
            symbol: "XLY",
            name: "Consumer Discretionary ETF",
            sector: "consumer-discretionary",
        },
        SymbolProfile {
            symbol: "XLC",
            name: "Communications ETF",
            sector: "communications",
        },
        SymbolProfile {
            symbol: "KRE",
            name: "Regional Banks ETF",
            sector: "regional-banks",
        },
        SymbolProfile {
            symbol: "XBI",
            name: "Biotech ETF",
            sector: "biotech",
        },
        SymbolProfile {
            symbol: "XOP",
            name: "Oil & Gas Exploration ETF",
            sector: "energy-exploration",
        },
        SymbolProfile {
            symbol: "URA",
            name: "Uranium & Nuclear ETF",
            sector: "uranium",
        },
        SymbolProfile {
            symbol: "TAN",
            name: "Solar ETF",
            sector: "solar",
        },
        SymbolProfile {
            symbol: "COPX",
            name: "Copper Miners ETF",
            sector: "copper",
        },
        SymbolProfile {
            symbol: "LQD",
            name: "Investment Grade Credit ETF",
            sector: "credit-ig",
        },
        SymbolProfile {
            symbol: "TIP",
            name: "Inflation-Protected Treasuries ETF",
            sector: "inflation-protected",
        },
    ]
}

struct ImpactRule {
    topic: &'static str,
    keywords: &'static [&'static str],
    assets: &'static [&'static str],
    sectors: &'static [&'static str],
    direction: i8,
    weight: f64,
    /// Equity-momentum themes where scandal/regulatory-risk headlines invert
    /// the asset impact. Supply-side commodities stay false: sanctions/bans
    /// on a producer REMOVE supply and are price-bullish, not bearish.
    sentiment_flip: bool,
}

fn impact_rules() -> Vec<ImpactRule> {
    vec![
        ImpactRule {
            topic: "oil-supply",
            keywords: &[
                "oil",
                "crude",
                "opec",
                "refinery",
                "strait of hormuz",
                "fuel supply",
            ],
            assets: &["USO", "XLE"],
            sectors: &["energy"],
            direction: 1,
            weight: 3.0,
            sentiment_flip: false,
        },
        ImpactRule {
            topic: "geopolitical-conflict",
            keywords: &[
                "war",
                "missile",
                "military strike",
                "invasion",
                "conflict",
                "attack",
                "ceasefire",
            ],
            assets: &["ITA", "GLD", "SPY"],
            sectors: &["defense", "precious-metals", "broad-market"],
            direction: 0,
            weight: 3.0,
            sentiment_flip: false,
        },
        ImpactRule {
            topic: "shipping-disruption",
            keywords: &[
                "red sea",
                "suez",
                "panama canal",
                "shipping",
                "cargo",
                "port strike",
                "container",
            ],
            assets: &["XLI", "JETS", "USO"],
            sectors: &["industrials", "airlines", "energy"],
            direction: 0,
            weight: 2.2,
            sentiment_flip: false,
        },
        ImpactRule {
            topic: "fed-rates",
            keywords: &[
                "federal reserve",
                "fed",
                "interest rate",
                "rate cut",
                "rate hike",
                "inflation",
                "cpi",
                "jobs report",
                "payrolls",
            ],
            assets: &["TLT", "SPY", "UUP", "HYG"],
            sectors: &["rates", "broad-market", "currency", "credit"],
            direction: 0,
            weight: 2.7,
            sentiment_flip: false,
        },
        ImpactRule {
            topic: "ai-semiconductors",
            keywords: &[
                "artificial intelligence",
                "ai chip",
                "semiconductor",
                "nvidia",
                "chip export",
                "datacenter",
                "data center",
            ],
            assets: &["SMH", "QQQ", "XLK"],
            sectors: &["semiconductors", "technology"],
            direction: 1,
            weight: 2.4,
            sentiment_flip: true,
        },
        ImpactRule {
            topic: "china-trade",
            keywords: &[
                "china",
                "tariff",
                "trade war",
                "export control",
                "sanctions",
            ],
            assets: &["SMH", "XLI", "QQQ"],
            sectors: &["semiconductors", "industrials", "technology"],
            direction: 0,
            weight: 2.3,
            sentiment_flip: false,
        },
        ImpactRule {
            topic: "bank-credit",
            keywords: &[
                "credit spread",
                "credit default",
                "liquidity crunch",
                "debt ceiling",
            ],
            assets: &["XLF", "HYG", "SPY"],
            sectors: &["financials", "credit", "broad-market"],
            direction: -1,
            weight: 2.5,
            sentiment_flip: false,
        },
        ImpactRule {
            topic: "natural-disaster",
            keywords: &[
                "hurricane",
                "earthquake",
                "wildfire",
                "flood",
                "typhoon",
                "cyclone",
            ],
            assets: &["XLE", "XLI", "SPY"],
            sectors: &["energy", "industrials", "broad-market"],
            direction: 0,
            weight: 2.0,
            sentiment_flip: false,
        },
        ImpactRule {
            topic: "food-agriculture",
            keywords: &[
                "drought",
                "crop",
                "wheat",
                "corn",
                "food shortage",
                "agriculture",
            ],
            assets: &["DBA"],
            sectors: &["agriculture"],
            direction: 1,
            weight: 2.0,
            sentiment_flip: false,
        },
        ImpactRule {
            topic: "health-pharma",
            keywords: &[
                "fda",
                "vaccine",
                "drug approval",
                "health emergency",
                "pandemic",
                "virus",
            ],
            assets: &["XLV", "SPY"],
            sectors: &["healthcare", "broad-market"],
            direction: 0,
            weight: 2.0,
            sentiment_flip: false,
        },
        ImpactRule {
            topic: "ai-power-demand",
            keywords: &[
                "datacenter",
                "data center",
                "nuclear power",
                "electricity demand",
                "power grid",
                "small modular reactor",
            ],
            assets: &["URA", "XLU"],
            sectors: &["uranium", "utilities"],
            direction: 1,
            weight: 2.4,
            sentiment_flip: true,
        },
        ImpactRule {
            topic: "semiconductor-cycle",
            keywords: &[
                "taiwan",
                "tsmc",
                "chip export",
                "export controls",
                "semiconductor shortage",
                "nvidia",
            ],
            assets: &["SMH", "QQQ", "XLK"],
            sectors: &["semiconductors", "technology"],
            direction: 0,
            weight: 2.6,
            sentiment_flip: false,
        },
        ImpactRule {
            topic: "banking-stress",
            keywords: &[
                "regional bank",
                "bank failure",
                "deposit outflow",
                "bank run",
                "fdic",
                "credit tightening",
            ],
            assets: &["KRE", "XLF", "LQD"],
            sectors: &["regional-banks", "financials", "credit-ig"],
            direction: 0,
            weight: 2.8,
            sentiment_flip: false,
        },
        ImpactRule {
            topic: "real-estate-rates",
            keywords: &[
                "housing",
                "mortgage rate",
                "home sales",
                "commercial real estate",
                "foreclosure",
            ],
            assets: &["XLRE", "KRE", "XLB"],
            sectors: &["real-estate", "regional-banks", "materials"],
            direction: 0,
            weight: 2.0,
            sentiment_flip: false,
        },
        ImpactRule {
            topic: "consumer-spending",
            keywords: &[
                "retail sales",
                "consumer spending",
                "consumer confidence",
                "holiday sales",
                "walmart",
                "credit card delinquency",
            ],
            assets: &["XLY", "XLP", "SPY"],
            sectors: &["consumer-discretionary", "consumer-staples", "broad-market"],
            direction: 0,
            weight: 2.0,
            sentiment_flip: false,
        },
        ImpactRule {
            topic: "metals-supply-shock",
            keywords: &[
                "copper shortage",
                "shortage of copper",
                "metal shortage",
                "metal supply disruption",
                "metals supply disruption",
                "copper supply disruption",
                "mining strike",
                "mine closure",
            ],
            assets: &["COPX", "XLB"],
            sectors: &["copper", "materials"],
            direction: 1,
            weight: 2.2,
            sentiment_flip: false,
        },
        ImpactRule {
            topic: "inflation-hedging",
            keywords: &[
                "cpi",
                "inflation expectation",
                "breakeven",
                "price pressure",
                "wage growth",
            ],
            assets: &["TIP", "GLD"],
            sectors: &["inflation-protected", "precious-metals"],
            direction: 0,
            weight: 2.3,
            sentiment_flip: false,
        },
        ImpactRule {
            topic: "cybersecurity",
            keywords: &[
                "cyberattack",
                "ransomware",
                "data breach",
                "hackers",
                "outage",
            ],
            assets: &["QQQ", "XLK", "SPY"],
            sectors: &["technology", "broad-market"],
            direction: 0,
            weight: 1.8,
            sentiment_flip: false,
        },
    ]
}

fn default_feeds() -> Vec<(&'static str, &'static str)> {
    vec![
        ("BBC World", "https://feeds.bbci.co.uk/news/world/rss.xml"),
        ("CNBC Top News", "https://www.cnbc.com/id/100003114/device/rss/rss.html"),
        ("CNBC Finance", "https://www.cnbc.com/id/10000664/device/rss/rss.html"),
        ("Federal Reserve", "https://www.federalreserve.gov/feeds/press_all.xml"),
        ("SEC Press", "https://www.sec.gov/news/pressreleases.rss"),
        ("Google Markets", "https://news.google.com/rss/search?q=markets%20oil%20federal%20reserve%20stocks&hl=en-US&gl=US&ceid=US:en"),
        ("Google Geopolitics", "https://news.google.com/rss/search?q=war%20sanctions%20shipping%20energy%20economy&hl=en-US&gl=US&ceid=US:en"),
        ("MarketWatch", "https://feeds.marketwatch.com/marketwatch/topstories/"),
    ]
}

fn stable_hash(text: &str) -> String {
    let digest = Sha256::digest(text.as_bytes());
    hex::encode(digest)[..16].to_owned()
}

fn strip_html(value: &str) -> String {
    let mut output = String::with_capacity(value.len());
    let mut in_tag = false;
    for ch in value.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => output.push(ch),
            _ => {}
        }
    }
    output
        .replace("&nbsp;", " ")
        .replace("&amp;", "&")
        .replace("&quot;", "\"")
        .replace("&#039;", "'")
        .replace("&apos;", "'")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn child_text(node: &Node<'_, '_>, names: &[&str]) -> Option<String> {
    node.children()
        .find(|child| names.contains(&child.tag_name().name()))
        .and_then(|child| child.text())
        .map(strip_html)
        .filter(|text| !text.is_empty())
}

fn parse_date(value: Option<String>) -> Option<DateTime<Utc>> {
    let value = value?;
    DateTime::parse_from_rfc2822(&value)
        .or_else(|_| DateTime::parse_from_rfc3339(&value))
        .map(|date| date.with_timezone(&Utc))
        .ok()
}

/// True when the text describes a risk event as favorably resolved.
///
/// Proximity- and clause-based rather than phrase enumeration: a resolution
/// root counts only when no negation root appears in the same clause within
/// ~40 characters before or ~20 after it. This structurally covers
/// paraphrases ("denies motion to dismiss", "the dismissal was denied")
/// while unrelated negations in other clauses ("refused to comment",
/// plaintiffs having once "rejected the settlement") do not veto a genuine
/// resolution — phrase-list approaches regress on every new paraphrase.
fn text_resolves_risk(text: &str) -> bool {
    const RESOLUTION_ROOTS: &[&str] = &[
        "dismiss",
        "acquit",
        "exonerat",
        "cleared of",
        "charges dropped",
        "wins dismissal",
    ];
    const NEGATION_ROOTS: &[&str] = &["refus", "deni", "deny", "reject", "fails to"];
    // Abbreviations whose periods are not clause boundaries.
    const ABBREVIATIONS: &[&str] = &[
        "inc", "corp", "ltd", "llc", "plc", "co", "u.s", "u.k", "no", "vs", "mr", "dr", "st",
    ];

    fn floor_boundary(text: &str, mut idx: usize) -> usize {
        while idx > 0 && !text.is_char_boundary(idx) {
            idx -= 1;
        }
        idx
    }
    fn ceil_boundary(text: &str, mut idx: usize) -> usize {
        while idx < text.len() && !text.is_char_boundary(idx) {
            idx += 1;
        }
        idx
    }
    // Last clause-boundary punctuation in `window`, skipping abbreviation periods.
    fn clause_boundary(window: &str) -> Option<usize> {
        let mut search = window.len();
        while let Some(pos) = window[..search].rfind(['.', ';', '!', '?', '\n']) {
            if window.as_bytes()[pos] == b'.' && ABBREVIATIONS.contains(&word_before(window, pos)) {
                search = pos;
                continue;
            }
            return Some(pos);
        }
        None
    }

    for root in RESOLUTION_ROOTS {
        let mut start = 0usize;
        while let Some(pos) = text[start..].find(root) {
            let abs = start + pos;
            let before_start = floor_boundary(text, abs.saturating_sub(40));
            let before_full = &text[before_start..abs];
            let before = match clause_boundary(before_full) {
                Some(boundary) => &before_full[boundary + 1..],
                None => before_full,
            };
            let after_start = abs + root.len();
            let after_end = ceil_boundary(text, (after_start + 20).min(text.len()));
            let after_full = &text[after_start..after_end];
            // Symmetric clause scope: a denial in the NEXT clause does not
            // negate this clause's resolution.
            let after = match after_full.find(['.', ';', '!', '?']) {
                Some(boundary) if !before_is_abbreviation(after_full, boundary) => {
                    &after_full[..boundary]
                }
                _ => after_full,
            };
            let negated = NEGATION_ROOTS
                .iter()
                .any(|neg| before.contains(neg) || after.contains(neg));
            if !negated {
                return true;
            }
            start = abs + root.len();
        }
    }
    false
}

/// The alphanumeric word immediately before `pos`, or "" when the preceding
/// character is non-alphanumeric. Char-boundary safe: byte offsets only ever
/// advance by full characters, so multi-byte input (curly quotes, accents,
/// emoji) cannot panic the slicing.
fn word_before(text: &str, pos: usize) -> &str {
    let mut word_start = 0;
    let mut in_word = false;
    for (i, c) in text[..pos].char_indices() {
        if c.is_alphanumeric() {
            if !in_word {
                word_start = i;
                in_word = true;
            }
        } else {
            in_word = false;
        }
    }
    if in_word {
        &text[word_start..pos]
    } else {
        ""
    }
}

fn before_is_abbreviation(text: &str, dot_pos: usize) -> bool {
    const ABBREVIATIONS: &[&str] = &[
        "inc", "corp", "ltd", "llc", "plc", "co", "u.s", "u.k", "no", "vs", "mr", "dr", "st",
    ];
    ABBREVIATIONS.contains(&word_before(text, dot_pos))
}

fn classify_news(
    source: &str,
    title: &str,
    summary: &str,
) -> (
    Vec<String>,
    Vec<String>,
    Vec<String>,
    f64,
    f64,
    BTreeMap<String, f64>,
) {
    let text = format!("{} {} {}", source, title, summary).to_lowercase();
    let mut topics = BTreeSet::new();
    let mut assets = BTreeSet::new();
    let mut sectors = BTreeSet::new();
    let mut directional = 0.0;
    let mut impact = 0.0;
    const RISK_KEYWORDS: &[&str] = &[
        "willful blindness",
        "scandal",
        "lawsuit",
        "probe",
        "investigation",
        "compel",
        "testify",
        "fraud",
        "indict",
        "recall",
        "downgrade",
        "plunge",
        "tumble",
        "layoff",
        "sec charges",
        "export control",
        "national security",
    ];
    let resolution = text_resolves_risk(&text);
    let risk_tone = RISK_KEYWORDS.iter().any(|keyword| text.contains(keyword)) && !resolution;
    let mut per_asset: BTreeMap<String, f64> = BTreeMap::new();
    for rule in impact_rules() {
        if rule.keywords.iter().any(|keyword| text.contains(keyword)) {
            topics.insert(rule.topic.to_owned());
            for asset in rule.assets {
                assets.insert((*asset).to_owned());
            }
            for sector in rule.sectors {
                sectors.insert((*sector).to_owned());
            }
            let direction = if risk_tone && rule.sentiment_flip {
                -rule.direction
            } else {
                rule.direction
            };
            let contribution = f64::from(direction) * rule.weight;
            directional += contribution;
            for asset in rule.assets {
                *per_asset.entry((*asset).to_owned()).or_insert(0.0) += contribution;
            }
            impact += rule.weight;
        }
    }
    (
        topics.into_iter().collect(),
        assets.into_iter().collect(),
        sectors.into_iter().collect(),
        directional,
        impact,
        per_asset,
    )
}

fn parse_feed(source: &str, xml: &str, limit: usize) -> Vec<NewsItem> {
    let Ok(document) = roxmltree::Document::parse(xml) else {
        return vec![];
    };
    let mut items = Vec::new();
    for node in document
        .descendants()
        .filter(|node| matches!(node.tag_name().name(), "item" | "entry"))
    {
        let title = child_text(&node, &["title"]).unwrap_or_default();
        if title.is_empty() {
            continue;
        }
        let summary = child_text(&node, &["description", "summary", "content"]).unwrap_or_default();
        let link = node
            .children()
            .find(|child| child.tag_name().name() == "link")
            .and_then(|child| {
                child
                    .attribute("href")
                    .map(str::to_owned)
                    .or_else(|| child.text().map(str::to_owned))
            })
            .unwrap_or_default();
        // Try each date field in turn: an unparseable first field (e.g. a
        // malformed pubDate) must not hide a valid later one (published).
        let parsed_date = ["pubDate", "published", "updated", "date"]
            .iter()
            .find_map(|name| parse_date(child_text(&node, &[name])));
        let undated = parsed_date.is_none();
        let published_at = parsed_date.unwrap_or_else(Utc::now);
        let id = stable_hash(&format!("{source}|{title}|{link}"));
        let (
            topics,
            impacted_assets,
            impacted_sectors,
            directional_score,
            impact_score,
            asset_directions,
        ) = classify_news(source, &title, &summary);
        items.push(NewsItem {
            id,
            source: source.into(),
            title,
            summary,
            link,
            published_at,
            topics,
            impacted_assets,
            impacted_sectors,
            directional_score,
            impact_score,
            asset_directions,
            undated,
        });
        if items.len() >= limit {
            break;
        }
    }
    items
}

async fn fetch_feed(
    client: &reqwest::Client,
    source: &'static str,
    url: String,
) -> Result<Vec<NewsItem>, String> {
    let response = client
        .get(&url)
        .header("user-agent", "WorldWideView-AI/0.1")
        .send()
        .await
        .map_err(|error| format!("{source}: {error}"))?;
    if !response.status().is_success() {
        return Err(format!("{source}: HTTP {}", response.status()));
    }
    let body = response
        .text()
        .await
        .map_err(|error| format!("{source}: {error}"))?;
    Ok(parse_feed(source, &body, 12))
}

async fn fetch_news(client: &reqwest::Client) -> (Vec<NewsItem>, Vec<String>) {
    let mut feeds = default_feeds()
        .into_iter()
        .map(|(source, url)| (source, url.to_owned()))
        .collect::<Vec<_>>();
    if let Ok(extra) = std::env::var("WWV_AI_NEWS_FEEDS") {
        for (index, url) in extra
            .split(',')
            .map(str::trim)
            .filter(|url| !url.is_empty())
            .enumerate()
        {
            feeds.push(("Custom Feed", format!("{url}#custom{index}")));
        }
    }
    let results = join_all(feeds.into_iter().map(|(source, url)| {
        let client = client.clone();
        async move { fetch_feed(&client, source, url).await }
    }))
    .await;
    let mut items: Vec<NewsItem> = Vec::new();
    let mut errors = Vec::new();
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    for result in results {
        match result {
            Ok(feed_items) => {
                for item in feed_items {
                    let key = format!("{}|{}", item.source, item.title.to_lowercase());
                    match seen.get(&key) {
                        None => {
                            seen.insert(key, items.len());
                            items.push(item);
                        }
                        // A dated copy is strictly more useful than an undated
                        // one (undated items are excluded from aggregation);
                        // likewise prefer the newer copy on a genuine republish.
                        Some(&index) => {
                            let replace = (items[index].undated && !item.undated)
                                || (items[index].undated == item.undated
                                    && item.published_at > items[index].published_at);
                            if replace {
                                items[index] = item;
                            }
                        }
                    }
                }
            }
            Err(error) => errors.push(error),
        }
    }
    items.sort_by(|a, b| b.published_at.cmp(&a.published_at));
    items.truncate(100);
    (items, errors)
}

async fn fetch_quote(
    client: &reqwest::Client,
    profile: SymbolProfile,
) -> Result<MarketQuote, String> {
    let url = format!(
        "https://query1.finance.yahoo.com/v8/finance/chart/{}?interval=5m&range=1d",
        profile.symbol
    );
    let value: Value = client
        .get(url)
        .header("user-agent", "Mozilla/5.0 WorldWideView-AI")
        .send()
        .await
        .map_err(|error| format!("{} quote: {error}", profile.symbol))?
        .json()
        .await
        .map_err(|error| format!("{} quote json: {error}", profile.symbol))?;
    let meta = value
        .get("chart")
        .and_then(|chart| chart.get("result"))
        .and_then(Value::as_array)
        .and_then(|results| results.first())
        .and_then(|result| result.get("meta"))
        .ok_or_else(|| format!("{} quote missing meta", profile.symbol))?;
    let price = meta
        .get("regularMarketPrice")
        .and_then(Value::as_f64)
        .unwrap_or(0.0);
    if price <= 0.0 {
        return Err(format!("{} quote invalid price", profile.symbol));
    }
    Ok(MarketQuote {
        symbol: profile.symbol.into(),
        name: profile.name.into(),
        sector: profile.sector.into(),
        price,
        change_percent: meta
            .get("regularMarketChangePercent")
            .and_then(Value::as_f64)
            .unwrap_or(0.0),
        volume: meta.get("regularMarketVolume").and_then(Value::as_f64),
        timestamp: meta
            .get("regularMarketTime")
            .and_then(Value::as_i64)
            .and_then(|seconds| DateTime::from_timestamp(seconds, 0)),
    })
}

async fn fetch_quotes(client: &reqwest::Client) -> (Vec<MarketQuote>, Vec<String>) {
    let results = join_all(symbol_profiles().into_iter().map(|profile| {
        let client = client.clone();
        async move { fetch_quote(&client, profile).await }
    }))
    .await;
    let mut quotes = Vec::new();
    let mut errors = Vec::new();
    for result in results {
        match result {
            Ok(quote) => quotes.push(quote),
            Err(error) => errors.push(error),
        }
    }
    (quotes, errors)
}

fn infer_event_kind(entity: &GeoEntity) -> String {
    let text = format!(
        "{} {} {}",
        entity.plugin_id,
        entity.id,
        entity.label.clone().unwrap_or_default()
    )
    .to_lowercase();
    if text.contains("earthquake") || text.contains("usgs") {
        "earthquake".into()
    } else if text.contains("wildfire") || text.contains("fire") {
        "wildfire".into()
    } else if text.contains("hurricane") || text.contains("cyclone") || text.contains("typhoon") {
        "storm".into()
    } else if text.contains("conflict") || text.contains("war") {
        "conflict".into()
    } else if text.contains("flood") {
        "flood".into()
    } else if text.contains("volcano") || text.contains("eruption") {
        "volcano".into()
    } else {
        "world-event".into()
    }
}

fn severity(entity: &GeoEntity) -> f64 {
    let text = serde_json::to_string(&entity.properties)
        .unwrap_or_default()
        .to_lowercase();
    for key in ["magnitude", "mag", "severity", "alertlevel"] {
        if let Some(value) = entity.properties.get(key).and_then(Value::as_f64) {
            return (value / 8.0).clamp(0.1, 1.0);
        }
    }
    if text.contains("red") || text.contains("severe") || text.contains("major") {
        0.9
    } else if text.contains("orange") || text.contains("high") {
        0.7
    } else {
        0.45
    }
}

fn world_events(entities: &[GeoEntity]) -> Vec<WorldEvent> {
    let cutoff = Utc::now() - Duration::hours(72);
    let mut events = entities
        .iter()
        .filter(|entity| entity.timestamp >= cutoff)
        .filter(|entity| {
            let kind = infer_event_kind(entity);
            kind != "world-event"
                || entity.plugin_id.contains("eonet")
                || entity.plugin_id.contains("disaster")
        })
        .map(|entity| WorldEvent {
            entity_id: entity.id.clone(),
            plugin_id: entity.plugin_id.clone(),
            label: entity.label.clone().unwrap_or_else(|| entity.id.clone()),
            latitude: entity.latitude,
            longitude: entity.longitude,
            timestamp: entity.timestamp,
            kind: infer_event_kind(entity),
            severity: severity(entity),
        })
        .collect::<Vec<_>>();
    events.sort_by(|a, b| {
        b.severity
            .partial_cmp(&a.severity)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    events.truncate(150);
    events
}

fn tokens(text: &str) -> BTreeSet<String> {
    text.to_lowercase()
        .split(|ch: char| !ch.is_alphanumeric())
        .filter(|token| token.len() >= 5)
        .filter(|token| {
            !matches!(
                *token,
                "world"
                    | "after"
                    | "amid"
                    | "latest"
                    | "update"
                    | "report"
                    | "video"
                    | "market"
                    | "markets"
            )
        })
        .map(str::to_owned)
        .collect()
}

fn correlate(news: &[NewsItem], events: &[WorldEvent]) -> Vec<EventCorrelation> {
    let mut correlations = Vec::new();
    for item in news.iter().take(80) {
        let item_tokens = tokens(&format!("{} {}", item.title, item.summary));
        for event in events.iter().take(100) {
            let event_tokens = tokens(&event.label);
            let overlap = item_tokens.intersection(&event_tokens).count();
            let kind_match = item.topics.iter().any(|topic| {
                (topic == "natural-disaster"
                    && matches!(
                        event.kind.as_str(),
                        "earthquake" | "wildfire" | "storm" | "flood" | "volcano"
                    ))
                    || (topic == "geopolitical-conflict" && event.kind == "conflict")
            });
            if overlap > 0 || kind_match {
                let strength = (overlap as f64 * 0.25
                    + if kind_match { 0.45 } else { 0.0 }
                    + event.severity * 0.3)
                    .min(1.0);
                correlations.push(EventCorrelation {
                    news_id: item.id.clone(),
                    news_title: item.title.clone(),
                    entity_id: event.entity_id.clone(),
                    entity_label: event.label.clone(),
                    plugin_id: event.plugin_id.clone(),
                    reason: if overlap > 0 {
                        "shared location/event terminology".into()
                    } else {
                        "matching event category".into()
                    },
                    strength,
                });
            }
        }
    }
    correlations.sort_by(|a, b| {
        b.strength
            .partial_cmp(&a.strength)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    correlations.truncate(100);
    correlations
}

#[derive(Default)]
struct AssetAggregate {
    signed_score: f64,
    volatility_score: f64,
    evidence: Vec<NewsItem>,
    topics: BTreeSet<String>,
}

fn robinhood_intent(signal_direction: &str, underlying: &str, confidence: f64) -> Value {
    let (option_type, strategy) = match signal_direction {
        "bullish" => ("call", "long_call"),
        "bearish" => ("put", "long_put"),
        _ => ("call+put", "long_straddle"),
    };
    json!({
        "broker": "robinhood",
        "executionMode": "recommendation_only",
        "approvalRequired": true,
        "instrument": "option",
        "underlying": underlying,
        "action": "BUY_TO_OPEN",
        "optionType": option_type,
        "strategy": strategy,
        "quantity": 1,
        "expirationSelection": { "targetDays": 30, "minDays": 21, "maxDays": 45 },
        "strikeSelection": { "method": "delta_target", "targetDelta": 0.35, "fallback": "slightly_out_of_the_money" },
        "confidence": confidence,
        "riskControls": { "maxPositionCount": 1, "requireHumanReview": true, "doNotAutoExecute": true },
        "disclaimer": "Research signal only; options involve substantial risk and this payload is not an order or a guarantee of profit."
    })
}

fn build_signals(
    news: &[NewsItem],
    quotes: &[MarketQuote],
    correlations: &[EventCorrelation],
) -> Vec<OptionSignal> {
    let mut quote_map = BTreeMap::new();
    for quote in quotes {
        quote_map.insert(quote.symbol.clone(), quote.clone());
    }
    let mut aggregates: BTreeMap<String, AssetAggregate> = BTreeMap::new();
    for item in news {
        let age_hours = (Utc::now() - item.published_at).num_hours().max(0) as f64;
        // Archived/republished wire items older than 72h carry a flat 0.4
        // recency weight forever without this cutoff, permanently polluting
        // aggregates with stale narratives.
        if age_hours > 72.0 || item.undated {
            continue;
        }
        let recency = if age_hours <= 2.0 {
            1.0
        } else if age_hours <= 8.0 {
            0.85
        } else if age_hours <= 24.0 {
            0.65
        } else {
            0.4
        };
        for asset in &item.impacted_assets {
            let aggregate = aggregates.entry(asset.clone()).or_default();
            let direction = item
                .asset_directions
                .get(asset)
                .copied()
                .unwrap_or(item.directional_score);
            aggregate.signed_score += direction * recency;
            aggregate.volatility_score += item.impact_score.max(1.0) * recency;
            aggregate.evidence.push(item.clone());
            aggregate.topics.extend(item.topics.iter().cloned());
        }
    }
    let mut signals = Vec::new();
    for (underlying, mut aggregate) in aggregates {
        if aggregate.evidence.len() < 2 || aggregate.volatility_score < 3.0 {
            continue;
        }
        aggregate.evidence.sort_by(|a, b| {
            b.impact_score
                .partial_cmp(&a.impact_score)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        aggregate.evidence.dedup_by(|a, b| a.id == b.id);
        let quote = quote_map.get(&underlying);
        let change = quote.map(|quote| quote.change_percent).unwrap_or(0.0);
        let signed_direction = aggregate.signed_score.signum();
        let direction = if aggregate.signed_score.abs() >= 2.0 && signed_direction > 0.0 {
            "bullish"
        } else if aggregate.signed_score.abs() >= 2.0 && signed_direction < 0.0 {
            "bearish"
        } else {
            "volatility"
        };
        let confirmation = if direction == "volatility" {
            if change.abs() >= 0.7 {
                "market movement confirms elevated volatility"
            } else {
                "news-driven volatility not yet confirmed by price"
            }
        } else if signed_direction == change.signum() && change.abs() >= 0.25 {
            "market movement agrees with event direction"
        } else if change.abs() >= 0.5 {
            "market movement conflicts; treat as contrarian or wait for confirmation"
        } else {
            "little price confirmation yet"
        };
        let source_count = aggregate
            .evidence
            .iter()
            .map(|item| item.source.clone())
            .collect::<BTreeSet<_>>()
            .len() as f64;
        let corroboration = correlations
            .iter()
            .filter(|correlation| {
                aggregate
                    .evidence
                    .iter()
                    .any(|item| item.id == correlation.news_id)
            })
            .take(4)
            .map(|correlation| correlation.entity_label.clone())
            .collect::<Vec<_>>();
        let confidence = (0.32
            + aggregate.volatility_score.min(12.0) / 30.0
            + source_count.min(4.0) * 0.04
            + change.abs().min(2.5) / 20.0
            + corroboration.len() as f64 * 0.025)
            .clamp(0.25, 0.92);
        let catalysts = aggregate
            .evidence
            .iter()
            .take(4)
            .map(|item| item.title.clone())
            .collect::<Vec<_>>();
        let topics = aggregate
            .topics
            .iter()
            .take(4)
            .cloned()
            .collect::<Vec<_>>()
            .join(", ");
        let thesis = format!(
            "{} shows {} pressure from {} across {} source(s); {}",
            underlying,
            direction,
            if topics.is_empty() {
                "world events".into()
            } else {
                topics
            },
            source_count,
            confirmation
        );
        let risk_notes = vec![
            "News correlation is probabilistic and can reverse quickly.".into(),
            "Use defined-risk sizing; do not treat the intent as an execution instruction.".into(),
            if confirmation.contains("conflicts") {
                "Price action currently conflicts with the inferred direction.".into()
            } else {
                "Validate liquidity, spreads, implied volatility, and earnings/event calendar before any order.".into()
            },
        ];
        let signal_id = stable_hash(&format!(
            "{underlying}|{}|{}",
            direction,
            catalysts.join("|")
        ));
        signals.push(OptionSignal {
            id: signal_id,
            underlying: underlying.clone(),
            direction: direction.into(),
            strategy: match direction {
                "bullish" => "long_call",
                "bearish" => "long_put",
                _ => "long_straddle",
            }
            .into(),
            confidence,
            score: aggregate.volatility_score + aggregate.signed_score.abs(),
            generated_at: Utc::now(),
            timeframe_days: 30,
            thesis,
            catalysts,
            correlated_events: corroboration,
            risk_notes,
            evidence: aggregate
                .evidence
                .iter()
                .take(6)
                .map(|item| EvidenceLink {
                    news_id: item.id.clone(),
                    source: item.source.clone(),
                    title: item.title.clone(),
                    link: item.link.clone(),
                    published_at: item.published_at,
                })
                .collect(),
            market_confirmation: confirmation.into(),
            robinhood_intent: robinhood_intent(direction, &underlying, confidence),
        });
    }
    signals.sort_by(|a, b| {
        b.score
            .partial_cmp(&a.score)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    signals.truncate(12);
    signals
}

pub fn analyze_intelligence(
    entities: &[GeoEntity],
    news: Vec<NewsItem>,
    quotes: Vec<MarketQuote>,
    errors: Vec<String>,
) -> AiIntelligenceSnapshot {
    let events = world_events(entities);
    let correlations = correlate(&news, &events);
    let option_signals = build_signals(&news, &quotes, &correlations);
    AiIntelligenceSnapshot {
        generated_at: Some(Utc::now()),
        status: if errors.is_empty() {
            "ok".into()
        } else {
            "degraded".into()
        },
        quotes,
        news,
        world_events: events,
        correlations,
        option_signals,
        errors,
    }
}

pub fn trade_signals(snapshot: &AiIntelligenceSnapshot) -> Vec<TradeSignal> {
    let prices = snapshot
        .quotes
        .iter()
        .map(|quote| (quote.symbol.clone(), quote.price))
        .collect::<BTreeMap<_, _>>();
    snapshot
        .option_signals
        .iter()
        .map(|signal| TradeSignal {
            id: signal.id.clone(),
            underlying: signal.underlying.clone(),
            direction: signal.direction.clone(),
            strategy: signal.strategy.clone(),
            confidence: signal.confidence,
            score: signal.score,
            thesis: signal.thesis.clone(),
            market_confirmation: signal.market_confirmation.clone(),
            underlying_price: prices.get(&signal.underlying).copied(),
        })
        .collect()
}

pub async fn refresh_ai_intelligence(state: &AppState) -> Result<AiIntelligenceSnapshot, String> {
    let client = state.http_client.clone();
    let (news_result, quotes_result) = tokio::join!(fetch_news(&client), fetch_quotes(&client));
    let (news, mut errors) = news_result;
    let (quotes, quote_errors) = quotes_result;
    errors.extend(quote_errors);
    let entities = state.store.all_entities();
    let snapshot = analyze_intelligence(&entities, news, quotes, errors);
    *state
        .ai_intelligence
        .write()
        .expect("ai intelligence poisoned") = snapshot.clone();
    state
        .broker_runtime
        .process_signals(trade_signals(&snapshot))
        .await;
    Ok(snapshot)
}

pub fn spawn_ai_intelligence(state: AppState) {
    tokio::spawn(async move {
        loop {
            if let Err(error) = refresh_ai_intelligence(&state).await {
                tracing::warn!(%error, "AI intelligence refresh failed");
            }
            let seconds = std::env::var("WWV_AI_REFRESH_SECONDS")
                .ok()
                .and_then(|value| value.parse::<u64>().ok())
                .unwrap_or(DEFAULT_REFRESH_SECONDS)
                .clamp(30, 3600);
            tokio::time::sleep(std::time::Duration::from_secs(seconds)).await;
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn risk_resolution_proximity_vectors() {
        // Dismissed lawsuit: resolution, no risk flip
        assert!(text_resolves_risk(
            "court dismisses the nvidia fraud lawsuit in a blow to plaintiffs"
        ));
        // Ongoing denial: negation governs dismiss within the clause
        assert!(!text_resolves_risk(
            "judge denies motion to dismiss nvidia fraud lawsuit"
        ));
        assert!(!text_resolves_risk(
            "judge denies the motion to dismiss the case"
        ));
        // Passive voice: negation follows the resolution root
        assert!(!text_resolves_risk("the dismissal was denied by the judge"));
        // Unrelated refusal in another clause must not veto the resolution
        assert!(text_resolves_risk(
            "court dismisses the lawsuit. nvidia refused to comment on the ruling"
        ));
        // Plaintiffs' past settlement rejection must not veto today's dismissal
        assert!(text_resolves_risk(
            "judge dismisses nvidia lawsuit; plaintiffs had previously rejected the settlement offer"
        ));
        // No resolution language at all
        assert!(!text_resolves_risk(
            "nvidia hit by shareholder lawsuit over chip exports"
        ));
        // Multi-byte UTF-8 near window edges must not panic
        assert!(text_resolves_risk(
            "court dismisses the lawsuit — nvidiâ's €urpean äffärs rally 🚀🚀🚀🚀🚀"
        ));
        let _ = text_resolves_risk("🚀🚀🚀🚀🚀🚀🚀🚀🚀🚀🚀🚀🚀 dismisses 🚀🚀🚀🚀🚀🚀🚀🚀🚀🚀");
        // Abbreviation periods are not clause boundaries
        assert!(!text_resolves_risk(
            "nvidia inc. denies motion to dismiss fraud lawsuit"
        ));
        // Multi-byte punctuation adjacent to dots must not panic word extraction
        let _ = text_resolves_risk("court rules on “dismissal”. nvidia inc. denies everything");
        // Denial in the NEXT clause does not negate this clause's resolution
        assert!(text_resolves_risk(
            "court dismisses the case. judge denies separate motion for sanctions"
        ));
    }

    #[test]
    fn parses_rss_items() {
        let xml = r#"<?xml version="1.0"?><rss version="2.0"><channel><item><title>Oil rises after refinery disruption</title><link>https://example.com/oil</link><pubDate>Fri, 27 Nov 2026 12:00:00 GMT</pubDate><description>Crude markets react.</description></item></channel></rss>"#;
        let items = parse_feed("Test", xml, 5);
        assert_eq!(items.len(), 1);
        assert!(items[0].topics.contains(&"oil-supply".to_owned()));
        assert!(items[0].impacted_assets.contains(&"USO".to_owned()));
    }

    #[test]
    fn produces_option_signal_from_corroborated_news() {
        let item = NewsItem {
            id: "n1".into(),
            source: "Test".into(),
            title: "Oil supply shock".into(),
            summary: "crude refinery outage".into(),
            link: "https://example.com".into(),
            published_at: Utc::now(),
            topics: vec!["oil-supply".into()],
            impacted_assets: vec!["USO".into()],
            impacted_sectors: vec!["energy".into()],
            directional_score: 3.0,
            impact_score: 3.0,
            asset_directions: BTreeMap::new(),
            undated: false,
        };
        let quote = MarketQuote {
            symbol: "USO".into(),
            name: "Crude Oil ETF".into(),
            sector: "energy".into(),
            price: 80.0,
            change_percent: 1.2,
            volume: Some(1000.0),
            timestamp: Some(Utc::now()),
        };
        let signals = build_signals(&[item.clone(), item], &[quote], &[]);
        assert!(!signals.is_empty());
        assert_eq!(signals[0].underlying, "USO");
        assert_eq!(
            signals[0].robinhood_intent["executionMode"],
            "recommendation_only"
        );
    }
}
