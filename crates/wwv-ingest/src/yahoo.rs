use crate::support::{as_f64, as_string, valid_coordinates};
use chrono::{DateTime, Datelike, Utc};
use chrono_tz::America::New_York;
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

#[derive(Debug, Clone)]
struct IntradayBar {
    timestamp: DateTime<Utc>,
    open: f64,
    high: f64,
    low: f64,
    close: f64,
    volume: f64,
}

fn percent_change(current: f64, reference: f64) -> Option<f64> {
    (reference != 0.0).then_some(((current / reference) - 1.0) * 100.0)
}

/// Parse Yahoo 5-minute chart data into an intraday tactical momentum entity.
///
/// This is deliberately separate from the daily key-levels parser: intraday
/// trading needs opening-range, VWAP, relative-volume, and short-horizon
/// momentum state rather than slow daily moving-average structure.
pub fn parse_yahoo_intraday_momentum(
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
    let timestamps_raw = result
        .get("timestamp")
        .and_then(Value::as_array)
        .unwrap_or(&empty);
    let opens_raw = quote
        .get("open")
        .and_then(Value::as_array)
        .unwrap_or(&empty);
    let highs_raw = quote
        .get("high")
        .and_then(Value::as_array)
        .unwrap_or(&empty);
    let lows_raw = quote.get("low").and_then(Value::as_array).unwrap_or(&empty);
    let closes_raw = quote
        .get("close")
        .and_then(Value::as_array)
        .unwrap_or(&empty);
    let volumes_raw = quote
        .get("volume")
        .and_then(Value::as_array)
        .unwrap_or(&empty);
    let regular_open = chrono::NaiveTime::from_hms_opt(9, 30, 0).unwrap();
    let regular_close = chrono::NaiveTime::from_hms_opt(16, 0, 0).unwrap();
    let mut bars = Vec::new();
    for ((((timestamp, open), high), low), close_volume) in timestamps_raw
        .iter()
        .zip(opens_raw.iter())
        .zip(highs_raw.iter())
        .zip(lows_raw.iter())
        .zip(closes_raw.iter().zip(volumes_raw.iter()))
    {
        let (close, volume) = close_volume;
        let (Some(seconds), Some(open), Some(high), Some(low), Some(close)) = (
            timestamp.as_i64(),
            as_f64(Some(open)),
            as_f64(Some(high)),
            as_f64(Some(low)),
            as_f64(Some(close)),
        ) else {
            continue;
        };
        let Some(timestamp) = DateTime::from_timestamp(seconds, 0) else {
            continue;
        };
        let eastern = timestamp.with_timezone(&New_York);
        let time = eastern.time();
        if time < regular_open || time >= regular_close {
            continue;
        }
        bars.push(IntradayBar {
            timestamp,
            open,
            high,
            low,
            close,
            volume: as_f64(Some(volume)).unwrap_or(0.0),
        });
    }
    if bars.len() < 12 {
        return vec![];
    }
    bars.sort_by_key(|bar| bar.timestamp);

    let mut by_day: std::collections::BTreeMap<chrono::NaiveDate, Vec<IntradayBar>> =
        Default::default();
    for bar in bars {
        by_day
            .entry(bar.timestamp.with_timezone(&New_York).date_naive())
            .or_default()
            .push(bar);
    }
    let Some((latest_date, today)) = by_day.iter().next_back() else {
        return vec![];
    };

    let last = today.last().unwrap();
    let price = result
        .pointer("/meta/regularMarketPrice")
        .and_then(|value| as_f64(Some(value)))
        .unwrap_or(last.close);
    let day_open = today.first().map(|bar| bar.open).unwrap_or(last.open);
    let prior_session_close = by_day
        .iter()
        .rev()
        .nth(1)
        .and_then(|(_, rows)| rows.last())
        .map(|bar| bar.close);
    let previous_close = prior_session_close
        .or_else(|| {
            result
                .pointer("/meta/chartPreviousClose")
                .or_else(|| result.pointer("/meta/previousClose"))
                .and_then(|value| as_f64(Some(value)))
        })
        .unwrap_or(day_open);
    let day_high = today
        .iter()
        .map(|bar| bar.high)
        .fold(f64::NEG_INFINITY, f64::max);
    let day_low = today
        .iter()
        .map(|bar| bar.low)
        .fold(f64::INFINITY, f64::min);
    let opening: &[IntradayBar] = &today[..today.len().min(6)];
    let opening_high = opening
        .iter()
        .map(|bar| bar.high)
        .fold(f64::NEG_INFINITY, f64::max);
    let opening_low = opening
        .iter()
        .map(|bar| bar.low)
        .fold(f64::INFINITY, f64::min);
    let volume_sum: f64 = today.iter().map(|bar| bar.volume).sum();
    let typical_volume: f64 = today
        .iter()
        .map(|bar| ((bar.high + bar.low + bar.close) / 3.0) * bar.volume)
        .sum();
    let vwap = if volume_sum > 0.0 {
        typical_volume / volume_sum
    } else {
        today.iter().map(|bar| bar.close).sum::<f64>() / today.len() as f64
    };
    let closes: Vec<f64> = today.iter().map(|bar| bar.close).collect();
    let sma20 = sma(&closes, 20);
    let sma50 = sma(&closes, 50);
    let momentum5 = closes
        .get(closes.len().saturating_sub(6))
        .and_then(|reference| percent_change(price, *reference));
    let momentum20 = (closes.len() >= 21)
        .then(|| closes.len() - 21)
        .and_then(|index| closes.get(index))
        .and_then(|reference| percent_change(price, *reference));

    // Same-time relative volume compares equal trading windows: a prior
    // session shorter than today's elapsed window (early close) cannot
    // supply same-time volume and would understate the baseline, so it is
    // excluded rather than truncated.
    let prior_cumulative: Vec<f64> = by_day
        .iter()
        .filter(|(date, rows)| *date < latest_date && rows.len() >= today.len())
        .map(|(_, rows)| {
            rows.iter()
                .take(today.len())
                .map(|bar| bar.volume)
                .sum::<f64>()
        })
        .filter(|volume| *volume > 0.0)
        .collect();
    let relative_volume = if !prior_cumulative.is_empty() && volume_sum > 0.0 {
        let average_prior = prior_cumulative.iter().sum::<f64>() / prior_cumulative.len() as f64;
        (average_prior > 0.0).then_some(volume_sum / average_prior)
    } else {
        None
    };

    let opening_position = if price > opening_high {
        "above-opening-range"
    } else if price < opening_low {
        "below-opening-range"
    } else {
        "inside-opening-range"
    };
    let momentum5_positive = momentum5.unwrap_or(0.0) > 0.0;
    let momentum5_negative = momentum5.unwrap_or(0.0) < 0.0;
    let trend = if price > opening_high && price > vwap && momentum5_positive {
        "bullish-opening-range-breakout"
    } else if price < opening_low && price < vwap && momentum5_negative {
        "bearish-opening-range-breakdown"
    } else if price > vwap && momentum5_positive {
        "bullish-above-vwap"
    } else if price < vwap && momentum5_negative {
        "bearish-below-vwap"
    } else {
        "mixed-or-rangebound"
    };

    let now = Utc::now();
    let now_eastern = now.with_timezone(&New_York);
    let regular_session_now = now_eastern.weekday().num_days_from_monday() < 5
        && now_eastern.time() >= regular_open
        && now_eastern.time() < regular_close;
    let data_age_minutes = (now - last.timestamp).num_minutes();
    let market_open = regular_session_now && (0..=15).contains(&data_age_minutes);
    let symbol = result
        .pointer("/meta/symbol")
        .and_then(|value| as_string(Some(value)))
        .unwrap_or_else(|| context.theme.clone());
    let timestamp = result
        .pointer("/meta/regularMarketTime")
        .and_then(|value| as_f64(Some(value)))
        .and_then(|seconds| DateTime::from_timestamp(seconds as i64, 0))
        .unwrap_or(last.timestamp);

    let mut entity = entity_with_context(
        format!("{symbol}-intraday"),
        plugin_id,
        context,
        timestamp,
        format!("{symbol} intraday momentum — {trend}"),
    );
    let mut properties = shared_correlation_properties(context);
    properties.insert("symbol".into(), json!(symbol));
    properties.insert("newsCategory".into(), json!("intraday-market-momentum"));
    properties.insert("price".into(), json!(round_price(price)));
    properties.insert(
        "dayChangePct".into(),
        percent_change(price, previous_close)
            .map(round_price)
            .map(Value::from)
            .unwrap_or(Value::Null),
    );
    properties.insert("dayOpen".into(), json!(round_price(day_open)));
    properties.insert("dayHigh".into(), json!(round_price(day_high)));
    properties.insert("dayLow".into(), json!(round_price(day_low)));
    properties.insert("previousClose".into(), json!(round_price(previous_close)));
    properties.insert("vwap".into(), json!(round_price(vwap)));
    properties.insert(
        "vwapDeviationPct".into(),
        percent_change(price, vwap)
            .map(round_price)
            .map(Value::from)
            .unwrap_or(Value::Null),
    );
    properties.insert("openingRangeHigh".into(), json!(round_price(opening_high)));
    properties.insert("openingRangeLow".into(), json!(round_price(opening_low)));
    properties.insert("openingRangePosition".into(), json!(opening_position));
    properties.insert(
        "relativeVolumeVs5dSameTime".into(),
        relative_volume
            .map(round_price)
            .map(Value::from)
            .unwrap_or(Value::Null),
    );
    properties.insert(
        "momentum5BarsPct".into(),
        momentum5
            .map(round_price)
            .map(Value::from)
            .unwrap_or(Value::Null),
    );
    properties.insert(
        "momentum20BarsPct".into(),
        momentum20
            .map(round_price)
            .map(Value::from)
            .unwrap_or(Value::Null),
    );
    properties.insert(
        "sma20Intraday".into(),
        sma20
            .map(round_price)
            .map(Value::from)
            .unwrap_or(Value::Null),
    );
    properties.insert(
        "sma50Intraday".into(),
        sma50
            .map(round_price)
            .map(Value::from)
            .unwrap_or(Value::Null),
    );
    properties.insert("regularBarsToday".into(), json!(today.len()));
    properties.insert("sessionVolume".into(), json!(volume_sum));
    properties.insert("marketOpen".into(), json!(market_open));
    properties.insert("dataAgeMinutes".into(), json!(data_age_minutes));
    let key_levels: Vec<Value> = [
        key_level(
            "opening range resistance",
            Some(opening_high),
            "intraday-resistance",
        ),
        key_level(
            "opening range support",
            Some(opening_low),
            "intraday-support",
        ),
        key_level("session high", Some(day_high), "intraday-resistance"),
        key_level("session low", Some(day_low), "intraday-support"),
        key_level("VWAP", Some(vwap), "intraday-pivot"),
        key_level("previous close", Some(previous_close), "reference"),
    ]
    .into_iter()
    .flatten()
    .collect();
    properties.insert("keyLevels".into(), json!(key_levels));
    properties.insert("marketStructureAnalysis".into(), json!({
        "alias": "MSA",
        "trend": trend,
        "openingRangePosition": opening_position,
        "priceAboveVwap": price > vwap,
        "momentum5BarsPct": momentum5,
        "momentum20BarsPct": momentum20,
        "relativeVolumeVs5dSameTime": relative_volume,
        "method": "Derived from five days of regular-hours 5-minute bars: first-30-minute opening range, VWAP, same-time relative volume, intraday moving averages, and short-horizon momentum."
    }));
    entity.properties = properties;
    vec![entity]
}

/// Parse Yahoo premarket 5-minute chart data into a tactical pre-open momentum entity.
///
/// Regular-hours intraday structure is intentionally unavailable before 9:30 ET,
/// so this adapter isolates the premarket session: gap versus prior close,
/// premarket VWAP, high/low, volume, and short-horizon momentum.
pub fn parse_yahoo_premarket_momentum(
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
    let timestamps_raw = result
        .get("timestamp")
        .and_then(Value::as_array)
        .unwrap_or(&empty);
    let opens_raw = quote
        .get("open")
        .and_then(Value::as_array)
        .unwrap_or(&empty);
    let highs_raw = quote
        .get("high")
        .and_then(Value::as_array)
        .unwrap_or(&empty);
    let lows_raw = quote.get("low").and_then(Value::as_array).unwrap_or(&empty);
    let closes_raw = quote
        .get("close")
        .and_then(Value::as_array)
        .unwrap_or(&empty);
    let volumes_raw = quote
        .get("volume")
        .and_then(Value::as_array)
        .unwrap_or(&empty);
    let premarket_open = chrono::NaiveTime::from_hms_opt(4, 0, 0).unwrap();
    let regular_open = chrono::NaiveTime::from_hms_opt(9, 30, 0).unwrap();
    let regular_close = chrono::NaiveTime::from_hms_opt(16, 0, 0).unwrap();
    let mut bars = Vec::new();
    let mut regular_closes_by_day: std::collections::BTreeMap<
        chrono::NaiveDate,
        std::collections::BTreeMap<i64, f64>,
    > = Default::default();
    for ((((timestamp, open), high), low), close_volume) in timestamps_raw
        .iter()
        .zip(opens_raw.iter())
        .zip(highs_raw.iter())
        .zip(lows_raw.iter())
        .zip(closes_raw.iter().zip(volumes_raw.iter()))
    {
        let (close, volume) = close_volume;
        let (Some(seconds), Some(open), Some(high), Some(low), Some(close)) = (
            timestamp.as_i64(),
            as_f64(Some(open)),
            as_f64(Some(high)),
            as_f64(Some(low)),
            as_f64(Some(close)),
        ) else {
            continue;
        };
        let Some(timestamp) = DateTime::from_timestamp(seconds, 0) else {
            continue;
        };
        let eastern = timestamp.with_timezone(&New_York);
        let time = eastern.time();
        if time >= regular_open && time < regular_close {
            regular_closes_by_day
                .entry(eastern.date_naive())
                .or_default()
                .insert(seconds, close);
        }
        if time < premarket_open || time >= regular_open {
            continue;
        }
        bars.push(IntradayBar {
            timestamp,
            open,
            high,
            low,
            close,
            volume: as_f64(Some(volume)).unwrap_or(0.0),
        });
    }
    if bars.is_empty() {
        return vec![];
    }
    bars.sort_by_key(|bar| bar.timestamp);
    bars.dedup_by_key(|bar| bar.timestamp);
    let mut by_day: std::collections::BTreeMap<chrono::NaiveDate, Vec<IntradayBar>> =
        Default::default();
    for bar in bars {
        by_day
            .entry(bar.timestamp.with_timezone(&New_York).date_naive())
            .or_default()
            .push(bar);
    }
    let Some((today_date, today)) = by_day.iter().next_back() else {
        return vec![];
    };
    // A multi-day chart can lack today's premarket bars entirely (data lag,
    // holiday, pre-4am poll): without this guard the entity would report
    // yesterday's session as if it were live.
    if *today_date != Utc::now().with_timezone(&New_York).date_naive() {
        return vec![];
    }

    let last = today.last().unwrap();
    let price = last.close;
    let session_open = today.first().map(|bar| bar.open).unwrap_or(last.open);
    let derived_previous_close = regular_closes_by_day
        .range(..*today_date)
        .next_back()
        .and_then(|(_, closes)| closes.iter().next_back().map(|(_, close)| *close));
    let meta_previous_close = result
        .pointer("/meta/chartPreviousClose")
        .or_else(|| result.pointer("/meta/previousClose"))
        .and_then(|value| as_f64(Some(value)));
    let previous_close = derived_previous_close
        .or(meta_previous_close)
        .unwrap_or(session_open);
    let session_high = today
        .iter()
        .map(|bar| bar.high)
        .fold(f64::NEG_INFINITY, f64::max);
    let session_low = today
        .iter()
        .map(|bar| bar.low)
        .fold(f64::INFINITY, f64::min);
    let volume_sum: f64 = today.iter().map(|bar| bar.volume).sum();
    let typical_volume: f64 = today
        .iter()
        .map(|bar| ((bar.high + bar.low + bar.close) / 3.0) * bar.volume)
        .sum();
    let vwap = (volume_sum > 0.0).then(|| typical_volume / volume_sum);
    // Yahoo does not report volume for pre/post-market bars, so a true VWAP
    // is structurally unavailable premarket. The mean of typical prices is
    // the honest stand-alone mean-reversion reference — never labeled VWAP.
    let typical_price_mean = today
        .iter()
        .map(|bar| (bar.high + bar.low + bar.close) / 3.0)
        .sum::<f64>()
        / today.len() as f64;
    let reference_price = vwap.unwrap_or(typical_price_mean);
    let closes: Vec<f64> = today.iter().map(|bar| bar.close).collect();
    // finding 5: a lookback that reaches past the first bar is not the
    // labeled horizon — report unavailable instead of a shorter return
    let momentum5 = (closes.len() >= 6)
        .then(|| closes[closes.len() - 6])
        .and_then(|reference| percent_change(price, reference));
    let momentum20 = (closes.len() >= 21)
        .then(|| closes[closes.len() - 21])
        .and_then(|reference| percent_change(price, reference));
    let change_pct = percent_change(price, previous_close);
    let above_reference = price >= reference_price;
    // the typical-price comparison is always against the typical mean itself —
    // never the blended reference, or it contradicts premarketTypicalDeviationPct
    let above_typical = price >= typical_price_mean;
    let trend = match (change_pct.unwrap_or(0.0), above_reference) {
        (change, true) if change >= 0.5 => "bullish-premarket-gap",
        (change, false) if change <= -0.5 => "bearish-premarket-gap",
        (change, true) if change > 0.0 => "bullish-premarket",
        (change, false) if change < 0.0 => "bearish-premarket",
        _ => "mixed-premarket",
    };

    let now = Utc::now();
    let now_eastern = now.with_timezone(&New_York);
    let weekday = now_eastern.weekday().num_days_from_monday() < 5;
    let time = now_eastern.time();
    let postmarket_close = chrono::NaiveTime::from_hms_opt(20, 0, 0).unwrap();
    let session_state = if !weekday {
        "closed"
    } else if time >= premarket_open && time < regular_open {
        "premarket"
    } else if time >= regular_open && time < regular_close {
        "regular"
    } else if time >= regular_close && time < postmarket_close {
        "postmarket"
    } else {
        "closed"
    };
    let data_age_minutes = (now - last.timestamp).num_minutes();
    let symbol = result
        .pointer("/meta/symbol")
        .and_then(|value| as_string(Some(value)))
        .unwrap_or_else(|| context.theme.clone());

    let mut entity = entity_with_context(
        format!("{symbol}-premarket"),
        plugin_id,
        context,
        last.timestamp,
        format!("{symbol} premarket momentum — {trend}"),
    );
    let mut properties = shared_correlation_properties(context);
    properties.insert("symbol".into(), json!(symbol));
    properties.insert("newsCategory".into(), json!("premarket-market-momentum"));
    properties.insert("price".into(), json!(round_price(price)));
    properties.insert("premarketPrice".into(), json!(round_price(price)));
    properties.insert(
        "premarketChangePct".into(),
        change_pct
            .map(round_price)
            .map(Value::from)
            .unwrap_or(Value::Null),
    );
    properties.insert("premarketOpen".into(), json!(round_price(session_open)));
    properties.insert("premarketHigh".into(), json!(round_price(session_high)));
    properties.insert("premarketLow".into(), json!(round_price(session_low)));
    properties.insert("previousClose".into(), json!(round_price(previous_close)));
    properties.insert(
        "premarketVwap".into(),
        vwap.map(round_price)
            .map(Value::from)
            .unwrap_or(Value::Null),
    );
    properties.insert(
        "premarketTypicalPrice".into(),
        json!(round_price(typical_price_mean)),
    );
    properties.insert(
        "premarketTypicalDeviationPct".into(),
        percent_change(price, typical_price_mean)
            .map(round_price)
            .map(Value::from)
            .unwrap_or(Value::Null),
    );
    properties.insert(
        "premarketVwapDeviationPct".into(),
        vwap.and_then(|vwap| percent_change(price, vwap))
            .map(round_price)
            .map(Value::from)
            .unwrap_or(Value::Null),
    );
    properties.insert(
        "momentum5BarsPct".into(),
        momentum5
            .map(round_price)
            .map(Value::from)
            .unwrap_or(Value::Null),
    );
    properties.insert(
        "momentum20BarsPct".into(),
        momentum20
            .map(round_price)
            .map(Value::from)
            .unwrap_or(Value::Null),
    );
    properties.insert("premarketBars".into(), json!(today.len()));
    // zero means Yahoo reported no volume for any bar (premarket bars carry
    // null volume) — report unavailable rather than a measured-looking zero
    properties.insert(
        "premarketVolume".into(),
        if volume_sum > 0.0 {
            json!(volume_sum)
        } else {
            Value::Null
        },
    );
    properties.insert("sessionState".into(), json!(session_state));
    properties.insert("dataAgeMinutes".into(), json!(data_age_minutes));
    let key_levels: Vec<Value> = [
        key_level(
            "premarket resistance",
            Some(session_high),
            "premarket-resistance",
        ),
        key_level("premarket support", Some(session_low), "premarket-support"),
        key_level("premarket VWAP", vwap, "premarket-pivot"),
        key_level("previous close", Some(previous_close), "reference"),
    ]
    .into_iter()
    .flatten()
    .collect();
    properties.insert("keyLevels".into(), json!(key_levels));
    properties.insert("marketStructureAnalysis".into(), json!({
        "alias": "MSA",
        "trend": trend,
        "sessionState": session_state,
        "priceAbovePremarketVwap": vwap.map(|_| above_reference),
        "priceAboveTypicalPrice": above_typical,
        "premarketChangePct": change_pct,
        "momentum5BarsPct": momentum5,
        "momentum20BarsPct": momentum20,
        "method": "Derived from current-day 4:00-9:30 ET Yahoo 5-minute bars: premarket gap versus prior close, premarket VWAP, high/low, volume, and short-horizon momentum."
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

    #[test]
    fn derives_intraday_opening_range_vwap_and_relative_volume() {
        let mut timestamps = Vec::new();
        let mut opens = Vec::new();
        let mut highs = Vec::new();
        let mut lows = Vec::new();
        let mut closes = Vec::new();
        let mut volumes = Vec::new();
        for start in ["2026-11-27T14:30:00Z", "2026-11-30T14:30:00Z"] {
            let start = DateTime::parse_from_rfc3339(start).unwrap().timestamp();
            for index in 0..12 {
                let price = if index < 6 {
                    100.0 + index as f64 * 0.05
                } else {
                    100.5 + (index - 5) as f64 * 0.4
                };
                timestamps.push(json!(start + index * 300));
                opens.push(json!(price - 0.03));
                highs.push(json!(price + 0.12));
                lows.push(json!(price - 0.12));
                closes.push(json!(price));
                volumes.push(json!(1000.0 + index as f64));
            }
        }
        let payload = json!({"chart":{"result":[{"meta":{"symbol":"TEST","regularMarketPrice":103.2,"regularMarketTime":1795000000,"chartPreviousClose":99.8},"timestamp":timestamps,"indicators":{"quote":[{"open":opens,"high":highs,"low":lows,"close":closes,"volume":volumes}]}}]}});
        let entities = parse_yahoo_intraday_momentum(&payload, "test.intraday", &context());
        assert_eq!(entities.len(), 1);
        let properties = &entities[0].properties;
        assert_eq!(
            properties["openingRangePosition"],
            json!("above-opening-range")
        );
        assert_eq!(properties["previousClose"], json!(102.9));
        assert!(properties["vwap"].as_f64().unwrap() > 100.0);
        assert_eq!(properties["relativeVolumeVs5dSameTime"], json!(1.0));
        assert!(properties["keyLevels"]
            .as_array()
            .unwrap()
            .iter()
            .any(|level| level["name"] == "VWAP"));
    }
    #[test]
    fn derives_premarket_gap_vwap_and_levels() {
        // timestamps must land in today's premarket window (ET) or the
        // stale-session guard correctly drops the entity
        let today_et = Utc::now().with_timezone(&New_York).date_naive();
        let start = today_et
            .and_hms_opt(4, 0, 0)
            .unwrap()
            .and_local_timezone(New_York)
            .single()
            .unwrap()
            .timestamp();
        let mut timestamps = Vec::new();
        let mut opens = Vec::new();
        let mut highs = Vec::new();
        let mut lows = Vec::new();
        let mut closes = Vec::new();
        let mut volumes = Vec::new();
        let prior_regular_close = (today_et - chrono::Duration::days(1))
            .and_hms_opt(15, 55, 0)
            .unwrap()
            .and_local_timezone(New_York)
            .single()
            .unwrap()
            .timestamp();
        timestamps.push(json!(prior_regular_close));
        opens.push(json!(99.9));
        highs.push(json!(100.1));
        lows.push(json!(99.8));
        closes.push(json!(100.0));
        volumes.push(json!(2000.0));
        for index in 0..8 {
            let price = 101.0 + index as f64 * 0.25;
            timestamps.push(json!(start + index * 300));
            opens.push(json!(price - 0.04));
            highs.push(json!(price + 0.10));
            lows.push(json!(price - 0.10));
            closes.push(json!(price));
            volumes.push(json!(1000.0 + index as f64));
        }
        let payload = json!({"chart":{"result":[{"meta":{"symbol":"TEST","regularMarketPrice":90.0,"chartPreviousClose":90.0,"previousClose":90.0},"timestamp":timestamps,"indicators":{"quote":[{"open":opens,"high":highs,"low":lows,"close":closes,"volume":volumes}]}}]}});
        let entities = parse_yahoo_premarket_momentum(&payload, "test.premarket", &context());
        assert_eq!(entities.len(), 1);
        let properties = &entities[0].properties;
        assert_eq!(properties["previousClose"], json!(100.0));
        assert_eq!(properties["premarketPrice"], json!(102.75));
        assert!(properties["premarketChangePct"].as_f64().unwrap() > 2.7);
        assert_eq!(
            properties["marketStructureAnalysis"]["trend"],
            json!("bullish-premarket-gap")
        );
        assert!(properties["keyLevels"]
            .as_array()
            .unwrap()
            .iter()
            .any(|level| level["name"] == "premarket VWAP"));
        // premarket bars carry no volume, so VWAP is unavailable and the
        // typical-price mean is the honest reference — it must always exist
        assert!(properties["premarketTypicalPrice"].as_f64().unwrap() > 0.0);
        assert!(properties["premarketTypicalDeviationPct"]
            .as_f64()
            .is_some());
        assert_eq!(
            properties["marketStructureAnalysis"]["priceAboveTypicalPrice"],
            json!(true)
        );
    }
}
