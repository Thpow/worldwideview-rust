use crate::support::{parse_timestamp_str, valid_coordinates};
use crate::yahoo::{entity_with_context, shared_correlation_properties, SourceContext};
use chrono::{DateTime, Datelike, NaiveDate, NaiveDateTime, Utc};
use chrono_tz::America::New_York;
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

fn calendar_asof(data: &Value) -> NaiveDate {
    let raw = data
        .get("asOf")
        .or_else(|| data.get("calendar").and_then(|value| value.get("asOf")))
        .and_then(Value::as_str)
        .unwrap_or_default()
        .trim();
    NaiveDate::parse_from_str(raw, "%a, %b %d, %Y").unwrap_or_else(|_| Utc::now().date_naive())
}

fn calendar_timestamp(date: NaiveDate, time: Option<&str>) -> DateTime<Utc> {
    let (hour, minute) = time
        .and_then(|value| {
            let mut parts = value.trim().split(':');
            Some((parts.next()?.parse().ok()?, parts.next()?.parse().ok()?))
        })
        .unwrap_or((12, 0));
    DateTime::from_naive_utc_and_offset(date.and_hms_opt(hour, minute, 0).unwrap(), Utc)
}

fn calendar_target_date(plugin_id: &str, fallback: NaiveDate) -> NaiveDate {
    let today = Utc::now().with_timezone(&New_York).date_naive();
    if plugin_id.ends_with("-tomorrow") {
        today + chrono::Duration::days(1)
    } else if plugin_id.ends_with("-today") {
        today
    } else {
        fallback
    }
}

fn eastern_calendar_timestamp(date: NaiveDate, time: Option<&str>) -> DateTime<Utc> {
    time.and_then(|time| eastern_to_utc(date, &format!("{time}:00")))
        .unwrap_or_else(|| calendar_timestamp(date, None))
}

fn money_number(value: Option<&Value>) -> Option<f64> {
    let raw = match value? {
        Value::Number(number) => return number.as_f64(),
        Value::String(value) => value.trim(),
        _ => return None,
    };
    let negative = raw.starts_with('(') && raw.ends_with(')');
    let cleaned = raw
        .trim_matches(|character: char| character == '(' || character == ')')
        .replace(['$', ',', '%'], "");
    cleaned
        .parse::<f64>()
        .ok()
        .map(|number| if negative { -number } else { number })
}

fn calendar_string<'a>(row: &'a Value, key: &str) -> Option<&'a str> {
    row.get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty() && *value != "N/A" && *value != "&nbsp;")
}

fn push_calendar_keys(properties: &mut serde_json::Map<String, Value>, keys: Vec<String>) {
    let mut all = properties
        .get("correlationKeys")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    for key in keys {
        all.push(json!(key));
    }
    properties.insert("correlationKeys".into(), json!(all));
}

fn finish_calendar_entity(
    mut entity: GeoEntity,
    context: &SourceContext,
    category: &str,
    symbol: Option<&str>,
) -> GeoEntity {
    let mut properties = shared_correlation_properties(context);
    properties.insert("newsCategory".into(), json!(category));
    if let Some(symbol) = symbol {
        properties.insert("symbol".into(), json!(symbol));
    }
    entity.properties = properties;
    entity
}

fn insert_calendar_prop(entity: &mut GeoEntity, key: &str, value: impl Into<Value>) {
    entity.properties.insert(key.into(), value.into());
}

/// Parse Nasdaq public market-calendar JSON for earnings, dividends, economic events, and IPOs.
pub fn parse_nasdaq_calendar(
    payload: &Value,
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
) -> Vec<GeoEntity> {
    if limit == 0 {
        return vec![];
    }
    let Some(data) = payload.get("data") else {
        return vec![];
    };
    let asof = calendar_asof(data);
    let mut entities = Vec::new();

    if plugin_id.contains("earnings") {
        for row in data
            .get("rows")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            let Some(symbol) = calendar_string(row, "symbol") else {
                continue;
            };
            let company = calendar_string(row, "name").unwrap_or(symbol);
            let timing = calendar_string(row, "time").unwrap_or("time-not-supplied");
            let hour = if timing == "time-pre-market" {
                13
            } else if timing == "time-after-hours" {
                21
            } else {
                12
            };
            let timestamp = calendar_timestamp(asof, Some(&format!("{hour}:00")));
            let mut entity = entity_with_context(
                format!("earnings-{}-{symbol}", asof.format("%Y%m%d")),
                plugin_id,
                context,
                timestamp,
                format!("{company} earnings — {symbol}"),
            );
            entity = finish_calendar_entity(entity, context, "earnings-calendar", Some(symbol));
            insert_calendar_prop(&mut entity, "companyName", company);
            insert_calendar_prop(&mut entity, "eventDate", asof.to_string());
            insert_calendar_prop(
                &mut entity,
                "earningsTiming",
                timing.trim_start_matches("time-"),
            );
            insert_calendar_prop(
                &mut entity,
                "marketCapUsd",
                money_number(row.get("marketCap")),
            );
            insert_calendar_prop(
                &mut entity,
                "epsForecast",
                money_number(row.get("epsForecast")),
            );
            insert_calendar_prop(
                &mut entity,
                "lastYearEps",
                money_number(row.get("lastYearEPS")),
            );
            insert_calendar_prop(
                &mut entity,
                "fiscalQuarterEnding",
                calendar_string(row, "fiscalQuarterEnding"),
            );
            insert_calendar_prop(
                &mut entity,
                "keyLevels",
                json!([
                    {"type":"eps-consensus","label":"Consensus EPS forecast","value":money_number(row.get("epsForecast"))},
                    {"type":"prior-year-eps","label":"Prior-year EPS","value":money_number(row.get("lastYearEPS"))}
                ]),
            );
            insert_calendar_prop(
                &mut entity,
                "marketStructureAnalysis",
                json!({
                    "alias":"MSA",
                    "scope":"scheduled earnings event risk",
                    "symbol":symbol,
                    "eventTiming":timing.trim_start_matches("time-"),
                    "interpretation":"Scheduled earnings concentrate volatility and gap risk; compare EPS consensus with prior-year actuals and options positioning."
                }),
            );
            push_calendar_keys(
                &mut entity.properties,
                vec![
                    format!("ticker:{}", symbol.to_ascii_lowercase()),
                    format!("asset:{}", symbol.to_ascii_lowercase()),
                    "event:earnings".into(),
                ],
            );
            entities.push(entity);
            if entities.len() >= limit {
                return entities;
            }
        }
        return entities;
    }

    if plugin_id.contains("dividend") {
        let rows = data
            .get("calendar")
            .and_then(|value| value.get("rows"))
            .and_then(Value::as_array);
        for row in rows.into_iter().flatten() {
            let Some(symbol) = calendar_string(row, "symbol") else {
                continue;
            };
            let company = calendar_string(row, "companyName").unwrap_or(symbol);
            let ex_date = calendar_string(row, "dividend_Ex_Date")
                .and_then(mmddyyyy)
                .unwrap_or(asof);
            let mut entity = entity_with_context(
                format!("dividend-{}-{symbol}", ex_date.format("%Y%m%d")),
                plugin_id,
                context,
                calendar_timestamp(ex_date, None),
                format!("{company} ex-dividend — {symbol}"),
            );
            entity = finish_calendar_entity(entity, context, "dividend-calendar", Some(symbol));
            insert_calendar_prop(&mut entity, "companyName", company);
            insert_calendar_prop(&mut entity, "exDividendDate", ex_date.to_string());
            insert_calendar_prop(
                &mut entity,
                "paymentDate",
                calendar_string(row, "payment_Date"),
            );
            insert_calendar_prop(
                &mut entity,
                "recordDate",
                calendar_string(row, "record_Date"),
            );
            insert_calendar_prop(
                &mut entity,
                "dividendRate",
                money_number(row.get("dividend_Rate")),
            );
            insert_calendar_prop(
                &mut entity,
                "indicatedAnnualDividend",
                money_number(row.get("indicated_Annual_Dividend")),
            );
            insert_calendar_prop(
                &mut entity,
                "keyLevels",
                json!([
                    {"type":"dividend","label":"Cash dividend amount","value":money_number(row.get("dividend_Rate"))},
                    {"type":"annual-dividend","label":"Indicated annual dividend","value":money_number(row.get("indicated_Annual_Dividend"))}
                ]),
            );
            insert_calendar_prop(
                &mut entity,
                "marketStructureAnalysis",
                json!({
                    "alias":"MSA",
                    "scope":"scheduled dividend event",
                    "symbol":symbol,
                    "interpretation":"Ex-dividend dates create mechanical price adjustment and can interact with short interest, options assignment, and dividend-capture flows."
                }),
            );
            push_calendar_keys(
                &mut entity.properties,
                vec![
                    format!("ticker:{}", symbol.to_ascii_lowercase()),
                    "event:dividend".into(),
                ],
            );
            entities.push(entity);
            if entities.len() >= limit {
                return entities;
            }
        }
        return entities;
    }

    if plugin_id.contains("economic-events") {
        for row in data
            .get("rows")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            let Some(name) = calendar_string(row, "eventName") else {
                continue;
            };
            let country = calendar_string(row, "country").unwrap_or("Global");
            let time = calendar_string(row, "gmt");
            let event_date = calendar_target_date(plugin_id, asof);
            let timestamp = eastern_calendar_timestamp(event_date, time);
            let id = format!(
                "economic-{}-{}-{}",
                event_date.format("%Y%m%d"),
                time.unwrap_or("1200").replace(':', ""),
                entities.len()
            );
            let mut entity = entity_with_context(
                id,
                plugin_id,
                context,
                timestamp,
                format!("{country} {name}"),
            );
            entity = finish_calendar_entity(entity, context, "macro-economic-calendar", None);
            insert_calendar_prop(&mut entity, "eventName", name);
            insert_calendar_prop(&mut entity, "country", country);
            insert_calendar_prop(&mut entity, "eventDate", event_date.to_string());
            insert_calendar_prop(&mut entity, "nasdaqDisplayedTimeEt", time);
            insert_calendar_prop(
                &mut entity,
                "actual",
                calendar_string(row, "actual").map(strip_markup),
            );
            insert_calendar_prop(
                &mut entity,
                "consensus",
                calendar_string(row, "consensus").map(strip_markup),
            );
            insert_calendar_prop(
                &mut entity,
                "previous",
                calendar_string(row, "previous").map(strip_markup),
            );
            insert_calendar_prop(
                &mut entity,
                "description",
                calendar_string(row, "description").map(strip_markup),
            );
            insert_calendar_prop(
                &mut entity,
                "marketStructureAnalysis",
                json!({
                    "alias":"MSA",
                    "scope":"scheduled macro catalyst",
                    "country":country,
                    "interpretation":"Consensus, actual, and prior values frame macro surprise risk across rates, FX, equities, commodities, and volatility."
                }),
            );
            push_calendar_keys(
                &mut entity.properties,
                vec![
                    format!("country:{}", country.to_ascii_lowercase().replace(' ', "-")),
                    format!(
                        "macro-event:{}",
                        name.to_ascii_lowercase().replace(' ', "-")
                    ),
                    "event:macro".into(),
                ],
            );
            entities.push(entity);
            if entities.len() >= limit {
                return entities;
            }
        }
        return entities;
    }

    if plugin_id.contains("ipo") {
        for status in ["upcoming", "filed", "priced", "withdrawn"] {
            let rows = data
                .get(status)
                .and_then(|value| value.get("rows"))
                .and_then(Value::as_array);
            for row in rows.into_iter().flatten() {
                let symbol = calendar_string(row, "proposedTickerSymbol");
                let fallback =
                    calendar_string(row, "companyName").or_else(|| calendar_string(row, "dealID"));
                let Some(identifier) = symbol.or(fallback) else {
                    continue;
                };
                let company = calendar_string(row, "companyName").unwrap_or(identifier);
                let date = calendar_string(row, "pricedDate")
                    .or_else(|| calendar_string(row, "expectedPriceDate"))
                    .or_else(|| calendar_string(row, "filedDate"))
                    .or_else(|| calendar_string(row, "withdrawnDate"))
                    .and_then(mmddyyyy)
                    .unwrap_or(asof);
                let mut entity = entity_with_context(
                    format!("ipo-{status}-{}-{identifier}", date.format("%Y%m%d")),
                    plugin_id,
                    context,
                    calendar_timestamp(date, None),
                    format!(
                        "{company} IPO {status}{}",
                        symbol
                            .map(|value| format!(" — {value}"))
                            .unwrap_or_default()
                    ),
                );
                entity = finish_calendar_entity(entity, context, "ipo-calendar", symbol);
                insert_calendar_prop(&mut entity, "companyName", company);
                insert_calendar_prop(&mut entity, "ipoStatus", status);
                insert_calendar_prop(&mut entity, "eventDate", date.to_string());
                insert_calendar_prop(
                    &mut entity,
                    "exchange",
                    calendar_string(row, "proposedExchange"),
                );
                insert_calendar_prop(
                    &mut entity,
                    "proposedSharePriceUsd",
                    money_number(row.get("proposedSharePrice")),
                );
                insert_calendar_prop(
                    &mut entity,
                    "sharesOffered",
                    money_number(row.get("sharesOffered")),
                );
                insert_calendar_prop(
                    &mut entity,
                    "offerAmountUsd",
                    money_number(row.get("dollarValueOfSharesOffered")),
                );
                insert_calendar_prop(
                    &mut entity,
                    "keyLevels",
                    json!([
                        {"type":"ipo-price","label":"Proposed IPO share price","value":money_number(row.get("proposedSharePrice"))},
                        {"type":"offer-size","label":"Dollar value of shares offered","value":money_number(row.get("dollarValueOfSharesOffered"))}
                    ]),
                );
                insert_calendar_prop(
                    &mut entity,
                    "marketStructureAnalysis",
                    json!({
                        "alias":"MSA",
                        "scope":"equity capital markets issuance",
                        "symbol":symbol,
                        "status":status,
                        "interpretation":"IPO supply, pricing, withdrawals, and filings signal risk appetite and can affect sector liquidity and comparables."
                    }),
                );
                let mut keys = vec![
                    format!("event:ipo-{status}"),
                    "event:equity-capital-markets".into(),
                ];
                if let Some(symbol) = symbol {
                    keys.push(format!("ticker:{}", symbol.to_ascii_lowercase()));
                }
                push_calendar_keys(&mut entity.properties, keys);
                entities.push(entity);
                if entities.len() >= limit {
                    return entities;
                }
            }
        }
    }
    entities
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

    #[test]
    fn parses_nasdaq_calendars() {
        let payload = json!({"data":{"asOf":"Mon, Nov 30, 2026","rows":[{"time":"time-pre-market","symbol":"ABC","name":"ABC Corp","marketCap":"$1,000,000","epsForecast":"$0.50","lastYearEPS":"$0.25"}]}});
        let entities =
            parse_nasdaq_calendar(&payload, "earth.nasdaq-earnings-calendar", &context(), 10);
        assert_eq!(entities.len(), 1);
        assert_eq!(entities[0].properties["symbol"], json!("ABC"));
        assert_eq!(entities[0].properties["epsForecast"], json!(0.5));
    }
}
