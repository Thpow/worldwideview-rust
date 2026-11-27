use crate::support::{as_f64, as_string, valid_coordinates};
use chrono::{DateTime, Utc};
use serde_json::{json, Map, Value};
use wwv_core::GeoEntity;

#[derive(Debug, Clone)]
pub struct SourceContext {
    pub latitude: f64,
    pub longitude: f64,
    pub anchor_label: String,
    pub theme: String,
    pub asset_class: String,
    pub keywords: Vec<String>,
    pub related_layers: Vec<String>,
}

fn metadata_strings(metadata: &Map<String, Value>, key: &str) -> Vec<String> {
    metadata
        .get(key)
        .and_then(Value::as_array)
        .map(|values| {
            values
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

pub fn context_from_metadata(metadata: Option<&Map<String, Value>>) -> Option<SourceContext> {
    let metadata = metadata?;
    let latitude = as_f64(metadata.get("anchorLatitude"))?;
    let longitude = as_f64(metadata.get("anchorLongitude"))?;
    if !valid_coordinates(latitude, longitude) {
        return None;
    }
    Some(SourceContext {
        latitude,
        longitude,
        anchor_label: as_string(metadata.get("anchorLabel"))
            .unwrap_or_else(|| "market anchor".into()),
        theme: as_string(metadata.get("theme")).unwrap_or_else(|| "global-markets".into()),
        asset_class: as_string(metadata.get("assetClass")).unwrap_or_else(|| "multi-asset".into()),
        keywords: metadata_strings(metadata, "correlationKeywords"),
        related_layers: metadata_strings(metadata, "relatedLayers"),
    })
}

pub(crate) fn entity_with_context(
    id: String,
    plugin_id: &str,
    context: &SourceContext,
    timestamp: DateTime<Utc>,
    label: String,
) -> GeoEntity {
    let mut entity = GeoEntity::new(
        format!("{plugin_id}-{id}"),
        plugin_id,
        context.latitude,
        context.longitude,
        timestamp,
    );
    entity.label = Some(label);
    entity
}

pub(crate) fn shared_correlation_properties(context: &SourceContext) -> Map<String, Value> {
    let mut properties = Map::new();
    properties.insert("anchorLabel".into(), json!(context.anchor_label));
    properties.insert("theme".into(), json!(context.theme));
    properties.insert("assetClass".into(), json!(context.asset_class));
    properties.insert(
        "analysisDomains".into(),
        json!(["trading", "news", "cross-asset-correlation"]),
    );
    properties.insert("correlationKeywords".into(), json!(context.keywords));
    properties.insert("relatedLayers".into(), json!(context.related_layers));
    let mut keys = vec![
        format!("theme:{}", context.theme),
        format!("asset-class:{}", context.asset_class),
    ];
    keys.extend(
        context
            .keywords
            .iter()
            .map(|keyword| format!("keyword:{keyword}")),
    );
    properties.insert("correlationKeys".into(), json!(keys));
    properties.insert("correlationModel".into(), json!(
        "Join by market theme, asset class, source timestamp, geography-aware news events, and related geospatial layers such as shipping, energy, minerals, weather, conflict, and logistics."
    ));
    properties
}

pub fn parse_yahoo_news(
    payload: &Value,
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
) -> Vec<GeoEntity> {
    let Some(items) = payload.get("news").and_then(Value::as_array) else {
        return vec![];
    };
    items
        .iter()
        .take(limit)
        .enumerate()
        .filter_map(|(index, item)| {
            let title = as_string(item.get("title"))?;
            let id = as_string(item.get("uuid")).unwrap_or_else(|| index.to_string());
            let timestamp = item
                .get("providerPublishTime")
                .and_then(Value::as_i64)
                .and_then(|seconds| DateTime::from_timestamp(seconds, 0))
                .unwrap_or_else(Utc::now);
            let mut entity = entity_with_context(id, plugin_id, context, timestamp, title.clone());
            let mut properties = shared_correlation_properties(context);
            properties.insert("title".into(), json!(title));
            properties.insert("newsCategory".into(), json!("market-headline"));
            properties.insert("publisher".into(), item.get("publisher").cloned().unwrap_or(Value::Null));
            properties.insert("link".into(), item.get("link").cloned().unwrap_or(Value::Null));
            properties.insert("isEventLocation".into(), json!(false));
            properties.insert("geographicMeaning".into(), json!(
                "Entities are anchored to a relevant market or topic hub; article-level event geography is not implied."
            ));
            entity.properties = properties;
            Some(entity)
        })
        .collect()
}

fn numeric_series(values: &[Value]) -> Vec<Option<f64>> {
    values.iter().map(|value| as_f64(Some(value))).collect()
}

fn sma(values: &[f64], period: usize) -> Option<f64> {
    if values.len() < period {
        return None;
    }
    let slice = &values[values.len() - period..];
    Some(slice.iter().sum::<f64>() / period as f64)
}

fn round_price(value: f64) -> f64 {
    (value * 10_000.0).round() / 10_000.0
}

fn key_level(name: &str, price: Option<f64>, kind: &str) -> Option<Value> {
    price.map(|price| json!({"name": name, "price": round_price(price), "type": kind}))
}

pub fn parse_yahoo_chart_levels(
    payload: &Value,
    plugin_id: &str,
    context: &SourceContext,
) -> Vec<GeoEntity> {
    let Some(result) = payload
        .pointer("/chart/result/0")
        .filter(|value| value.is_object())
    else {
        return vec![];
    };
    let Some(quote) = result.pointer("/indicators/quote/0") else {
        return vec![];
    };
    let empty = Vec::new();
    let closes_raw = quote
        .get("close")
        .and_then(Value::as_array)
        .unwrap_or(&empty);
    let highs_raw = quote
        .get("high")
        .and_then(Value::as_array)
        .unwrap_or(&empty);
    let lows_raw = quote.get("low").and_then(Value::as_array).unwrap_or(&empty);
    let volumes_raw = quote
        .get("volume")
        .and_then(Value::as_array)
        .unwrap_or(&empty);
    let closes_raw = numeric_series(closes_raw);
    let highs_raw = numeric_series(highs_raw);
    let lows_raw = numeric_series(lows_raw);
    let volumes_raw = numeric_series(volumes_raw);
    let rows: Vec<(f64, f64, f64, f64)> = closes_raw
        .iter()
        .zip(highs_raw.iter())
        .zip(lows_raw.iter())
        .zip(volumes_raw.iter())
        .filter_map(|(((close, high), low), volume)| {
            Some(((*close)?, (*high)?, (*low)?, volume.unwrap_or(0.0)))
        })
        .collect();
    if rows.len() < 30 {
        return vec![];
    }
    let closes: Vec<f64> = rows.iter().map(|row| row.0).collect();
    let highs: Vec<f64> = rows.iter().map(|row| row.1).collect();
    let lows: Vec<f64> = rows.iter().map(|row| row.2).collect();
    let volumes: Vec<f64> = rows.iter().map(|row| row.3).collect();
    let price = result
        .pointer("/meta/regularMarketPrice")
        .and_then(|value| as_f64(Some(value)))
        .or_else(|| closes.last().copied())
        .unwrap();
    let previous_close = closes
        .get(closes.len().saturating_sub(2))
        .copied()
        .unwrap_or(price);
    let change_pct = ((price / previous_close) - 1.0) * 100.0;
    let sma20 = sma(&closes, 20);
    let sma50 = sma(&closes, 50);
    let sma200 = sma(&closes, 200);
    let high20 = highs[highs.len().saturating_sub(20)..]
        .iter()
        .fold(f64::NEG_INFINITY, |a, b| a.max(*b));
    let low20 = lows[lows.len().saturating_sub(20)..]
        .iter()
        .fold(f64::INFINITY, |a, b| a.min(*b));
    let crypto_like = context.theme.to_ascii_lowercase().contains("crypto")
        || context.asset_class.to_ascii_lowercase().contains("crypto")
        || context.theme.to_ascii_lowercase().contains("bitcoin");
    let annualization: f64 = if crypto_like { 365.0 } else { 252.0 };
    let year_start = highs.len().saturating_sub(annualization as usize);
    let high52 = highs[year_start..]
        .iter()
        .fold(f64::NEG_INFINITY, |a, b| a.max(*b));
    let low52 = lows[year_start..]
        .iter()
        .fold(f64::INFINITY, |a, b| a.min(*b));
    let mut true_ranges = Vec::new();
    for index in 1..rows.len() {
        let high = rows[index].1;
        let low = rows[index].2;
        let prior_close = rows[index - 1].0;
        true_ranges.push(
            (high - low)
                .max((high - prior_close).abs())
                .max((low - prior_close).abs()),
        );
    }
    let atr14 = sma(&true_ranges, 14);
    let returns: Vec<f64> = closes
        .windows(2)
        .filter_map(|window| (window[0] != 0.0).then_some(window[1] / window[0] - 1.0))
        .collect();
    let recent_returns = &returns[returns.len().saturating_sub(20)..];
    let mean_return = recent_returns.iter().sum::<f64>() / recent_returns.len() as f64;
    let variance = recent_returns
        .iter()
        .map(|value| (value - mean_return).powi(2))
        .sum::<f64>()
        / recent_returns.len().max(1) as f64;
    let annualized_volatility = variance.sqrt() * annualization.sqrt() * 100.0;
    let volume20 = sma(&volumes, 20);
    let latest_volume = volumes.last().copied().unwrap_or(0.0);
    let volume_ratio = volume20
        .filter(|average| *average > 0.0)
        .map(|average| latest_volume / average);
    let pivot = rows
        .get(rows.len().saturating_sub(2))
        .map(|row| (row.1 + row.2 + row.0) / 3.0);
    let midpoint = rows.len() / 2;
    let first_high = highs[..midpoint]
        .iter()
        .fold(f64::NEG_INFINITY, |a, b| a.max(*b));
    let second_high = highs[midpoint..]
        .iter()
        .fold(f64::NEG_INFINITY, |a, b| a.max(*b));
    let first_low = lows[..midpoint]
        .iter()
        .fold(f64::INFINITY, |a, b| a.min(*b));
    let second_low = lows[midpoint..]
        .iter()
        .fold(f64::INFINITY, |a, b| a.min(*b));
    let trend = match (sma50, sma200) {
        (Some(fast), Some(slow)) if price > fast && fast > slow => "bullish-above-moving-averages",
        (Some(fast), Some(slow)) if price < fast && fast < slow => "bearish-below-moving-averages",
        _ if second_high > first_high && second_low > first_low => "bullish-market-structure",
        _ if second_high < first_high && second_low < first_low => "bearish-market-structure",
        _ => "mixed-or-rangebound",
    };
    let timestamp = result
        .pointer("/meta/regularMarketTime")
        .and_then(|value| as_f64(Some(value)))
        .and_then(|seconds| DateTime::from_timestamp(seconds as i64, 0))
        .unwrap_or_else(Utc::now);
    let symbol = result
        .pointer("/meta/symbol")
        .and_then(|value| as_string(Some(value)))
        .unwrap_or_else(|| context.theme.clone());
    let mut entity = entity_with_context(
        symbol.clone(),
        plugin_id,
        context,
        timestamp,
        format!("{symbol} key levels — {trend}"),
    );
    let mut properties = shared_correlation_properties(context);
    properties.insert("symbol".into(), json!(symbol));
    properties.insert("price".into(), json!(round_price(price)));
    properties.insert("changePct".into(), json!(round_price(change_pct)));
    properties.insert("newsCategory".into(), json!("market-key-levels"));
    properties.insert(
        "sma20".into(),
        sma20
            .map(round_price)
            .map(Value::from)
            .unwrap_or(Value::Null),
    );
    properties.insert(
        "sma50".into(),
        sma50
            .map(round_price)
            .map(Value::from)
            .unwrap_or(Value::Null),
    );
    properties.insert(
        "sma200".into(),
        sma200
            .map(round_price)
            .map(Value::from)
            .unwrap_or(Value::Null),
    );
    properties.insert(
        "atr14".into(),
        atr14
            .map(round_price)
            .map(Value::from)
            .unwrap_or(Value::Null),
    );
    properties.insert(
        "annualizedVolatility20Pct".into(),
        json!(round_price(annualized_volatility)),
    );
    properties.insert(
        "volumeRatio20".into(),
        volume_ratio
            .map(round_price)
            .map(Value::from)
            .unwrap_or(Value::Null),
    );
    properties.insert("high20".into(), json!(round_price(high20)));
    properties.insert("low20".into(), json!(round_price(low20)));
    properties.insert("high52Week".into(), json!(round_price(high52)));
    properties.insert("low52Week".into(), json!(round_price(low52)));
    let key_levels: Vec<Value> = [
        key_level("20-day resistance", Some(high20), "resistance"),
        key_level("20-day support", Some(low20), "support"),
        key_level("52-week resistance", Some(high52), "major-resistance"),
        key_level("52-week support", Some(low52), "major-support"),
        key_level("20-day moving average", sma20, "moving-average"),
        key_level("50-day moving average", sma50, "moving-average"),
        key_level("200-day moving average", sma200, "moving-average"),
        key_level("daily pivot", pivot, "pivot"),
    ]
    .into_iter()
    .flatten()
    .collect();
    properties.insert("keyLevels".into(), json!(key_levels));
    properties.insert("marketStructureAnalysis".into(), json!({
        "alias": "MSA",
        "trend": trend,
        "higherHighs": second_high > first_high,
        "higherLows": second_low > first_low,
        "priceAboveSma20": sma20.is_some_and(|value| price > value),
        "priceAboveSma50": sma50.is_some_and(|value| price > value),
        "priceAboveSma200": sma200.is_some_and(|value| price > value),
        "method": "Derived from one year of daily bars: moving averages, 20/252-day extremes, prior-day pivot, ATR, volatility, and first-half versus second-half swing structure."
    }));
    entity.properties = properties;
    vec![entity]
}

fn option_mid(contract: &Value) -> Option<f64> {
    let bid = as_f64(contract.get("bid")).unwrap_or(0.0);
    let ask = as_f64(contract.get("ask")).unwrap_or(0.0);
    if bid > 0.0 && ask > 0.0 {
        Some((bid + ask) / 2.0)
    } else {
        as_f64(contract.get("lastPrice"))
    }
}

fn open_interest(contract: &Value) -> f64 {
    as_f64(contract.get("openInterest")).unwrap_or(0.0)
}

fn volume(contract: &Value) -> f64 {
    as_f64(contract.get("volume")).unwrap_or(0.0)
}

fn nearest_contract<'a>(contracts: &'a [Value], price: f64) -> Option<&'a Value> {
    contracts
        .iter()
        .filter_map(|contract| as_f64(contract.get("strike")).map(|strike| (strike, contract)))
        .min_by(|(a, _), (b, _)| (a - price).abs().total_cmp(&(b - price).abs()))
        .map(|(_, contract)| contract)
}

fn aggregate_strikes(contracts: &[Value], predicate: impl Fn(f64) -> bool) -> Vec<(f64, f64)> {
    let mut strikes: std::collections::BTreeMap<String, (f64, f64)> = Default::default();
    for contract in contracts {
        let Some(strike) = as_f64(contract.get("strike")) else {
            continue;
        };
        if !predicate(strike) {
            continue;
        }
        let entry = strikes
            .entry(format!("{strike:.4}"))
            .or_insert((strike, 0.0));
        entry.1 += open_interest(contract);
    }
    strikes.values().copied().collect()
}

fn highest_oi_strike(contracts: &[Value], predicate: impl Fn(f64) -> bool) -> Option<(f64, f64)> {
    aggregate_strikes(contracts, predicate)
        .into_iter()
        .max_by(|a, b| a.1.total_cmp(&b.1))
}

fn nearest_significant_oi_strike(
    contracts: &[Value],
    price: f64,
    predicate: impl Fn(f64) -> bool,
) -> Option<(f64, f64)> {
    let strikes = aggregate_strikes(contracts, predicate);
    let maximum = strikes.iter().map(|(_, oi)| *oi).fold(0.0_f64, f64::max);
    if maximum <= 0.0 {
        return None;
    }
    strikes
        .into_iter()
        .filter(|(_, oi)| *oi >= maximum * 0.2)
        .min_by(|a, b| (a.0 - price).abs().total_cmp(&(b.0 - price).abs()))
}

pub fn parse_yahoo_options_chain(
    payload: &Value,
    plugin_id: &str,
    context: &SourceContext,
) -> Vec<GeoEntity> {
    let Some(result) = payload
        .pointer("/optionChain/result/0")
        .filter(|value| value.is_object())
    else {
        return vec![];
    };
    let price = as_f64(result.pointer("/quote/regularMarketPrice"))
        .or_else(|| as_f64(result.pointer("/quote/fulldayPrice")))
        .unwrap_or(0.0);
    if price <= 0.0 {
        return vec![];
    }
    let Some(chain) = result.pointer("/options/0") else {
        return vec![];
    };
    let empty = Vec::new();
    let calls = chain
        .get("calls")
        .and_then(Value::as_array)
        .unwrap_or(&empty);
    let puts = chain
        .get("puts")
        .and_then(Value::as_array)
        .unwrap_or(&empty);
    if calls.is_empty() || puts.is_empty() {
        return vec![];
    }
    let call_oi: f64 = calls.iter().map(open_interest).sum();
    let put_oi: f64 = puts.iter().map(open_interest).sum();
    let call_volume: f64 = calls.iter().map(volume).sum();
    let put_volume: f64 = puts.iter().map(volume).sum();
    let atm_call = nearest_contract(calls, price);
    let atm_put = nearest_contract(puts, price);
    let atm_call_iv = atm_call.and_then(|contract| as_f64(contract.get("impliedVolatility")));
    let atm_put_iv = atm_put.and_then(|contract| as_f64(contract.get("impliedVolatility")));
    let atm_iv = match (atm_call_iv, atm_put_iv) {
        (Some(call), Some(put)) => Some((call + put) / 2.0 * 100.0),
        (Some(call), None) => Some(call * 100.0),
        (None, Some(put)) => Some(put * 100.0),
        _ => None,
    };
    let straddle = match (atm_call.and_then(option_mid), atm_put.and_then(option_mid)) {
        (Some(call), Some(put)) => Some(call + put),
        _ => None,
    };
    let expected_move_pct = straddle.map(|value| value / price * 100.0);
    let call_resistance = nearest_significant_oi_strike(calls, price, |strike| strike >= price);
    let put_support = nearest_significant_oi_strike(puts, price, |strike| strike <= price);
    let dominant_call_resistance = highest_oi_strike(calls, |strike| strike >= price);
    let dominant_put_support = highest_oi_strike(puts, |strike| strike <= price);
    let mut strikes: Vec<f64> = calls
        .iter()
        .chain(puts.iter())
        .filter_map(|contract| as_f64(contract.get("strike")))
        .collect();
    strikes.sort_by(f64::total_cmp);
    strikes.dedup_by(|a, b| (*a - *b).abs() < 0.0001);
    let max_pain = strikes
        .iter()
        .copied()
        .map(|test| {
            let call_pain: f64 = calls
                .iter()
                .filter_map(|contract| {
                    as_f64(contract.get("strike")).map(|strike| (strike, open_interest(contract)))
                })
                .map(|(strike, oi)| (test - strike).max(0.0) * oi)
                .sum();
            let put_pain: f64 = puts
                .iter()
                .filter_map(|contract| {
                    as_f64(contract.get("strike")).map(|strike| (strike, open_interest(contract)))
                })
                .map(|(strike, oi)| (strike - test).max(0.0) * oi)
                .sum();
            (test, call_pain + put_pain)
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(strike, _)| strike);
    let expiration = chain
        .get("expirationDate")
        .and_then(Value::as_i64)
        .and_then(|seconds| DateTime::from_timestamp(seconds, 0));
    let symbol = as_string(result.get("underlyingSymbol"))
        .or_else(|| as_string(result.pointer("/quote/symbol")))
        .unwrap_or_else(|| context.theme.clone());
    let timestamp = Utc::now();
    let mut entity = entity_with_context(
        symbol.clone(),
        plugin_id,
        context,
        timestamp,
        format!("{symbol} options positioning — nearest expiry"),
    );
    let mut properties = shared_correlation_properties(context);
    properties.insert("symbol".into(), json!(symbol));
    properties.insert("price".into(), json!(round_price(price)));
    properties.insert("newsCategory".into(), json!("options-positioning"));
    properties.insert(
        "expiration".into(),
        expiration
            .map(|value| value.to_rfc3339())
            .map(Value::from)
            .unwrap_or(Value::Null),
    );
    properties.insert("callOpenInterest".into(), json!(call_oi));
    properties.insert("putOpenInterest".into(), json!(put_oi));
    properties.insert(
        "putCallOpenInterestRatio".into(),
        json!(if call_oi > 0.0 { put_oi / call_oi } else { 0.0 }),
    );
    properties.insert(
        "putCallVolumeRatio".into(),
        json!(if call_volume > 0.0 {
            put_volume / call_volume
        } else {
            0.0
        }),
    );
    properties.insert(
        "atmImpliedVolatilityPct".into(),
        atm_iv
            .map(round_price)
            .map(Value::from)
            .unwrap_or(Value::Null),
    );
    properties.insert(
        "expectedMovePct".into(),
        expected_move_pct
            .map(round_price)
            .map(Value::from)
            .unwrap_or(Value::Null),
    );
    properties.insert(
        "maxPain".into(),
        max_pain
            .map(round_price)
            .map(Value::from)
            .unwrap_or(Value::Null),
    );
    let key_levels: Vec<Value> = [
        key_level(
            "put open-interest support",
            put_support.map(|value| value.0),
            "options-support",
        ),
        key_level(
            "call open-interest resistance",
            call_resistance.map(|value| value.0),
            "options-resistance",
        ),
        key_level("max pain", max_pain, "options-pinning"),
        key_level(
            "expected move high",
            straddle.map(|value| price + value),
            "expected-move",
        ),
        key_level(
            "expected move low",
            straddle.map(|value| price - value),
            "expected-move",
        ),
    ]
    .into_iter()
    .flatten()
    .collect();
    properties.insert("keyLevels".into(), json!(key_levels));
    properties.insert("marketStructureAnalysis".into(), json!({
        "alias": "MSA",
        "method": "Nearest-expiry options positioning: open-interest concentration, max pain, ATM implied volatility, put/call ratios, and expected move from the ATM straddle.",
        "putOpenInterestSupportStrike": put_support.map(|value| round_price(value.0)),
        "callOpenInterestResistanceStrike": call_resistance.map(|value| round_price(value.0)),
        "dominantPutOpenInterestStrike": dominant_put_support.map(|value| round_price(value.0)),
        "dominantCallOpenInterestStrike": dominant_call_resistance.map(|value| round_price(value.0)),
        "putOpenInterestAtSupport": put_support.map(|value| value.1),
        "callOpenInterestAtResistance": call_resistance.map(|value| value.1)
    }));
    entity.properties = properties;
    vec![entity]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn context() -> SourceContext {
        SourceContext {
            latitude: 40.7,
            longitude: -74.0,
            anchor_label: "New York".into(),
            theme: "equities".into(),
            asset_class: "equity-index".into(),
            keywords: vec!["stocks".into()],
            related_layers: vec![],
        }
    }

    #[test]
    fn parses_news_items_at_market_anchor() {
        let payload = json!({"news":[{"uuid":"1","title":"Oil rises","publisher":"Example","link":"https://example.test","providerPublishTime":1795000000}]});
        let entities = parse_yahoo_news(&payload, "test.news", &context(), 5);
        assert_eq!(entities.len(), 1);
        assert_eq!(entities[0].label.as_deref(), Some("Oil rises"));
        assert_eq!(entities[0].latitude, 40.7);
        assert_eq!(entities[0].properties["isEventLocation"], json!(false));
    }

    #[test]
    fn derives_chart_key_levels() {
        let closes: Vec<Value> = (1..=260)
            .map(|value| json!(100.0 + value as f64 / 10.0))
            .collect();
        let highs: Vec<Value> = (1..=260)
            .map(|value| json!(101.0 + value as f64 / 10.0))
            .collect();
        let lows: Vec<Value> = (1..=260)
            .map(|value| json!(99.0 + value as f64 / 10.0))
            .collect();
        let volumes: Vec<Value> = (1..=260).map(|_| json!(1000.0)).collect();
        let payload = json!({"chart":{"result":[{"meta":{"symbol":"TEST","regularMarketPrice":126.0,"regularMarketTime":1795000000},"indicators":{"quote":[{"close":closes,"high":highs,"low":lows,"volume":volumes}]}}]}});
        let entities = parse_yahoo_chart_levels(&payload, "test.levels", &context());
        assert_eq!(entities.len(), 1);
        assert!(entities[0].properties["sma200"].as_f64().unwrap() > 100.0);
        assert!(
            entities[0].properties["keyLevels"]
                .as_array()
                .unwrap()
                .len()
                >= 7
        );
    }
}
