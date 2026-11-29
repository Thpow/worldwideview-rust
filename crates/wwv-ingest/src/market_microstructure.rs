use crate::yahoo::{entity_with_context, shared_correlation_properties, SourceContext};
use chrono::{DateTime, Datelike, NaiveDate, Utc};
use serde_json::{json, Value};
use wwv_core::GeoEntity;

fn as_f64(value: Option<&Value>) -> Option<f64> {
    value.and_then(|value| {
        value
            .as_f64()
            .or_else(|| value.as_str()?.parse::<f64>().ok())
    })
}

fn round(value: f64) -> f64 {
    (value * 10000.0).round() / 10000.0
}

fn month_number(value: &str) -> Option<u32> {
    Some(match value.to_ascii_uppercase().as_str() {
        "JAN" => 1,
        "FEB" => 2,
        "MAR" => 3,
        "APR" => 4,
        "MAY" => 5,
        "JUN" => 6,
        "JUL" => 7,
        "AUG" => 8,
        "SEP" => 9,
        "OCT" => 10,
        "NOV" => 11,
        "DEC" => 12,
        _ => return None,
    })
}

#[derive(Clone)]
struct OptionRow {
    strike: f64,
    expiry: NaiveDate,
    is_call: bool,
    open_interest: f64,
    volume: f64,
    mark_iv: Option<f64>,
    underlying_price: Option<f64>,
}

fn parse_instrument(name: &str) -> Option<(NaiveDate, f64, bool)> {
    let parts: Vec<&str> = name.split('-').collect();
    if parts.len() != 4 {
        return None;
    }
    let expiry_raw = parts[1];
    let digit_len = expiry_raw
        .chars()
        .take_while(|character| character.is_ascii_digit())
        .count();
    if !(1..=2).contains(&digit_len) || expiry_raw.len() != digit_len + 5 {
        return None;
    }
    let day = expiry_raw[..digit_len].parse::<u32>().ok()?;
    let month = month_number(&expiry_raw[digit_len..digit_len + 3])?;
    let year = 2000 + expiry_raw[digit_len + 3..].parse::<i32>().ok()?;
    let expiry = NaiveDate::from_ymd_opt(year, month, day)?;
    Some((expiry, parts[2].parse::<f64>().ok()?, parts[3] == "C"))
}

fn parse_option_row(value: &Value) -> Option<OptionRow> {
    let (expiry, strike, is_call) = parse_instrument(value.get("instrument_name")?.as_str()?)?;
    Some(OptionRow {
        strike,
        expiry,
        is_call,
        open_interest: as_f64(value.get("open_interest")).unwrap_or(0.0),
        volume: as_f64(value.get("volume")).unwrap_or(0.0),
        mark_iv: as_f64(value.get("mark_iv")),
        underlying_price: as_f64(value.get("underlying_price")),
    })
}

fn nearest_strike(rows: &[&OptionRow], price: f64, below: bool) -> Option<f64> {
    let side = rows
        .iter()
        .copied()
        .filter(|row| {
            if below {
                row.strike <= price
            } else {
                row.strike >= price
            }
        })
        .collect::<Vec<_>>();
    let max_oi = side.iter().map(|row| row.open_interest).fold(0.0, f64::max);
    side.iter()
        .filter(|row| max_oi > 0.0 && row.open_interest >= max_oi * 0.2)
        .min_by(|a, b| {
            (a.strike - price)
                .abs()
                .total_cmp(&(b.strike - price).abs())
        })
        .map(|row| row.strike)
}

/// Aggregate a Deribit currency option book into nearest-expiry positioning.
pub fn parse_deribit_options(
    payload: &Value,
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
) -> Vec<GeoEntity> {
    if limit == 0 {
        return vec![];
    }
    let Some(rows) = payload.get("result").and_then(Value::as_array) else {
        return vec![];
    };
    let parsed = rows.iter().filter_map(parse_option_row).collect::<Vec<_>>();
    let Some(nearest_expiry) = parsed.iter().map(|row| row.expiry).min() else {
        return vec![];
    };
    let nearest = parsed
        .iter()
        .filter(|row| row.expiry == nearest_expiry)
        .collect::<Vec<_>>();
    if nearest.is_empty() {
        return vec![];
    }
    let price = nearest
        .iter()
        .filter_map(|row| row.underlying_price)
        .next()
        .unwrap_or(0.0);
    let call_oi: f64 = nearest
        .iter()
        .filter(|row| row.is_call)
        .map(|row| row.open_interest)
        .sum();
    let put_oi: f64 = nearest
        .iter()
        .filter(|row| !row.is_call)
        .map(|row| row.open_interest)
        .sum();
    let call_volume: f64 = nearest
        .iter()
        .filter(|row| row.is_call)
        .map(|row| row.volume)
        .sum();
    let put_volume: f64 = nearest
        .iter()
        .filter(|row| !row.is_call)
        .map(|row| row.volume)
        .sum();
    let atm = nearest
        .iter()
        .filter(|row| row.mark_iv.is_some())
        .min_by(|a, b| {
            (a.strike - price)
                .abs()
                .total_cmp(&(b.strike - price).abs())
        })
        .and_then(|row| row.mark_iv);
    let mut strikes = nearest.iter().map(|row| row.strike).collect::<Vec<_>>();
    strikes.sort_by(f64::total_cmp);
    strikes.dedup_by(|a, b| (*a - *b).abs() < 0.0001);
    let max_pain = strikes
        .iter()
        .copied()
        .map(|test| {
            let pain = nearest
                .iter()
                .map(|row| {
                    if row.is_call {
                        (test - row.strike).max(0.0) * row.open_interest
                    } else {
                        (row.strike - test).max(0.0) * row.open_interest
                    }
                })
                .sum::<f64>();
            (test, pain)
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(strike, _)| strike);
    let support = nearest_strike(&nearest, price, true);
    let resistance = nearest_strike(&nearest, price, false);
    let significant = nearest
        .iter()
        .filter(|row| row.open_interest > 0.0)
        .collect::<Vec<_>>();
    let max_oi = significant
        .iter()
        .map(|row| row.open_interest)
        .fold(0.0, f64::max);
    let mut significant_strikes = significant
        .iter()
        .filter(|row| max_oi > 0.0 && row.open_interest >= max_oi * 0.2)
        .copied()
        .collect::<Vec<_>>();
    significant_strikes.sort_by(|a, b| b.open_interest.total_cmp(&a.open_interest));
    let key_levels = significant_strikes
        .iter()
        .take(12)
        .map(|row| {
            json!({
                "type": if row.is_call { "call-open-interest" } else { "put-open-interest" },
                "strike": row.strike,
                "openInterest": row.open_interest,
                "markIvPct": row.mark_iv,
            })
        })
        .collect::<Vec<_>>();
    let currency = context.theme.to_ascii_uppercase();
    let mut entity = entity_with_context(
        format!("{currency}-nearest-options"),
        plugin_id,
        context,
        Utc::now(),
        format!("{currency} Deribit options positioning"),
    );
    let mut properties = shared_correlation_properties(context);
    properties.insert("newsCategory".into(), json!("crypto-options-positioning"));
    properties.insert("symbol".into(), json!(currency));
    properties.insert("underlyingPrice".into(), json!(price));
    properties.insert("expiration".into(), json!(nearest_expiry.to_string()));
    properties.insert("callOpenInterest".into(), json!(call_oi));
    properties.insert("putOpenInterest".into(), json!(put_oi));
    properties.insert(
        "putCallOpenInterestRatio".into(),
        json!(if call_oi > 0.0 {
            round(put_oi / call_oi)
        } else {
            0.0
        }),
    );
    properties.insert(
        "putCallVolumeRatio".into(),
        json!(if call_volume > 0.0 {
            round(put_volume / call_volume)
        } else {
            0.0
        }),
    );
    properties.insert(
        "atmImpliedVolatilityPct".into(),
        atm.map(Value::from).unwrap_or(Value::Null),
    );
    properties.insert(
        "maxPain".into(),
        max_pain.map(Value::from).unwrap_or(Value::Null),
    );
    properties.insert(
        "openInterestSupport".into(),
        support.map(Value::from).unwrap_or(Value::Null),
    );
    properties.insert(
        "openInterestResistance".into(),
        resistance.map(Value::from).unwrap_or(Value::Null),
    );
    properties.insert("keyLevels".into(), json!(key_levels));
    properties.insert("marketStructureAnalysis".into(), json!({
        "alias": "MSA",
        "scope": "nearest-expiry crypto options positioning",
        "underlyingPrice": price,
        "openInterestSupport": support,
        "openInterestResistance": resistance,
        "maxPain": max_pain,
        "interpretation": "Open-interest strikes are positioning magnets/barriers, not guaranteed support/resistance."
    }));
    if let Some(keys) = properties
        .get("correlationKeys")
        .and_then(Value::as_array)
        .cloned()
    {
        let mut keys = keys;
        keys.push(json!("asset:crypto-options"));
        keys.push(json!(format!("asset:{}", currency.to_ascii_lowercase())));
        properties.insert("correlationKeys".into(), json!(keys));
    }
    entity.properties = properties;
    vec![entity]
}

fn side_levels(value: Option<&Value>) -> Vec<(f64, f64)> {
    value
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter_map(|row| {
                    let values = row.as_array()?;
                    Some((as_f64(values.first())?, as_f64(values.get(1))?))
                })
                .collect()
        })
        .unwrap_or_default()
}

fn orderbook_entity(
    bids: Vec<(f64, f64)>,
    asks: Vec<(f64, f64)>,
    venue: &str,
    plugin_id: &str,
    context: &SourceContext,
) -> Option<GeoEntity> {
    let (best_bid, _) = *bids.first()?;
    let (best_ask, _) = *asks.first()?;
    let midpoint = (best_bid + best_ask) / 2.0;
    if midpoint <= 0.0 {
        return None;
    }
    let lower = midpoint * 0.99;
    let upper = midpoint * 1.01;
    let bid_depth: f64 = bids
        .iter()
        .filter(|(price, _)| *price >= lower)
        .map(|(price, size)| (*price) * (*size))
        .sum();
    let ask_depth: f64 = asks
        .iter()
        .filter(|(price, _)| *price <= upper)
        .map(|(price, size)| (*price) * (*size))
        .sum();
    let imbalance = if bid_depth + ask_depth > 0.0 {
        (bid_depth - ask_depth) / (bid_depth + ask_depth)
    } else {
        0.0
    };
    let spread_bps = (best_ask - best_bid) / midpoint * 10000.0;
    let symbol = context.theme.to_ascii_uppercase();
    let mut entity = entity_with_context(
        format!("{venue}-{symbol}-orderbook"),
        plugin_id,
        context,
        Utc::now(),
        format!("{symbol} {venue} order-book liquidity"),
    );
    let mut properties = shared_correlation_properties(context);
    properties.insert(
        "newsCategory".into(),
        json!("exchange-market-microstructure"),
    );
    properties.insert("venue".into(), json!(venue));
    properties.insert("symbol".into(), json!(symbol));
    properties.insert("bestBid".into(), json!(best_bid));
    properties.insert("bestAsk".into(), json!(best_ask));
    properties.insert("midpoint".into(), json!(round(midpoint)));
    properties.insert("spreadBps".into(), json!(round(spread_bps)));
    properties.insert("bidVisibleDepth1PctUsd".into(), json!(round(bid_depth)));
    properties.insert("askVisibleDepth1PctUsd".into(), json!(round(ask_depth)));
    properties.insert("depthImbalance".into(), json!(round(imbalance)));
    properties.insert(
        "liquidityBias".into(),
        json!(if imbalance > 0.1 {
            "bid-heavy"
        } else if imbalance < -0.1 {
            "ask-heavy"
        } else {
            "balanced"
        }),
    );
    let bid_depth_complete = bids.last().is_some_and(|(price, _)| *price < lower);
    let ask_depth_complete = asks.last().is_some_and(|(price, _)| *price > upper);
    properties.insert(
        "onePercentDepthCoverageComplete".into(),
        json!(bid_depth_complete && ask_depth_complete),
    );
    properties.insert(
        "depthMeasurementCaveat".into(),
        json!("Depth uses the visible levels returned by the venue API; incomplete coverage is a lower-bound liquidity estimate."),
    );
    let wall_rows = |rows: &[(f64, f64)]| {
        let mut walls = rows
            .iter()
            .map(|(price, size)| (*price, *size, (*price) * (*size)))
            .collect::<Vec<_>>();
        walls.sort_by(|a, b| b.2.total_cmp(&a.2));
        walls
            .iter()
            .take(5)
            .map(
                |(price, size, notional)| json!({"price":price,"size":size,"notionalUsd":notional}),
            )
            .collect::<Vec<_>>()
    };
    properties.insert("topBidWalls".into(), json!(wall_rows(&bids)));
    properties.insert("topAskWalls".into(), json!(wall_rows(&asks)));
    properties.insert("marketStructureAnalysis".into(), json!({
        "alias": "MSA",
        "scope": "live order-book liquidity",
        "midpoint": midpoint,
        "spreadBps": spread_bps,
        "depthImbalance": imbalance,
        "interpretation": "Positive imbalance indicates more visible bid depth than ask depth within one percent of midpoint."
    }));
    entity.properties = properties;
    Some(entity)
}

pub fn parse_coinbase_orderbook(
    payload: &Value,
    plugin_id: &str,
    context: &SourceContext,
) -> Vec<GeoEntity> {
    orderbook_entity(
        side_levels(payload.get("bids")),
        side_levels(payload.get("asks")),
        "coinbase",
        plugin_id,
        context,
    )
    .into_iter()
    .collect()
}

pub fn parse_kraken_orderbook(
    payload: &Value,
    plugin_id: &str,
    context: &SourceContext,
) -> Vec<GeoEntity> {
    let Some(book) = payload
        .get("result")
        .and_then(Value::as_object)
        .and_then(|rows| rows.values().next())
    else {
        return vec![];
    };
    orderbook_entity(
        side_levels(book.get("bids")),
        side_levels(book.get("asks")),
        "kraken",
        plugin_id,
        context,
    )
    .into_iter()
    .collect()
}

/// Parse Deribit perpetual-futures funding, basis, open interest, and liquidity state.
fn deribit_asset_slug(asset: &str) -> String {
    match asset {
        "BTC" => "bitcoin".to_owned(),
        "ETH" => "ethereum".to_owned(),
        _ => asset.to_ascii_lowercase(),
    }
}

pub fn parse_deribit_perpetual(
    payload: &Value,
    plugin_id: &str,
    context: &SourceContext,
) -> Vec<GeoEntity> {
    let Some(result) = payload.get("result").and_then(Value::as_object) else {
        return vec![];
    };
    let Some(instrument) = result.get("instrument_name").and_then(Value::as_str) else {
        return vec![];
    };
    let asset = instrument.split('-').next().unwrap_or(instrument);
    let mark_price = as_f64(result.get("mark_price"));
    let index_price = as_f64(result.get("index_price"));
    let funding_8h = as_f64(result.get("funding_8h"));
    let open_interest = as_f64(result.get("open_interest"));
    let stats = result.get("stats").and_then(Value::as_object);
    let high = stats.and_then(|value| as_f64(value.get("high")));
    let low = stats.and_then(|value| as_f64(value.get("low")));
    let volume = stats.and_then(|value| as_f64(value.get("volume")));
    let timestamp = result
        .get("timestamp")
        .and_then(Value::as_i64)
        .and_then(chrono::DateTime::from_timestamp_millis)
        .unwrap_or_else(Utc::now);
    let basis = mark_price
        .zip(index_price)
        .map(|(mark, index)| mark - index);
    let basis_pct = mark_price
        .zip(index_price)
        .and_then(|(mark, index)| (index != 0.0).then_some((mark - index) / index * 100.0));
    let funding_8h_pct = funding_8h.map(|funding| funding * 100.0);
    let annualized_funding_pct = funding_8h.map(|funding| funding * 1095.0 * 100.0);
    let state = if funding_8h.is_some_and(|funding| funding >= 0.0001) {
        "crowded-long-funding"
    } else if funding_8h.is_some_and(|funding| funding <= -0.0001) {
        "crowded-short-funding"
    } else if basis_pct.is_some_and(|basis| basis.abs() >= 0.1) {
        "elevated-perpetual-basis"
    } else {
        "normal-perpetual-positioning"
    };
    let mut entity = entity_with_context(
        format!("deribit-perpetual-{}", asset.to_ascii_lowercase()),
        plugin_id,
        context,
        timestamp,
        format!("Deribit {asset} Perpetual Positioning"),
    );
    let mut properties = shared_correlation_properties(context);
    properties.insert("newsCategory".into(), json!("crypto-derivatives"));
    properties.insert("market".into(), json!("Deribit perpetual futures"));
    properties.insert("asset".into(), json!(asset));
    properties.insert("instrumentName".into(), json!(instrument));
    properties.insert("markPrice".into(), json!(mark_price));
    properties.insert("indexPrice".into(), json!(index_price));
    properties.insert("perpetualBasis".into(), json!(basis));
    properties.insert("perpetualBasisPct".into(), json!(basis_pct));
    properties.insert("funding8h".into(), json!(funding_8h));
    properties.insert("funding8hPct".into(), json!(funding_8h_pct));
    properties.insert("annualizedFundingPct".into(), json!(annualized_funding_pct));
    properties.insert("openInterest".into(), json!(open_interest));
    properties.insert("volume24h".into(), json!(volume));
    properties.insert("high24h".into(), json!(high));
    properties.insert("low24h".into(), json!(low));
    properties.insert("positioningState".into(), json!(state));
    properties.insert(
        "keyLevels".into(),
        json!([
            {"type":"24h-support","label":"24-hour low","value":low,"unit":"USD"},
            {"type":"24h-resistance","label":"24-hour high","value":high,"unit":"USD"},
            {"type":"mark-price","label":"Perpetual mark price","value":mark_price,"unit":"USD"},
            {"type":"index-price","label":"Spot index price","value":index_price,"unit":"USD"}
        ]),
    );
    properties.insert("marketStructureAnalysis".into(), json!({
        "alias":"MSA",
        "scope":"live crypto perpetual positioning",
        "trendState":state,
        "supportLevel":low,
        "resistanceLevel":high,
        "funding8hPct":funding_8h_pct,
        "annualizedFundingPct":annualized_funding_pct,
        "perpetualBasisPct":basis_pct,
        "openInterest":open_interest,
        "interpretation":"Positive funding indicates longs paying shorts; negative funding indicates shorts paying longs. Extreme funding, basis, and rising open interest often mark crowded positioning and liquidation risk."
    }));
    properties.insert("locationType".into(), json!("crypto-perpetual-positioning"));
    properties.insert("isEventLocation".into(), json!(false));
    properties.insert(
        "correlationKeys".into(),
        json!([
            "crypto",
            "derivatives",
            "perpetual-futures",
            format!("asset:{}", asset.to_ascii_lowercase())
        ]),
    );
    properties.insert(
        "relatedLayers".into(),
        json!([
            format!("asset:{}", asset.to_ascii_lowercase()),
            "theme:crypto-volatility",
            "theme:liquidation-risk"
        ]),
    );
    entity.properties = properties;
    vec![entity]
}

/// Parse Kraken Futures perpetual tickers into ranked positioning/liquidity entities.
pub fn parse_kraken_perpetuals(
    payload: &Value,
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
) -> Vec<GeoEntity> {
    if limit == 0 {
        return vec![];
    }
    let Some(tickers) = payload.get("tickers").and_then(Value::as_array) else {
        return vec![];
    };
    let mut rows = tickers
        .iter()
        .filter(|ticker| {
            ticker.get("tag").and_then(Value::as_str) == Some("perpetual")
                && ticker.get("suspended").and_then(Value::as_bool) != Some(true)
        })
        .collect::<Vec<_>>();
    rows.sort_by(|left, right| {
        as_f64(right.get("volumeQuote"))
            .unwrap_or(0.0)
            .total_cmp(&as_f64(left.get("volumeQuote")).unwrap_or(0.0))
    });
    rows.into_iter()
        .take(limit)
        .enumerate()
        .filter_map(|(rank, ticker)| {
            let symbol = ticker.get("symbol")?.as_str()?;
            let pair = ticker.get("pair").and_then(Value::as_str).unwrap_or(symbol);
            let raw_asset = pair.split(':').next().unwrap_or(symbol);
            let asset = if raw_asset == "XBT" { "BTC" } else { raw_asset };
            let mark_price = as_f64(ticker.get("markPrice"));
            let index_price = as_f64(ticker.get("indexPrice"));
            let bid = as_f64(ticker.get("bid"));
            let ask = as_f64(ticker.get("ask"));
            let midpoint = bid.zip(ask).map(|(bid, ask)| (bid + ask) / 2.0);
            let spread_bps = bid.zip(ask).zip(midpoint).and_then(|((bid, ask), midpoint)| {
                (midpoint != 0.0).then_some((ask - bid) / midpoint * 10000.0)
            });
            let basis_pct = mark_price.zip(index_price).and_then(|(mark, index)| {
                (index != 0.0).then_some((mark - index) / index * 100.0)
            });
            let funding_rate = as_f64(ticker.get("fundingRate"));
            let funding_prediction = as_f64(ticker.get("fundingRatePrediction"));
            let relative_funding_rate = as_f64(ticker.get("relativeFundingRate"));
            let relative_funding_prediction = as_f64(ticker.get("relativeFundingRatePrediction"));
            let open_interest = as_f64(ticker.get("openInterest"));
            let volume = as_f64(ticker.get("vol24h"));
            let volume_quote = as_f64(ticker.get("volumeQuote"));
            let high = as_f64(ticker.get("high24h"));
            let low = as_f64(ticker.get("low24h"));
            let open_24h = as_f64(ticker.get("open24h"));
            let change_24h_pct = as_f64(ticker.get("change24h"));
            let timestamp = ticker
                .get("lastTime")
                .and_then(Value::as_str)
                .and_then(|value| chrono::DateTime::parse_from_rfc3339(value).ok())
                .map(|value| value.with_timezone(&Utc))
                .unwrap_or_else(Utc::now);
            let state = if relative_funding_rate.is_some_and(|funding| funding >= 0.0001) {
                "crowded-long-funding"
            } else if relative_funding_rate.is_some_and(|funding| funding <= -0.0001) {
                "crowded-short-funding"
            } else if spread_bps.is_some_and(|spread| spread >= 25.0) {
                "thin-perpetual-liquidity"
            } else if basis_pct.is_some_and(|basis| basis.abs() >= 0.1) {
                "elevated-perpetual-basis"
            } else {
                "normal-perpetual-positioning"
            };
            let mut entity = entity_with_context(
                format!("kraken-perpetual-{}", asset.to_ascii_lowercase()),
                plugin_id,
                context,
                timestamp,
                format!("Kraken {asset} Perpetual Positioning"),
            );
            let mut properties = shared_correlation_properties(context);
            properties.insert("newsCategory".into(), json!("crypto-derivatives"));
            properties.insert("market".into(), json!("Kraken Futures perpetual futures"));
            properties.insert("asset".into(), json!(asset));
            properties.insert("symbol".into(), json!(symbol));
            properties.insert("pair".into(), json!(pair));
            properties.insert("liquidityRank".into(), json!(rank + 1));
            properties.insert("markPrice".into(), json!(mark_price));
            properties.insert("indexPrice".into(), json!(index_price));
            properties.insert("bid".into(), json!(bid));
            properties.insert("ask".into(), json!(ask));
            properties.insert("midpoint".into(), json!(midpoint));
            properties.insert("spreadBps".into(), json!(spread_bps));
            properties.insert("perpetualBasisPct".into(), json!(basis_pct));
            properties.insert("fundingRate".into(), json!(funding_rate));
            properties.insert("fundingRatePrediction".into(), json!(funding_prediction));
            properties.insert("relativeFundingRate".into(), json!(relative_funding_rate));
            properties.insert("relativeFundingRatePrediction".into(), json!(relative_funding_prediction));
            properties.insert("openInterest".into(), json!(open_interest));
            properties.insert("volume24h".into(), json!(volume));
            properties.insert("volumeQuote24h".into(), json!(volume_quote));
            properties.insert("open24h".into(), json!(open_24h));
            properties.insert("change24hPct".into(), json!(change_24h_pct));
            properties.insert("high24h".into(), json!(high));
            properties.insert("low24h".into(), json!(low));
            properties.insert("positioningState".into(), json!(state));
            properties.insert("keyLevels".into(), json!([
                {"type":"24h-support","label":"24-hour low","value":low,"unit":"USD"},
                {"type":"24h-resistance","label":"24-hour high","value":high,"unit":"USD"},
                {"type":"mark-price","label":"Perpetual mark price","value":mark_price,"unit":"USD"},
                {"type":"index-price","label":"Spot index price","value":index_price,"unit":"USD"}
            ]));
            properties.insert("marketStructureAnalysis".into(), json!({
                "alias":"MSA",
                "scope":"cross-asset crypto perpetual positioning",
                "trendState":state,
                "supportLevel":low,
                "resistanceLevel":high,
                "fundingRate":funding_rate,
                "relativeFundingRate":relative_funding_rate,
                "perpetualBasisPct":basis_pct,
                "openInterest":open_interest,
                "volumeQuote24h":volume_quote,
                "interpretation":"Funding sign reveals crowded directional positioning, while spread, basis, volume, and open interest expose liquidation risk and executable perpetual-market liquidity."
            }));
            properties.insert("locationType".into(), json!("crypto-perpetual-positioning"));
            properties.insert("isEventLocation".into(), json!(false));
            properties.insert("correlationKeys".into(), json!([
                "crypto", "derivatives", "perpetual-futures", format!("asset:{}", asset.to_ascii_lowercase())
            ]));
            properties.insert("relatedLayers".into(), json!([
                format!("asset:{}", asset.to_ascii_lowercase()),
                "theme:crypto-volatility",
                "theme:liquidation-risk"
            ]));
            entity.properties = properties;
            Some(entity)
        })
        .collect()
}

/// Parse ECB euro foreign-exchange reference rates.
pub fn parse_ecb_fx(xml: &str, plugin_id: &str, context: &SourceContext) -> Vec<GeoEntity> {
    let Ok(document) = roxmltree::Document::parse(xml) else {
        return vec![];
    };
    let mut date = None;
    let mut rows = Vec::new();
    for node in document
        .descendants()
        .filter(|node| node.has_tag_name("Cube"))
    {
        if let Some(time) = node.attribute("time") {
            date = Some(time.to_owned());
        }
        if let (Some(currency), Some(rate)) = (
            node.attribute("currency"),
            node.attribute("rate")
                .and_then(|value| value.parse::<f64>().ok()),
        ) {
            rows.push((currency.to_owned(), rate));
        }
    }
    let timestamp = date
        .and_then(|value| NaiveDate::parse_from_str(&value, "%Y-%m-%d").ok())
        .and_then(|value| {
            // ECB publishes around 16:00 Central European time. Approximate the
            // EU DST rule (last Sunday in March through last Sunday in October).
            fn last_sunday(year: i32, month: u32) -> u32 {
                let mut day = 31;
                loop {
                    if let Some(date) = NaiveDate::from_ymd_opt(year, month, day) {
                        if date.weekday() == chrono::Weekday::Sun {
                            return day;
                        }
                    }
                    day -= 1;
                }
            }
            let dst_start = NaiveDate::from_ymd_opt(value.year(), 3, last_sunday(value.year(), 3))?;
            let dst_end = NaiveDate::from_ymd_opt(value.year(), 10, last_sunday(value.year(), 10))?;
            let utc_hour = if value >= dst_start && value < dst_end {
                14
            } else {
                15
            };
            value.and_hms_opt(utc_hour, 0, 0)
        })
        .map(|value| chrono::DateTime::<Utc>::from_naive_utc_and_offset(value, Utc))
        .unwrap_or_else(Utc::now);
    rows.into_iter()
        .map(|(currency, rate)| {
            let mut entity = entity_with_context(
                format!("EUR-{currency}"),
                plugin_id,
                context,
                timestamp,
                format!("ECB EUR/{currency} reference rate"),
            );
            let mut properties = shared_correlation_properties(context);
            properties.insert("newsCategory".into(), json!("central-bank-fx-reference"));
            properties.insert("baseCurrency".into(), json!("EUR"));
            properties.insert("quoteCurrency".into(), json!(currency.clone()));
            properties.insert("rate".into(), json!(rate));
            properties.insert("isOfficialReferenceRate".into(), json!(true));
        properties.insert(
            "geographicMeaning".into(),
            json!("Official ECB publication/reference-market anchor in Frankfurt; this is not an event location."),
        );
        properties.insert("isEventLocation".into(), json!(false));
            if let Some(keys) = properties
                .get("correlationKeys")
                .and_then(Value::as_array)
                .cloned()
            {
                let mut keys = keys;
                keys.push(json!(format!("fx:{}", currency.to_ascii_lowercase())));
                keys.push(json!("rates:ecb"));
                properties.insert("correlationKeys".into(), json!(keys));
            }
            entity.properties = properties;
            entity
        })
        .collect()
}

pub fn parse_deribit_volatility_index(
    payload: &Value,
    plugin_id: &str,
    context: &SourceContext,
) -> Vec<GeoEntity> {
    let Some(data) = payload.pointer("/result/data").and_then(Value::as_array) else {
        return vec![];
    };
    let mut rows = data
        .iter()
        .filter_map(|row| {
            let values = row.as_array()?;
            if values.len() < 5 {
                return None;
            }
            Some((
                values[0].as_i64()?,
                as_f64(values.get(1))?,
                as_f64(values.get(2))?,
                as_f64(values.get(3))?,
                as_f64(values.get(4))?,
            ))
        })
        .collect::<Vec<_>>();
    rows.sort_by_key(|row| row.0);
    let Some((timestamp_ms, open, high, low, close)) = rows.last().copied() else {
        return vec![];
    };
    let previous_close = rows
        .len()
        .checked_sub(2)
        .and_then(|index| rows.get(index).map(|row| row.4));
    let change_points = previous_close.map(|previous| close - previous);
    let change_pct = previous_close
        .and_then(|previous| (previous != 0.0).then_some((close - previous) / previous * 100.0));
    let asset = if plugin_id.contains("eth") {
        "ETH"
    } else {
        "BTC"
    };
    let state = if close >= 85.0 {
        "extreme-implied-volatility"
    } else if close >= 60.0 {
        "elevated-implied-volatility"
    } else if close <= 35.0 {
        "compressed-implied-volatility"
    } else {
        "normal-implied-volatility"
    };
    let timestamp = chrono::DateTime::from_timestamp_millis(timestamp_ms).unwrap_or_else(Utc::now);
    let asset_slug = deribit_asset_slug(asset);
    let mut entity = entity_with_context(
        format!("deribit-dvol-{}", asset.to_ascii_lowercase()),
        plugin_id,
        context,
        timestamp,
        format!("Deribit {asset} DVOL Volatility"),
    );
    let mut properties = shared_correlation_properties(context);
    properties.insert("newsCategory".into(), json!("crypto-volatility"));
    properties.insert("market".into(), json!("Deribit volatility index"));
    properties.insert("asset".into(), json!(asset));
    properties.insert("dvolClose".into(), json!(close));
    properties.insert("dvolOpen".into(), json!(open));
    properties.insert("dvolHigh".into(), json!(high));
    properties.insert("dvolLow".into(), json!(low));
    properties.insert("changePoints".into(), json!(change_points));
    properties.insert("changePct".into(), json!(change_pct));
    properties.insert("volatilityState".into(), json!(state));
    properties.insert("keyLevels".into(), json!([
        {"type":"volatility-support","label":"Latest DVOL low","value":low,"unit":"volatility points"},
        {"type":"volatility-resistance","label":"Latest DVOL high","value":high,"unit":"volatility points"},
        {"type":"volatility-close","label":"Latest DVOL close","value":close,"unit":"volatility points"}
    ]));
    properties.insert("marketStructureAnalysis".into(), json!({
        "alias":"MSA",
        "scope":"Deribit implied volatility index",
        "trendState":state,
        "supportLevel":low,
        "resistanceLevel":high,
        "changePoints":change_points,
        "changePct":change_pct,
        "interpretation":"Rising DVOL signals expanding option-implied volatility and demand for protection; compressed DVOL can precede volatility expansion but does not itself imply direction."
    }));
    properties.insert("locationType".into(), json!("crypto-volatility-index"));
    properties.insert("isEventLocation".into(), json!(false));
    properties.insert(
        "correlationKeys".into(),
        json!([
            "crypto",
            "volatility",
            "options",
            format!("asset:{}", asset.to_ascii_lowercase())
        ]),
    );
    properties.insert(
        "relatedLayers".into(),
        json!([
            format!("earth.deribit-{asset_slug}-perpetual"),
            format!("earth.deribit-{asset_slug}-orderbook-depth")
        ]),
    );
    entity.properties = properties;
    vec![entity]
}

pub fn parse_deribit_orderbook_depth(
    payload: &Value,
    plugin_id: &str,
    context: &SourceContext,
) -> Vec<GeoEntity> {
    let Some(result) = payload.get("result").and_then(Value::as_object) else {
        return vec![];
    };
    let Some(instrument) = result.get("instrument_name").and_then(Value::as_str) else {
        return vec![];
    };
    let asset = instrument.split('-').next().unwrap_or(instrument);
    let depth = |side: &str| -> Vec<(f64, f64)> {
        result
            .get(side)
            .and_then(Value::as_array)
            .map(|rows| {
                rows.iter()
                    .filter_map(|row| {
                        let pair = row.as_array()?;
                        Some((as_f64(pair.first())?, as_f64(pair.get(1))?))
                    })
                    .take(10)
                    .collect()
            })
            .unwrap_or_default()
    };
    let bids = depth("bids");
    let asks = depth("asks");
    if bids.is_empty() || asks.is_empty() {
        return vec![];
    }
    let bid_depth = bids.iter().map(|(_, amount)| amount).sum::<f64>();
    let ask_depth = asks.iter().map(|(_, amount)| amount).sum::<f64>();
    let imbalance = ((bid_depth + ask_depth) != 0.0)
        .then_some((bid_depth - ask_depth) / (bid_depth + ask_depth));
    let best_bid = as_f64(result.get("best_bid_price"));
    let best_ask = as_f64(result.get("best_ask_price"));
    let midpoint = best_bid.zip(best_ask).map(|(bid, ask)| (bid + ask) / 2.0);
    let spread = best_bid.zip(best_ask).map(|(bid, ask)| ask - bid);
    let spread_bps = spread
        .zip(midpoint)
        .and_then(|(spread, midpoint)| (midpoint != 0.0).then_some(spread / midpoint * 10000.0));
    let mark_price = as_f64(result.get("mark_price"));
    let index_price = as_f64(result.get("index_price"));
    let open_interest = as_f64(result.get("open_interest"));
    let stats = result.get("stats").and_then(Value::as_object);
    let high = stats.and_then(|value| as_f64(value.get("high")));
    let low = stats.and_then(|value| as_f64(value.get("low")));
    let volume_usd = stats.and_then(|value| as_f64(value.get("volume_usd")));
    let state = if imbalance.is_some_and(|value| value >= 0.2) {
        "bid-dominated-orderbook"
    } else if imbalance.is_some_and(|value| value <= -0.2) {
        "ask-dominated-orderbook"
    } else if spread_bps.is_some_and(|spread| spread <= 0.5) {
        "deep-tight-orderbook"
    } else {
        "balanced-orderbook"
    };
    let timestamp = result
        .get("timestamp")
        .and_then(Value::as_i64)
        .and_then(chrono::DateTime::from_timestamp_millis)
        .unwrap_or_else(Utc::now);
    let asset_slug = deribit_asset_slug(asset);
    let mut entity = entity_with_context(
        format!("deribit-orderbook-{}", asset.to_ascii_lowercase()),
        plugin_id,
        context,
        timestamp,
        format!("Deribit {asset} Perpetual Order Book"),
    );
    let mut properties = shared_correlation_properties(context);
    properties.insert("newsCategory".into(), json!("crypto-market-microstructure"));
    properties.insert("market".into(), json!("Deribit perpetual order book"));
    properties.insert("asset".into(), json!(asset));
    properties.insert("instrumentName".into(), json!(instrument));
    properties.insert("bestBid".into(), json!(best_bid));
    properties.insert("bestAsk".into(), json!(best_ask));
    properties.insert("midpoint".into(), json!(midpoint));
    properties.insert("spread".into(), json!(spread));
    properties.insert("spreadBps".into(), json!(spread_bps));
    properties.insert("top10BidDepth".into(), json!(bid_depth));
    properties.insert("top10AskDepth".into(), json!(ask_depth));
    properties.insert("depthImbalance".into(), json!(imbalance));
    properties.insert("markPrice".into(), json!(mark_price));
    properties.insert("indexPrice".into(), json!(index_price));
    properties.insert("openInterest".into(), json!(open_interest));
    properties.insert("volumeUsd24h".into(), json!(volume_usd));
    properties.insert("microstructureState".into(), json!(state));
    properties.insert(
        "keyLevels".into(),
        json!([
            {"type":"24h-support","label":"24-hour low","value":low,"unit":"USD"},
            {"type":"24h-resistance","label":"24-hour high","value":high,"unit":"USD"},
            {"type":"best-bid","label":"Best bid","value":best_bid,"unit":"USD"},
            {"type":"best-ask","label":"Best ask","value":best_ask,"unit":"USD"}
        ]),
    );
    properties.insert("marketStructureAnalysis".into(), json!({
        "alias":"MSA",
        "scope":"top-ten-level perpetual order-book depth",
        "trendState":state,
        "supportLevel":best_bid,
        "resistanceLevel":best_ask,
        "spreadBps":spread_bps,
        "depthImbalance":imbalance,
        "top10BidDepth":bid_depth,
        "top10AskDepth":ask_depth,
        "interpretation":"Positive imbalance indicates more displayed bid-side depth; negative imbalance indicates more displayed offer depth. Displayed crypto depth can be pulled or spoofed, so this is a short-horizon liquidity signal rather than guaranteed support/resistance."
    }));
    properties.insert("locationType".into(), json!("crypto-orderbook-depth"));
    properties.insert("isEventLocation".into(), json!(false));
    properties.insert(
        "correlationKeys".into(),
        json!([
            "crypto",
            "order-book",
            "market-microstructure",
            format!("asset:{}", asset.to_ascii_lowercase())
        ]),
    );
    properties.insert(
        "relatedLayers".into(),
        json!([
            format!("earth.deribit-{asset_slug}-perpetual"),
            "earth.kraken-crypto-perpetuals"
        ]),
    );
    entity.properties = properties;
    vec![entity]
}

fn deribit_expiry_date(instrument: &str) -> Option<NaiveDate> {
    let token = instrument.split('-').nth(1)?;
    if !(6..=7).contains(&token.len()) || token.eq_ignore_ascii_case("PERPETUAL") {
        return None;
    }
    let day_len = token.len() - 5;
    let day = token.get(..day_len)?.parse::<u32>().ok()?;
    let month = match token
        .get(day_len..day_len + 3)?
        .to_ascii_uppercase()
        .as_str()
    {
        "JAN" => 1,
        "FEB" => 2,
        "MAR" => 3,
        "APR" => 4,
        "MAY" => 5,
        "JUN" => 6,
        "JUL" => 7,
        "AUG" => 8,
        "SEP" => 9,
        "OCT" => 10,
        "NOV" => 11,
        "DEC" => 12,
        _ => return None,
    };
    let year = 2000 + token.get(token.len() - 2..)?.parse::<i32>().ok()?;
    NaiveDate::from_ymd_opt(year, month, day)
}

pub fn parse_deribit_futures_term_structure(
    payload: &Value,
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
) -> Vec<GeoEntity> {
    if limit == 0 {
        return vec![];
    }
    let Some(rows) = payload.get("result").and_then(Value::as_array) else {
        return vec![];
    };
    let asset = rows
        .iter()
        .find_map(|row| row.get("base_currency").and_then(Value::as_str))
        .unwrap_or(if plugin_id.contains("eth") {
            "ETH"
        } else {
            "BTC"
        });
    let perpetual = rows.iter().find(|row| {
        row.get("instrument_name")
            .and_then(Value::as_str)
            .is_some_and(|name| name.ends_with("PERPETUAL"))
    });
    let Some(spot_reference) = perpetual
        .and_then(|row| as_f64(row.get("mark_price")))
        .filter(|value| *value != 0.0)
    else {
        return vec![];
    };
    let now_ms = rows
        .iter()
        .filter_map(|row| row.get("creation_timestamp").and_then(Value::as_i64))
        .max()
        .unwrap_or_else(|| Utc::now().timestamp_millis());
    let timestamp = chrono::DateTime::from_timestamp_millis(now_ms).unwrap_or_else(Utc::now);
    let mut futures = rows
        .iter()
        .filter_map(|row| {
            let instrument = row.get("instrument_name").and_then(Value::as_str)?;
            let expiry = deribit_expiry_date(instrument)?;
            let mark = as_f64(row.get("mark_price"))?;
            let expiry_settlement = expiry.and_hms_opt(8, 0, 0)?;
            let seconds_to_expiry =
                DateTime::<Utc>::from_naive_utc_and_offset(expiry_settlement, Utc)
                    .signed_duration_since(timestamp)
                    .num_seconds();
            if seconds_to_expiry <= 0 {
                return None;
            }
            let days = seconds_to_expiry as f64 / 86400.0;
            let basis = mark - spot_reference;
            let basis_pct = basis / spot_reference * 100.0;
            let annualized_basis_pct = (days > 0.0).then_some(basis_pct * 365.0 / days);
            Some((
                instrument.to_owned(),
                expiry,
                days,
                mark,
                basis,
                basis_pct,
                annualized_basis_pct,
                row.clone(),
            ))
        })
        .collect::<Vec<_>>();
    futures.sort_by_key(|future| future.1);
    if futures.is_empty() {
        return vec![];
    }
    let total_open_interest = futures
        .iter()
        .filter_map(|future| as_f64(future.7.get("open_interest")))
        .sum::<f64>();
    let total_volume_usd = futures
        .iter()
        .filter_map(|future| {
            as_f64(future.7.get("volume_usd")).or_else(|| as_f64(future.7.get("volume_notional")))
        })
        .sum::<f64>();
    let front = futures.first().unwrap();
    let back = futures.last().unwrap();
    let slope_pct = back.5 - front.5;
    let positive = futures.iter().filter(|future| future.5 > 0.0).count();
    let negative = futures.iter().filter(|future| future.5 < 0.0).count();
    let state = if positive > 0 && negative > 0 {
        "mixed-futures-curve"
    } else if negative > 0 {
        if slope_pct.abs() >= 1.0 {
            "steep-backwardation-curve"
        } else {
            "backwardation-curve"
        }
    } else if positive > 0 {
        if slope_pct.abs() >= 1.0 {
            "steep-contango-curve"
        } else {
            "contango-curve"
        }
    } else {
        "flat-futures-curve"
    };
    let mut entities = Vec::new();
    let mut aggregate = entity_with_context(
        format!("deribit-term-structure-{}", asset.to_ascii_lowercase()),
        plugin_id,
        context,
        timestamp,
        format!("Deribit {asset} Futures Term Structure"),
    );
    let mut properties = shared_correlation_properties(context);
    properties.insert(
        "newsCategory".into(),
        json!("crypto-futures-term-structure"),
    );
    properties.insert("market".into(), json!("Deribit dated futures"));
    properties.insert("asset".into(), json!(asset));
    properties.insert("spotReference".into(), json!(spot_reference));
    properties.insert("futureCount".into(), json!(futures.len()));
    properties.insert("frontExpiry".into(), json!(front.1.to_string()));
    properties.insert("backExpiry".into(), json!(back.1.to_string()));
    properties.insert("frontBasisPct".into(), json!(front.5));
    properties.insert("backBasisPct".into(), json!(back.5));
    properties.insert("curveSlopePct".into(), json!(slope_pct));
    properties.insert("frontAnnualizedBasisPct".into(), json!(front.6));
    properties.insert("backAnnualizedBasisPct".into(), json!(back.6));
    properties.insert("totalOpenInterest".into(), json!(total_open_interest));
    properties.insert("totalVolumeUsd24h".into(), json!(total_volume_usd));
    properties.insert("termStructureState".into(), json!(state));
    properties.insert("keyLevels".into(), json!([
        {"type":"spot-reference","label":"Perpetual mark reference","value":spot_reference,"unit":"USD"},
        {"type":"front-future","label":front.0,"value":front.3,"unit":"USD"},
        {"type":"back-future","label":back.0,"value":back.3,"unit":"USD"}
    ]));
    properties.insert("marketStructureAnalysis".into(), json!({
        "alias":"MSA",
        "scope":"dated crypto futures curve versus perpetual mark reference",
        "trendState":state,
        "supportLevel":front.3,
        "resistanceLevel":back.3,
        "curveSlopePct":slope_pct,
        "frontAnnualizedBasisPct":front.6,
        "backAnnualizedBasisPct":back.6,
        "interpretation":"Positive basis/contango means dated futures trade above the perpetual reference and can reflect carry demand or bullish positioning; backwardation means dated futures trade below it and can reflect stress or demand for immediate exposure. The perpetual mark is a reference proxy, not a spot execution guarantee."
    }));
    properties.insert(
        "locationType".into(),
        json!("crypto-futures-term-structure"),
    );
    properties.insert("isEventLocation".into(), json!(false));
    properties.insert(
        "correlationKeys".into(),
        json!([
            "crypto",
            "futures",
            "term-structure",
            "basis",
            format!("asset:{}", asset.to_ascii_lowercase())
        ]),
    );
    let asset_slug = deribit_asset_slug(asset);
    properties.insert(
        "relatedLayers".into(),
        json!([
            format!("earth.deribit-{asset_slug}-perpetual"),
            format!("earth.deribit-{asset_slug}-options"),
            format!("earth.deribit-{asset_slug}-orderbook-depth")
        ]),
    );
    aggregate.properties = properties;
    entities.push(aggregate);

    for (instrument, expiry, days, mark, _basis, basis_pct, annualized_basis_pct, row) in
        futures.into_iter().take(limit.saturating_sub(1))
    {
        let bid = as_f64(row.get("bid_price"));
        let ask = as_f64(row.get("ask_price"));
        let spread = bid.zip(ask).map(|(bid, ask)| ask - bid);
        let open_interest = as_f64(row.get("open_interest"));
        let volume_usd =
            as_f64(row.get("volume_usd")).or_else(|| as_f64(row.get("volume_notional")));
        let future_state = if basis_pct >= 2.0 {
            "rich-positive-basis"
        } else if basis_pct <= -2.0 {
            "deep-negative-basis"
        } else if basis_pct >= 0.0 {
            "positive-basis"
        } else {
            "negative-basis"
        };
        let mut entity = entity_with_context(
            format!("deribit-future-{}", instrument.to_ascii_lowercase()),
            plugin_id,
            context,
            timestamp,
            format!("Deribit {instrument} Futures Basis"),
        );
        let mut properties = shared_correlation_properties(context);
        properties.insert(
            "newsCategory".into(),
            json!("crypto-futures-term-structure"),
        );
        properties.insert("market".into(), json!("Deribit dated futures"));
        properties.insert("asset".into(), json!(asset));
        properties.insert("instrumentName".into(), json!(instrument));
        properties.insert("expiryDate".into(), json!(expiry.to_string()));
        properties.insert("daysToExpiry".into(), json!(days));
        properties.insert("markPrice".into(), json!(mark));
        properties.insert("spotReference".into(), json!(spot_reference));
        properties.insert("basisPct".into(), json!(basis_pct));
        properties.insert("annualizedBasisPct".into(), json!(annualized_basis_pct));
        properties.insert("bidPrice".into(), json!(bid));
        properties.insert("askPrice".into(), json!(ask));
        properties.insert("spread".into(), json!(spread));
        properties.insert("openInterest".into(), json!(open_interest));
        properties.insert("volumeUsd24h".into(), json!(volume_usd));
        properties.insert("termStructureState".into(), json!(future_state));
        properties.insert("keyLevels".into(), json!([
            {"type":"spot-reference","label":"Perpetual mark reference","value":spot_reference,"unit":"USD"},
            {"type":"futures-mark","label":"Dated futures mark","value":mark,"unit":"USD"},
            {"type":"expiry","label":"Expiry date","value":expiry.to_string(),"unit":"date"}
        ]));
        properties.insert("marketStructureAnalysis".into(), json!({
            "alias":"MSA",
            "scope":"single dated futures basis point",
            "trendState":future_state,
            "supportLevel":spot_reference,
            "resistanceLevel":mark,
            "basisPct":basis_pct,
            "annualizedBasisPct":annualized_basis_pct,
            "openInterest":open_interest,
            "interpretation":"Annualized basis normalizes carry across expiries. Large positive or negative values can reflect positioning pressure, funding/carry economics, or liquidity dislocation around that expiry."
        }));
        properties.insert("locationType".into(), json!("crypto-futures-basis"));
        properties.insert("isEventLocation".into(), json!(false));
        properties.insert(
            "correlationKeys".into(),
            json!([
                "crypto",
                "futures",
                "term-structure",
                "basis",
                format!("asset:{}", asset.to_ascii_lowercase())
            ]),
        );
        properties.insert(
            "relatedLayers".into(),
            json!([
                format!("earth.deribit-{asset_slug}-perpetual"),
                format!("earth.deribit-{asset_slug}-options"),
                format!("earth.deribit-{asset_slug}-orderbook-depth")
            ]),
        );
        entity.properties = properties;
        entities.push(entity);
    }
    entities
}

pub fn parse_okx_swap_liquidity(
    payload: &Value,
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
) -> Vec<GeoEntity> {
    if limit == 0 {
        return vec![];
    }
    let Some(rows) = payload.get("data").and_then(Value::as_array) else {
        return vec![];
    };
    let mut markets = rows
        .iter()
        .filter_map(|row| {
            let instrument = row.get("instId").and_then(Value::as_str)?;
            if !instrument.ends_with("-USDT-SWAP") {
                return None;
            }
            let asset = instrument.trim_end_matches("-USDT-SWAP");
            if !matches!(
                asset,
                "BTC"
                    | "ETH"
                    | "SOL"
                    | "XRP"
                    | "DOGE"
                    | "ADA"
                    | "AVAX"
                    | "LINK"
                    | "DOT"
                    | "TRX"
                    | "LTC"
                    | "BCH"
                    | "ATOM"
                    | "NEAR"
                    | "UNI"
                    | "AAVE"
                    | "FIL"
                    | "APT"
                    | "ARB"
                    | "OP"
                    | "SUI"
                    | "SEI"
                    | "TON"
                    | "INJ"
                    | "TIA"
                    | "PEPE"
                    | "WIF"
                    | "BONK"
                    | "SHIB"
                    | "FLOKI"
                    | "HBAR"
                    | "ALGO"
                    | "XLM"
                    | "VET"
                    | "ICP"
                    | "ETC"
                    | "ENA"
                    | "ONDO"
                    | "JUP"
                    | "PYTH"
                    | "RENDER"
                    | "FET"
                    | "TAO"
                    | "WLD"
                    | "POL"
                    | "MATIC"
                    | "BNB"
                    | "MKR"
                    | "LDO"
                    | "CRV"
                    | "ZEC"
                    | "HYPE"
                    | "WLFI"
                    | "TRUMP"
                    | "PIEVERSE"
                    | "BTW"
                    | "O"
                    | "AKE"
                    | "MMT"
                    | "LAB"
                    | "PUMP"
                    | "NIGHT"
                    | "INIT"
                    | "PONS"
                    | "NES"
            ) {
                return None;
            }
            let last = as_f64(row.get("last"))?;
            let volume_base = as_f64(row.get("volCcy24h")).or_else(|| as_f64(row.get("vol24h")))?;
            let row_timestamp = row
                .get("ts")
                .and_then(Value::as_str)
                .and_then(|raw| raw.parse::<i64>().ok())
                .and_then(chrono::DateTime::from_timestamp_millis)
                .unwrap_or_else(Utc::now);
            Some((
                instrument.to_owned(),
                last,
                volume_base,
                row_timestamp,
                row.clone(),
            ))
        })
        .collect::<Vec<_>>();
    markets.sort_by(|left, right| (right.1 * right.2).total_cmp(&(left.1 * left.2)));
    let mut entities = Vec::new();
    for (rank, (instrument, last, volume_base, timestamp, row)) in
        markets.into_iter().take(limit).enumerate()
    {
        let asset = instrument.trim_end_matches("-USDT-SWAP");
        let volume_usd = volume_base * last;
        let bid = as_f64(row.get("bidPx"));
        let ask = as_f64(row.get("askPx"));
        let high = as_f64(row.get("high24h"));
        let low = as_f64(row.get("low24h"));
        let open = as_f64(row.get("open24h"));
        let spread = bid.zip(ask).map(|(bid, ask)| ask - bid);
        let spread_bps = spread.and_then(|spread| (last != 0.0).then_some(spread / last * 10000.0));
        let change_pct =
            open.and_then(|open| (open != 0.0).then_some((last - open) / open * 100.0));
        let state = if spread_bps.is_some_and(|spread| spread >= 8.0) {
            "wide-swap-spread"
        } else if change_pct.is_some_and(|change| change.abs() >= 8.0) {
            "high-velocity-swap"
        } else if rank < 10 {
            "liquid-swap-market"
        } else {
            "normal-swap-liquidity"
        };
        let mut entity = entity_with_context(
            format!("okx-swap-{}", asset.to_ascii_lowercase()),
            plugin_id,
            context,
            timestamp,
            format!("OKX {asset} USDT Perpetual Liquidity"),
        );
        let mut properties = shared_correlation_properties(context);
        properties.insert("newsCategory".into(), json!("crypto-market-microstructure"));
        properties.insert("market".into(), json!("OKX USDT perpetual swaps"));
        properties.insert("asset".into(), json!(asset));
        properties.insert("instrumentName".into(), json!(instrument));
        properties.insert("liquidityRank".into(), json!(rank + 1));
        properties.insert("lastPrice".into(), json!(last));
        properties.insert("bestBid".into(), json!(bid));
        properties.insert("bestAsk".into(), json!(ask));
        properties.insert("spreadBps".into(), json!(spread_bps));
        properties.insert("volumeBase24h".into(), json!(volume_base));
        properties.insert("volumeUsd24hEstimate".into(), json!(volume_usd));
        properties.insert("changePct24h".into(), json!(change_pct));
        properties.insert("high24h".into(), json!(high));
        properties.insert("low24h".into(), json!(low));
        properties.insert("microstructureState".into(), json!(state));
        properties.insert(
            "keyLevels".into(),
            json!([
                {"type":"24h-support","label":"24-hour low","value":low,"unit":"USDT"},
                {"type":"24h-resistance","label":"24-hour high","value":high,"unit":"USDT"},
                {"type":"last-price","label":"Last trade","value":last,"unit":"USDT"}
            ]),
        );
        properties.insert("marketStructureAnalysis".into(), json!({
            "alias":"MSA",
            "scope":"OKX USDT perpetual swap liquidity",
            "trendState":state,
            "supportLevel":low,
            "resistanceLevel":high,
            "spreadBps":spread_bps,
            "changePct24h":change_pct,
            "volumeUsd24hEstimate":volume_usd,
            "interpretation":"Ranked by estimated quote-volume proxy from public ticker volume times last price. Wide spreads or extreme one-day moves indicate fragile short-horizon crypto liquidity, but this ticker feed does not include funding or open interest."
        }));
        properties.insert("locationType".into(), json!("crypto-swap-liquidity"));
        properties.insert("isEventLocation".into(), json!(false));
        properties.insert(
            "correlationKeys".into(),
            json!([
                "crypto",
                "perpetual-futures",
                "liquidity",
                format!("asset:{}", asset.to_ascii_lowercase()),
                format!("ticker:{}", asset.to_ascii_lowercase())
            ]),
        );
        properties.insert(
            "relatedLayers".into(),
            json!([
                "earth.kraken-crypto-perpetuals",
                "earth.deribit-bitcoin-perpetual",
                "earth.deribit-ethereum-perpetual"
            ]),
        );
        entity.properties = properties;
        entities.push(entity);
    }
    entities
}

fn parse_okx_option_instrument(instrument: &str) -> Option<(NaiveDate, f64, bool)> {
    let parts: Vec<&str> = instrument.split('-').collect();
    if parts.len() < 5 {
        return None;
    }
    let expiry_raw = parts[parts.len() - 3];
    if expiry_raw.len() != 6
        || !expiry_raw
            .chars()
            .all(|character| character.is_ascii_digit())
    {
        return None;
    }
    let year = 2000 + expiry_raw[..2].parse::<i32>().ok()?;
    let month = expiry_raw[2..4].parse::<u32>().ok()?;
    let day = expiry_raw[4..6].parse::<u32>().ok()?;
    Some((
        NaiveDate::from_ymd_opt(year, month, day)?,
        parts[parts.len() - 2].parse::<f64>().ok()?,
        parts[parts.len() - 1] == "C",
    ))
}

pub fn parse_okx_options_greeks(
    payload: &Value,
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
) -> Vec<GeoEntity> {
    if limit == 0 {
        return vec![];
    }
    let Some(rows) = payload.get("data").and_then(Value::as_array) else {
        return vec![];
    };
    let mut contracts = rows
        .iter()
        .filter_map(|row| {
            let instrument = row.get("instId")?.as_str()?;
            let (expiry, strike, is_call) = parse_okx_option_instrument(instrument)?;
            let forward = as_f64(row.get("fwdPx"))?;
            let mark_iv = as_f64(row.get("markVol"))?;
            let delta = as_f64(row.get("deltaBS")).or_else(|| as_f64(row.get("delta")))?;
            let gamma = as_f64(row.get("gammaBS")).or_else(|| as_f64(row.get("gamma")))?;
            let vega = as_f64(row.get("vegaBS")).or_else(|| as_f64(row.get("vega")))?;
            let theta = as_f64(row.get("thetaBS")).or_else(|| as_f64(row.get("theta")))?;
            let timestamp = row
                .get("ts")
                .and_then(Value::as_str)
                .and_then(|raw| raw.parse::<i64>().ok())
                .and_then(DateTime::from_timestamp_millis)
                .unwrap_or_else(Utc::now);
            Some((
                row.clone(),
                instrument.to_owned(),
                expiry,
                strike,
                is_call,
                forward,
                mark_iv,
                delta,
                gamma,
                vega,
                theta,
                timestamp,
            ))
        })
        .collect::<Vec<_>>();
    if contracts.is_empty() {
        return vec![];
    }
    let unified_count = contracts
        .iter()
        .filter(|contract| contract.1.contains("-USD_UM-"))
        .count();
    let use_unified = unified_count * 2 > contracts.len();
    contracts.retain(|contract| contract.1.contains("-USD_UM-") == use_unified);
    let settlement_family = if use_unified {
        "unified-margin"
    } else {
        "coin-margined"
    };
    contracts.sort_by_key(|(_, _, expiry, ..)| *expiry);
    let earliest = contracts[0].2;
    let forward = contracts
        .iter()
        .find(|contract| contract.2 == earliest)
        .map(|contract| contract.5)
        .unwrap_or(contracts[0].5);
    let near = contracts
        .iter()
        .filter(|contract| {
            contract.2 == earliest
                && contract.6 > 0.0
                && contract.7.abs() >= 0.35
                && contract.7.abs() <= 0.65
        })
        .collect::<Vec<_>>();
    let mut venue_atm_values = contracts
        .iter()
        .filter(|contract| contract.2 == earliest)
        .filter_map(|contract| as_f64(contract.0.get("volLv")))
        .filter(|value| *value > 0.0)
        .collect::<Vec<_>>();
    venue_atm_values.sort_by(f64::total_cmp);
    let venue_atm =
        (!venue_atm_values.is_empty()).then(|| venue_atm_values[venue_atm_values.len() / 2]);
    let atm_iv = venue_atm.unwrap_or_else(|| {
        if near.is_empty() {
            contracts.iter().map(|contract| contract.6).sum::<f64>() / contracts.len() as f64
        } else {
            near.iter().map(|contract| contract.6).sum::<f64>() / near.len() as f64
        }
    });
    let smile_wing = contracts
        .iter()
        .filter(|contract| {
            contract.2 == earliest
                && contract.6 > 0.0
                && forward != 0.0
                && contract.3 / forward >= 0.7
                && contract.3 / forward <= 1.3
        })
        .collect::<Vec<_>>();
    let puts = smile_wing
        .iter()
        .filter(|contract| !contract.4 && contract.3 < forward)
        .collect::<Vec<_>>();
    let calls = smile_wing
        .iter()
        .filter(|contract| contract.4 && contract.3 > forward)
        .collect::<Vec<_>>();
    let tolerance = forward.abs() * 0.015;
    let mut used_calls = std::collections::HashSet::new();
    let matched_skews = puts
        .iter()
        .filter_map(|put| {
            let put_distance = forward - put.3;
            let best = calls
                .iter()
                .enumerate()
                .filter(|(index, _)| !used_calls.contains(index))
                .map(|(index, call)| (index, call, ((call.3 - forward) - put_distance).abs()))
                .filter(|(_, _, distance_error)| *distance_error <= tolerance)
                .min_by(|left, right| left.2.total_cmp(&right.2));
            best.and_then(|(index, call, _)| used_calls.insert(index).then_some(put.6 - call.6))
        })
        .collect::<Vec<_>>();
    let skew = if matched_skews.is_empty() {
        None
    } else {
        Some(matched_skews.iter().sum::<f64>() / matched_skews.len() as f64)
    };
    let timestamp = contracts
        .iter()
        .map(|contract| contract.11)
        .max()
        .unwrap_or_else(Utc::now);
    let surface_state = if atm_iv >= 0.8 {
        "extreme-implied-volatility"
    } else if skew.is_some_and(|value| value >= 0.05) {
        "downside-put-skew"
    } else if skew.is_some_and(|value| value <= -0.05) {
        "upside-call-skew"
    } else {
        "balanced-volatility-surface"
    };
    let mut entities = Vec::new();
    let mut aggregate = entity_with_context(
        format!(
            "{}-volatility-surface",
            plugin_id.rsplit('.').next().unwrap_or(plugin_id)
        ),
        plugin_id,
        context,
        timestamp,
        format!(
            "OKX {} Options Volatility Surface",
            context.theme.to_ascii_uppercase()
        ),
    );
    let mut properties = shared_correlation_properties(context);
    properties.insert("newsCategory".into(), json!("crypto-options-greeks"));
    properties.insert("market".into(), json!("OKX crypto options"));
    properties.insert("asset".into(), json!(context.theme.to_ascii_uppercase()));
    properties.insert("optionSettlementFamily".into(), json!(settlement_family));
    properties.insert("contractCount".into(), json!(contracts.len()));
    properties.insert("nearestExpiry".into(), json!(earliest.to_string()));
    properties.insert("forwardPrice".into(), json!(forward));
    properties.insert("atmImpliedVolatility".into(), json!(round(atm_iv)));
    properties.insert("putCallSkew".into(), json!(skew.map(round)));
    properties.insert("volatilitySurfaceState".into(), json!(surface_state));
    properties.insert("keyLevels".into(), json!([
        {"type":"forward","label":"Nearest-expiry forward","value":forward,"unit":"USD"},
        {"type":"expiry","label":"Nearest option expiry","value":earliest.to_string(),"unit":"date"},
        {"type":"atm-iv","label":"Near-the-money implied volatility","value":round(atm_iv),"unit":"decimal"}
    ]));
    properties.insert("marketStructureAnalysis".into(), json!({
        "alias":"MSA",
        "scope":"OKX option volatility surface",
        "trendState":surface_state,
        "supportLevel":forward * (1.0 - atm_iv / 7.0),
        "resistanceLevel":forward * (1.0 + atm_iv / 7.0),
        "atmImpliedVolatility":round(atm_iv),
        "putCallSkew":skew.map(round),
        "interpretation":"ATM implied volatility approximates one-standard-deviation movement. The support/resistance estimates use one week of ATM volatility around the nearest forward as a tradable key-level envelope. OKX opt-summary provides Greeks and implied volatility but not open interest or trade volume."
    }));
    properties.insert(
        "locationType".into(),
        json!("crypto-options-volatility-surface"),
    );
    properties.insert("isEventLocation".into(), json!(false));
    properties.insert(
        "correlationKeys".into(),
        json!([
            "crypto",
            "options",
            "volatility",
            "greeks",
            format!("asset:{}", context.theme.to_ascii_lowercase()),
            format!("ticker:{}", context.theme.to_ascii_lowercase())
        ]),
    );
    properties.insert(
        "relatedLayers".into(),
        json!([
            "earth.okx-crypto-swap-liquidity",
            "earth.deribit-bitcoin-options",
            "earth.deribit-ethereum-options",
            "earth.deribit-bitcoin-orderbook-depth",
            "earth.deribit-ethereum-orderbook-depth"
        ]),
    );
    aggregate.properties = properties;
    entities.push(aggregate);

    contracts.sort_by(|left, right| {
        let left_score = left.8.abs() * left.9.abs() * (1.0 - (left.7.abs() - 0.5).abs());
        let right_score = right.8.abs() * right.9.abs() * (1.0 - (right.7.abs() - 0.5).abs());
        right_score.total_cmp(&left_score)
    });
    for (
        row,
        instrument,
        expiry,
        strike,
        is_call,
        forward,
        mark_iv,
        delta,
        gamma,
        vega,
        theta,
        timestamp,
    ) in contracts.into_iter().take(limit.saturating_sub(1))
    {
        let side = if is_call { "Call" } else { "Put" };
        let mut entity = entity_with_context(
            format!("okx-option-{}", instrument.to_ascii_lowercase()),
            plugin_id,
            context,
            timestamp,
            format!(
                "OKX {} {} {} Option Greeks",
                context.theme.to_ascii_uppercase(),
                expiry,
                side
            ),
        );
        let bid_iv = as_f64(row.get("bidVol")).filter(|value| *value > 0.0);
        let ask_iv = as_f64(row.get("askVol")).filter(|value| *value > 0.0);
        let iv_spread = bid_iv
            .zip(ask_iv)
            .map(|(bid, ask)| ask - bid)
            .filter(|value| *value >= 0.0);
        let moneyness = if forward != 0.0 {
            strike / forward
        } else {
            0.0
        };
        let state = if mark_iv >= 0.9 {
            "extreme-implied-volatility"
        } else if iv_spread.is_some_and(|value| value >= 0.08) {
            "wide-volatility-spread"
        } else if delta.abs() >= 0.65 {
            "directional-delta-positioning"
        } else {
            "liquid-greeks-reference"
        };
        let mut properties = shared_correlation_properties(context);
        properties.insert("newsCategory".into(), json!("crypto-options-greeks"));
        properties.insert("market".into(), json!("OKX crypto options"));
        properties.insert("asset".into(), json!(context.theme.to_ascii_uppercase()));
        properties.insert("optionSettlementFamily".into(), json!(settlement_family));
        properties.insert("instrumentName".into(), json!(instrument));
        properties.insert("optionType".into(), json!(side));
        properties.insert("expiryDate".into(), json!(expiry.to_string()));
        properties.insert("strike".into(), json!(strike));
        properties.insert("forwardPrice".into(), json!(forward));
        properties.insert("moneyness".into(), json!(round(moneyness)));
        properties.insert("markImpliedVolatility".into(), json!(round(mark_iv)));
        properties.insert("bidImpliedVolatility".into(), json!(bid_iv));
        properties.insert("askImpliedVolatility".into(), json!(ask_iv));
        properties.insert("impliedVolatilitySpread".into(), json!(iv_spread));
        properties.insert("delta".into(), json!(delta));
        properties.insert("gamma".into(), json!(gamma));
        properties.insert("vega".into(), json!(vega));
        properties.insert("theta".into(), json!(theta));
        properties.insert("optionsState".into(), json!(state));
        properties.insert(
            "keyLevels".into(),
            json!([
                {"type":"strike","label":"Option strike","value":strike,"unit":"USD"},
                {"type":"forward","label":"Underlying forward","value":forward,"unit":"USD"},
                {"type":"expiry","label":"Expiry date","value":expiry.to_string(),"unit":"date"}
            ]),
        );
        properties.insert("marketStructureAnalysis".into(), json!({
            "alias":"MSA",
            "scope":"single OKX option Greeks surface point",
            "trendState":state,
            "supportLevel":strike.min(forward),
            "resistanceLevel":strike.max(forward),
            "delta":delta,
            "gamma":gamma,
            "vega":vega,
            "theta":theta,
            "interpretation":"Contract selection emphasizes high gamma/vega exposure near the money. Wide implied-volatility spreads indicate uncertain or fragile option liquidity; Greeks are venue snapshots and the public opt-summary endpoint does not provide open interest or volume."
        }));
        properties.insert("locationType".into(), json!("crypto-option-contract"));
        properties.insert("isEventLocation".into(), json!(false));
        properties.insert(
            "correlationKeys".into(),
            json!([
                "crypto",
                "options",
                "volatility",
                "greeks",
                format!("asset:{}", context.theme.to_ascii_lowercase()),
                format!("ticker:{}", context.theme.to_ascii_lowercase())
            ]),
        );
        properties.insert(
            "relatedLayers".into(),
            json!([
                "earth.okx-crypto-swap-liquidity",
                "earth.deribit-bitcoin-options",
                "earth.deribit-ethereum-options"
            ]),
        );
        entity.properties = properties;
        entities.push(entity);
    }
    entities
}

#[cfg(test)]
mod tests {
    use super::*;

    fn context() -> SourceContext {
        SourceContext {
            latitude: 25.0,
            longitude: 55.0,
            anchor_label: "test".into(),
            theme: "BTC".into(),
            asset_class: "crypto".into(),
            keywords: vec!["Bitcoin".into()],
            related_layers: vec![],
        }
    }

    #[test]
    fn deribit_accepts_single_digit_expiry_dates() {
        let (date, strike, is_call) = parse_instrument("BTC-1DEC26-60000-C").unwrap();
        assert_eq!(date.to_string(), "2026-12-01");
        assert_eq!(strike, 60000.0);
        assert!(is_call);
    }

    #[test]
    fn deribit_perpetual_calculates_funding_basis_and_state() {
        let payload = json!({
            "result": {
                "instrument_name":"BTC-PERPETUAL",
                "timestamp":1795915873291i64,
                "mark_price":59150.0,
                "index_price":59100.0,
                "funding_8h":0.0002,
                "open_interest":812668610.0,
                "stats":{"high":60000.0,"low":58000.0,"volume":1000.0}
            }
        });
        let entities = parse_deribit_perpetual(&payload, "test.perp", &context());
        assert_eq!(entities.len(), 1);
        assert_eq!(
            entities[0].properties["positioningState"],
            json!("crowded-long-funding")
        );
        assert_eq!(entities[0].properties["annualizedFundingPct"], json!(21.9));
    }

    #[test]
    fn kraken_perpetuals_rank_liquidity_and_normalize_bitcoin() {
        let payload = json!({
            "tickers":[
                {"symbol":"PF_ETHUSD","tag":"perpetual","pair":"ETH:USD","lastTime":"2026-11-29T01:30:00Z","markPrice":1600.0,"indexPrice":1601.0,"bid":1599.0,"ask":1601.0,"vol24h":10.0,"volumeQuote":16000.0,"openInterest":100.0,"high24h":1700.0,"low24h":1500.0,"relativeFundingRate":0.0,"suspended":false},
                {"symbol":"PF_XBTUSD","tag":"perpetual","pair":"XBT:USD","lastTime":"2026-11-29T01:30:00Z","markPrice":60000.0,"indexPrice":59900.0,"bid":59990.0,"ask":60010.0,"vol24h":2.0,"volumeQuote":120000.0,"openInterest":500.0,"high24h":61000.0,"low24h":59000.0,"relativeFundingRate":0.0002,"suspended":false},
                {"symbol":"FF_SOLUSD_261225","tag":"month","pair":"SOL:USD","volumeQuote":999999.0}
            ]
        });
        let entities = parse_kraken_perpetuals(&payload, "test.kraken-perp", &context(), 10);
        assert_eq!(entities.len(), 2);
        assert_eq!(entities[0].properties["asset"], json!("BTC"));
        assert_eq!(entities[0].properties["liquidityRank"], json!(1));
        assert_eq!(
            entities[0].properties["positioningState"],
            json!("crowded-long-funding")
        );
    }

    #[test]
    fn coinbase_orderbook_calculates_spread_and_imbalance() {
        let payload = json!({
            "bids": [["100.0", "2", 1], ["99.0", "1", 1]],
            "asks": [["101.0", "1", 1], ["102.0", "2", 1]]
        });
        let entities = parse_coinbase_orderbook(&payload, "test.book", &context());
        assert_eq!(entities.len(), 1);
        assert_eq!(entities[0].properties["liquidityBias"], json!("bid-heavy"));
        assert!(entities[0].properties["spreadBps"].as_f64().unwrap() > 99.0);
    }
}
