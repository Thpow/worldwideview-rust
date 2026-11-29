use crate::support::{parse_timestamp_str, valid_coordinates};
use crate::yahoo::{entity_with_context, shared_correlation_properties, SourceContext};
use chrono::{DateTime, Datelike, NaiveDate, NaiveDateTime, Utc};
use serde_json::{json, Value};
use wwv_core::GeoEntity;

fn text_content(node: roxmltree::Node<'_, '_>) -> String {
    node.descendants()
        .filter(|descendant| descendant.is_text())
        .filter_map(|descendant| descendant.text())
        .collect::<Vec<_>>()
        .join("")
}

fn child_text(node: roxmltree::Node<'_, '_>, name: &str) -> Option<String> {
    node.children()
        .filter(|child| child.is_element() && child.tag_name().name() == name)
        .map(|child| text_content(child).trim().to_owned())
        .find(|value| !value.is_empty())
}

fn strip_markup(raw: &str) -> String {
    let mut output = String::new();
    let mut in_tag = false;
    for character in raw.chars() {
        match character {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => output.push(character),
            _ => {}
        }
    }
    output
        .replace("&nbsp;", " ")
        .replace("&amp;", "&")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn second_sunday_march(year: i32) -> NaiveDate {
    let mut date = NaiveDate::from_ymd_opt(year, 3, 8).unwrap();
    while date.weekday() != chrono::Weekday::Sun {
        date += chrono::Duration::days(1);
    }
    date
}

fn first_sunday_november(year: i32) -> NaiveDate {
    let mut date = NaiveDate::from_ymd_opt(year, 11, 1).unwrap();
    while date.weekday() != chrono::Weekday::Sun {
        date += chrono::Duration::days(1);
    }
    date
}

fn eastern_to_utc(date: NaiveDate, time: &str) -> Option<DateTime<Utc>> {
    let time = time.trim();
    if time.is_empty() {
        return None;
    }
    let naive = NaiveDateTime::parse_from_str(
        &format!("{} {time}", date.format("%Y-%m-%d")),
        "%Y-%m-%d %H:%M:%S%.f",
    )
    .ok()?;
    let offset_hours =
        if date >= second_sunday_march(date.year()) && date < first_sunday_november(date.year()) {
            4
        } else {
            5
        };
    Some(DateTime::from_naive_utc_and_offset(
        naive + chrono::Duration::hours(offset_hours),
        Utc,
    ))
}

fn mmddyyyy(value: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(value.trim(), "%m/%d/%Y").ok()
}

fn item_timestamp(item: roxmltree::Node<'_, '_>) -> DateTime<Utc> {
    child_text(item, "pubDate")
        .and_then(|value| {
            DateTime::parse_from_rfc2822(&value)
                .map(|timestamp| timestamp.with_timezone(&Utc))
                .ok()
                .or_else(|| parse_timestamp_str(&value))
        })
        .unwrap_or_else(Utc::now)
}

fn insert_optional(
    properties: &mut serde_json::Map<String, Value>,
    key: &str,
    value: Option<String>,
) {
    if let Some(value) = value.filter(|value| !value.trim().is_empty()) {
        properties.insert(key.into(), json!(value));
    }
}

pub fn parse_nasdaq_trader_rss(
    xml: &str,
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
) -> Vec<GeoEntity> {
    if !valid_coordinates(context.latitude, context.longitude) {
        return vec![];
    }
    let Ok(document) = roxmltree::Document::parse(xml.trim_start_matches('\u{feff}')) else {
        return vec![];
    };
    let mut entities = Vec::new();
    for item in document
        .descendants()
        .filter(|node| node.is_element() && node.tag_name().name() == "item")
    {
        if entities.len() >= limit {
            break;
        }
        let Some(raw_title) = child_text(item, "title") else {
            continue;
        };
        let title = raw_title.trim().to_owned();
        let symbol = child_text(item, "IssueSymbol");
        let issue_name = child_text(item, "IssueName");
        let halt_date = child_text(item, "HaltDate").and_then(|value| mmddyyyy(&value));
        let halt_time = child_text(item, "HaltTime");
        let halt_timestamp = halt_date.and_then(|date| {
            halt_time
                .as_deref()
                .and_then(|time| eastern_to_utc(date, time))
        });
        let resumption_date = child_text(item, "ResumptionDate").and_then(|value| mmddyyyy(&value));
        let resumption_trade_time = child_text(item, "ResumptionTradeTime");
        let resumption_timestamp = resumption_date.and_then(|date| {
            resumption_trade_time
                .as_deref()
                .and_then(|time| eastern_to_utc(date, time))
        });
        let is_halt = symbol.is_some() || halt_date.is_some();
        let label = if is_halt {
            let reason = child_text(item, "ReasonCode").unwrap_or_else(|| "unknown".into());
            format!(
                "{} Trading Halt — {reason}",
                symbol.as_deref().unwrap_or(title.as_str())
            )
        } else {
            title.clone()
        };
        let id_seed = if is_halt {
            format!(
                "{}-{}-{}",
                symbol.as_deref().unwrap_or(title.as_str()),
                child_text(item, "HaltDate").unwrap_or_default(),
                halt_time.clone().unwrap_or_default()
            )
        } else {
            child_text(item, "link")
                .or_else(|| child_text(item, "Alert"))
                .unwrap_or_else(|| title.clone())
        };
        let timestamp = item_timestamp(item);
        let mut entity = entity_with_context(id_seed, plugin_id, context, timestamp, label);
        let mut properties = shared_correlation_properties(context);
        properties.insert("title".into(), json!(title));
        properties.insert(
            "newsCategory".into(),
            json!(if is_halt {
                "nasdaq-trading-halt"
            } else {
                "nasdaq-market-operations-headline"
            }),
        );
        insert_optional(
            &mut properties,
            "link",
            child_text(item, "link").map(|link| {
                link.replacen(
                    "http://www.nasdaqtrader.com",
                    "https://www.nasdaqtrader.com",
                    1,
                )
            }),
        );
        insert_optional(&mut properties, "alert", child_text(item, "Alert"));
        insert_optional(&mut properties, "markets", child_text(item, "Markets"));
        insert_optional(
            &mut properties,
            "operationsCategory",
            child_text(item, "NewsCategory"),
        );
        insert_optional(
            &mut properties,
            "whatYouNeedToKnow",
            child_text(item, "WhatYouNeedToKnow"),
        );
        if let Some(summary) = child_text(item, "description") {
            properties.insert("summary".into(), json!(strip_markup(&summary)));
        }
        properties.insert("locationName".into(), json!("Nasdaq New York"));
        properties.insert("locationType".into(), json!("market-infrastructure"));
        properties.insert("isEventLocation".into(), json!(false));
        if is_halt {
            insert_optional(&mut properties, "symbol", symbol.clone());
            insert_optional(&mut properties, "issueName", issue_name);
            insert_optional(
                &mut properties,
                "market",
                child_text(item, "Market").or_else(|| child_text(item, "Mkt")),
            );
            insert_optional(
                &mut properties,
                "haltReasonCode",
                child_text(item, "ReasonCode"),
            );
            insert_optional(
                &mut properties,
                "pauseThresholdPrice",
                child_text(item, "PauseThresholdPrice"),
            );
            if let Some(date) = halt_date {
                properties.insert(
                    "haltDate".into(),
                    json!(date.format("%Y-%m-%d").to_string()),
                );
            }
            insert_optional(&mut properties, "haltTimeEastern".into(), halt_time.clone());
            if let Some(halt_timestamp) = halt_timestamp {
                properties.insert(
                    "haltTimestampUtc".into(),
                    json!(halt_timestamp.to_rfc3339()),
                );
            }
            if let Some(date) = resumption_date {
                properties.insert(
                    "resumptionDate".into(),
                    json!(date.format("%Y-%m-%d").to_string()),
                );
            }
            insert_optional(
                &mut properties,
                "resumptionQuoteTimeEastern",
                child_text(item, "ResumptionQuoteTime"),
            );
            insert_optional(
                &mut properties,
                "resumptionTradeTimeEastern",
                resumption_trade_time.clone(),
            );
            if let Some(resumption_timestamp) = resumption_timestamp {
                properties.insert(
                    "resumptionTradeTimestampUtc".into(),
                    json!(resumption_timestamp.to_rfc3339()),
                );
            }
            let halt_state = if resumption_timestamp.is_some() {
                "resumption-scheduled-or-completed"
            } else {
                "halted-or-pending-resumption"
            };
            let pause_price = properties
                .get("pauseThresholdPrice")
                .and_then(Value::as_str)
                .and_then(|value| value.parse::<f64>().ok());
            let mut key_levels = Vec::new();
            if let Some(price) = pause_price {
                key_levels.push(json!({"type":"pause-threshold-price","label":"LULD pause threshold price","value":price}));
            }
            if let Some(halt_timestamp) = halt_timestamp {
                key_levels.push(json!({"type":"halt-time","label":"Halt time","value":halt_timestamp.to_rfc3339()}));
            }
            if let Some(resumption_timestamp) = resumption_timestamp {
                key_levels.push(json!({"type":"resumption-time","label":"Resumption time","value":resumption_timestamp.to_rfc3339()}));
            }
            properties.insert("keyLevels".into(), json!(key_levels));
            properties.insert("marketStructureAnalysis".into(), json!({
                "alias":"MSA",
                "scope":"Nasdaq equity trading-halt microstructure",
                "haltState":halt_state,
                "reasonCode":child_text(item, "ReasonCode"),
                "market":child_text(item, "Market").or_else(|| child_text(item, "Mkt")),
                "interpretation":"Trading halts are immediate liquidity, volatility, news-pending, and order-book disruption signals; correlate by ticker with equity, options, short-volume, fails-to-deliver, and market-news layers."
            }));
            properties.insert(
                "timestampMeaning".into(),
                json!("Entity timestamp is the Nasdaq RSS publication/update timestamp. haltTimestampUtc and resumptionTradeTimestampUtc are converted from Nasdaq's US Eastern date/time fields."),
            );
        } else {
            properties.insert("marketStructureAnalysis".into(), json!({
                "alias":"MSA",
                "scope":"Nasdaq market operations and technical notices",
                "operationsCategory":child_text(item, "NewsCategory"),
                "interpretation":"Nasdaq Trader headlines expose market-data, connectivity, corporate-action, and operational changes that can affect equity and options trading microstructure."
            }));
        }
        if let Some(keys) = properties
            .get("correlationKeys")
            .and_then(Value::as_array)
            .cloned()
        {
            let mut keys = keys;
            keys.push(json!("venue:nasdaq"));
            keys.push(json!("market-microstructure:trading-operations"));
            if is_halt {
                keys.push(json!("market-microstructure:trading-halt"));
            }
            if let Some(symbol) = symbol {
                keys.push(json!(format!("ticker:{}", symbol.to_ascii_lowercase())));
                keys.push(json!(format!("asset:{}", symbol.to_ascii_lowercase())));
            }
            properties.insert("correlationKeys".into(), json!(keys));
        }
        entity.properties = properties;
        entities.push(entity);
    }
    let mut deduplicated: Vec<GeoEntity> = Vec::new();
    for entity in entities {
        if let Some(existing) = deduplicated
            .iter_mut()
            .find(|existing| existing.id == entity.id)
        {
            let existing_has_resumption = existing
                .properties
                .contains_key("resumptionTradeTimestampUtc");
            let entity_has_resumption = entity
                .properties
                .contains_key("resumptionTradeTimestampUtc");
            if entity_has_resumption || !existing_has_resumption {
                *existing = entity;
            }
        } else {
            deduplicated.push(entity);
        }
    }
    deduplicated
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Timelike;

    fn context() -> SourceContext {
        SourceContext {
            latitude: 40.756,
            longitude: -73.986,
            anchor_label: "Nasdaq New York".into(),
            theme: "market-microstructure".into(),
            asset_class: "equities".into(),
            keywords: vec!["Nasdaq".into()],
            related_layers: vec![],
        }
    }

    #[test]
    fn parses_halts_with_namespaced_fields() {
        let xml = r#"<?xml version="1.0"?><rss version="2.0" xmlns:ndaq="http://www.nasdaqtrader.com/rss"><channel><item><title>ABC</title><pubDate>Fri, 27 Nov 2026 05:00:00 GMT</pubDate><ndaq:HaltDate>11/27/2026</ndaq:HaltDate><ndaq:HaltTime>09:30:00.000</ndaq:HaltTime><ndaq:IssueSymbol>ABC</ndaq:IssueSymbol><ndaq:IssueName>ABC Corp</ndaq:IssueName><ndaq:Market>NASDAQ</ndaq:Market><ndaq:ReasonCode>T1</ndaq:ReasonCode><ndaq:PauseThresholdPrice>12.50</ndaq:PauseThresholdPrice><description><![CDATA[<table><tr><td>halt</td></tr></table>]]></description></item></channel></rss>"#;
        let entities = parse_nasdaq_trader_rss(xml, "earth.nasdaq-trading-halts", &context(), 10);
        assert_eq!(entities.len(), 1);
        assert_eq!(entities[0].properties["symbol"], json!("ABC"));
        assert_eq!(
            entities[0].properties["haltTimestampUtc"],
            json!("2026-11-27T14:30:00+00:00")
        );
        assert_eq!(entities[0].properties["keyLevels"][0]["value"], json!(12.5));
    }

    #[test]
    fn parses_headline_namespaced_fields() {
        let xml = r#"<?xml version="1.0"?><rss version="2.0" xmlns:ndaq="http://www.nasdaqtrader.com/rss"><channel><item><title>DTN2026-29 - Test Notice</title><pubDate>Sat, 28 Nov 2026 02:00:00 GMT</pubDate><link>http://www.nasdaqtrader.com/TraderNews.aspx?id=DTN2026-29</link><ndaq:NewsCategory>Data Technical News</ndaq:NewsCategory><ndaq:Alert>#2026-029</ndaq:Alert><ndaq:Markets>The Nasdaq Stock Market</ndaq:Markets><description><![CDATA[<table><tr><td>notice</td></tr></table>]]></description></item></channel></rss>"#;
        let entities =
            parse_nasdaq_trader_rss(xml, "earth.nasdaq-current-headlines", &context(), 10);
        assert_eq!(entities.len(), 1);
        assert_eq!(
            entities[0].properties["operationsCategory"],
            json!("Data Technical News")
        );
        assert_eq!(entities[0].timestamp.hour(), 2);
    }
}
