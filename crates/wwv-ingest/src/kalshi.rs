use crate::news_geo::infer_locations;
use crate::support::{as_f64, parse_timestamp_str};
use crate::yahoo::{entity_with_context, shared_correlation_properties, SourceContext};
use chrono::Utc;
use serde_json::{json, Value};
use wwv_core::GeoEntity;

fn text(value: Option<&Value>) -> Option<String> {
    value
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}

fn market_number(market: &Value, key: &str) -> Option<f64> {
    as_f64(market.get(key)).or_else(|| as_f64(market.get(&format!("{key}_fp"))))
}

fn round_probability(value: f64) -> f64 {
    (value.clamp(0.0, 1.0) * 10_000.0).round() / 10_000.0
}

pub fn parse_kalshi_markets(
    payload: &Value,
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
) -> Vec<GeoEntity> {
    let Some(markets) = payload.get("markets").and_then(Value::as_array) else {
        return vec![];
    };
    markets
        .iter()
        .take(limit)
        .filter_map(|market| {
            let title = text(market.get("title"))?;
            let ticker = text(market.get("ticker"))?;
            let timestamp = text(market.get("updated_time"))
                .or_else(|| text(market.get("created_time")))
                .and_then(|value| parse_timestamp_str(&value))
                .unwrap_or_else(Utc::now);
            let mut entity = entity_with_context(ticker.clone(), plugin_id, context, timestamp, title.clone());
            let rules = text(market.get("rules_primary")).unwrap_or_default();
            let subtitle = text(market.get("yes_sub_title")).unwrap_or_default();
            let location_text = format!("{title} {rules} {subtitle}");
            let locations = infer_locations(&location_text);
            if let Some(location) = locations.first() {
                entity.latitude = location.latitude;
                entity.longitude = location.longitude;
            }

            let yes_bid = market_number(market, "yes_bid_dollars").or_else(|| market_number(market, "yes_bid"));
            let yes_ask = market_number(market, "yes_ask_dollars").or_else(|| market_number(market, "yes_ask"));
            let no_bid = market_number(market, "no_bid_dollars").or_else(|| market_number(market, "no_bid"));
            let no_ask = market_number(market, "no_ask_dollars").or_else(|| market_number(market, "no_ask"));
            let last_price = market_number(market, "last_price_dollars").or_else(|| market_number(market, "last_price"));
            let probability = match (yes_bid, yes_ask) {
                (Some(bid), Some(ask)) if ask >= bid => Some(round_probability((bid + ask) / 2.0)),
                _ => last_price.map(round_probability),
            };
            let spread = match (yes_bid, yes_ask) {
                // Round to 4dp before comparison: decimal subtraction leaves
                // f64 residue (0.42 - 0.32 = 0.10000000000000003) that would
                // fall off exact liquidity-band cutoffs.
                (Some(bid), Some(ask)) => Some((ask - bid) * 10_000.0).map(|s| s.round() / 10_000.0),
                _ => None,
            };
            let series = ticker.split('-').next().unwrap_or("").to_owned();

            let mut properties = shared_correlation_properties(context);
            properties.insert("title".into(), json!(title));
            properties.insert("newsCategory".into(), json!("regulated-prediction-market"));
            properties.insert("publisher".into(), json!("Kalshi"));
            properties.insert("link".into(), json!(format!("https://kalshi.com/markets/{}", series.to_lowercase())));
            properties.insert("marketTicker".into(), json!(ticker));
            properties.insert("eventTicker".into(), text(market.get("event_ticker")).map(Value::from).unwrap_or(Value::Null));
            properties.insert("seriesTicker".into(), json!(series));
            properties.insert("subtitle".into(), json!(subtitle));
            properties.insert("rulesPrimary".into(), json!(rules));
            properties.insert("status".into(), text(market.get("status")).map(Value::from).unwrap_or(Value::Null));
            properties.insert("impliedProbabilityPct".into(), probability.map(|value| json!(value * 100.0)).unwrap_or(Value::Null));
            properties.insert("lastTradePrice".into(), last_price.map(Value::from).unwrap_or(Value::Null));
            properties.insert("yesBid".into(), yes_bid.map(Value::from).unwrap_or(Value::Null));
            properties.insert("yesAsk".into(), yes_ask.map(Value::from).unwrap_or(Value::Null));
            properties.insert("noBid".into(), no_bid.map(Value::from).unwrap_or(Value::Null));
            properties.insert("noAsk".into(), no_ask.map(Value::from).unwrap_or(Value::Null));
            properties.insert("spread".into(), spread.map(Value::from).unwrap_or(Value::Null));
            properties.insert("volume".into(), market_number(market, "volume").map(Value::from).unwrap_or(Value::Null));
            properties.insert("volume24hr".into(), market_number(market, "volume_24h").map(Value::from).unwrap_or(Value::Null));
            properties.insert("openInterest".into(), market_number(market, "open_interest").map(Value::from).unwrap_or(Value::Null));
            let volume_24h = market_number(market, "volume_24h");
            let open_interest = market_number(market, "open_interest");
            // Liquidity quality: illiquid contracts print misleading implied
            // probabilities, so consumers need a machine-readable quality signal
            // rather than treating every market's mid-price as equally meaningful.
            // Transparent 0-100 composite: turnover 40pts (1k/day saturates),
            // open interest 30pts (5k saturates), spread tightness 30pts.
            let vol_score = volume_24h.map(|v| (v / 1000.0).min(1.0) * 40.0).unwrap_or(0.0);
            let oi_score = open_interest.map(|v| (v / 5000.0).min(1.0) * 30.0).unwrap_or(0.0);
            let spread_score = match spread {
                Some(s) if s <= 0.02 => 30.0,
                Some(s) if s <= 0.05 => 20.0,
                Some(s) if s <= 0.10 => 10.0,
                _ => 0.0,
            };
            let liquidity_score = (vol_score + oi_score + spread_score).round() / 1.0;
            let liquidity_quality = if liquidity_score >= 70.0 {
                "high"
            } else if liquidity_score >= 40.0 {
                "medium"
            } else if liquidity_score >= 15.0 {
                "low"
            } else {
                "illiquid"
            };
            let is_illiquid = liquidity_quality == "illiquid";
            properties.insert("liquidityScore".into(), json!(liquidity_score));
            properties.insert("liquidityQuality".into(), json!(liquidity_quality));
            properties.insert("isIlliquid".into(), json!(is_illiquid));
            properties.insert("closeTime".into(), text(market.get("close_time")).map(Value::from).unwrap_or(Value::Null));
            properties.insert("expirationValue".into(), text(market.get("expiration_value")).map(Value::from).unwrap_or(Value::Null));
            properties.insert("strikeType".into(), text(market.get("strike_type")).map(Value::from).unwrap_or(Value::Null));
            properties.insert("customStrike".into(), market.get("custom_strike").cloned().unwrap_or(Value::Null));

            let precise_event_location = locations.first().is_some_and(|location| location.kind == "city");
            properties.insert("isEventLocation".into(), json!(precise_event_location));
            properties.insert("geographicMeaning".into(), json!(if locations.first().is_some() {
                "Coordinates are inferred from explicit places in the regulated prediction-market title, subtitle, or settlement rules."
            } else {
                "No explicit place was confidently detected; the market is anchored to the configured US regulated-event-market hub."
            }));
            if let Some(location) = locations.first() {
                properties.insert("locationName".into(), json!(location.name));
                properties.insert("locationCountry".into(), json!(location.country));
                properties.insert("locationCountryCode".into(), json!(location.country_code));
                properties.insert("locationConfidence".into(), json!(location.confidence));
                properties.insert("locationMatchedTerm".into(), json!(location.matched_term));
            }

            if let Some(probability) = probability {
                let lower = (probability * 5.0).floor() / 5.0;
                let upper = (probability * 5.0).ceil() / 5.0;
                properties.insert("keyLevels".into(), json!([
                    {"name": "yes-probability pivot", "price": probability, "type": "prediction-probability"},
                    {"name": "lower 20-point probability band", "price": round_probability(lower), "type": "probability-support"},
                    {"name": "upper 20-point probability band", "price": round_probability(upper), "type": "probability-resistance"},
                    {"name": "yes bid", "price": yes_bid, "type": "bid"},
                    {"name": "yes ask", "price": yes_ask, "type": "ask"}
                ]));
                properties.insert("marketStructureAnalysis".into(), json!({
                    "alias": "MSA",
                    "method": "CFTC-regulated event-market yes/no probability, bid/ask spread, turnover, open interest, and settlement-rule context.",
                    "probability": probability,
                    "probabilityPct": probability * 100.0,
                    "bidAskSpread": spread,
                    "volume24hr": properties.get("volume24hr").cloned().unwrap_or(Value::Null),
                    "openInterest": properties.get("openInterest").cloned().unwrap_or(Value::Null),
                    "liquidityScore": liquidity_score,
                    "liquidityQuality": liquidity_quality,
                    "isIlliquid": is_illiquid
                }));
            }

            if let Some(keys) = properties.get("correlationKeys").and_then(Value::as_array).cloned() {
                let mut keys = keys;
                keys.push(json!("prediction-market"));
                keys.push(json!("regulated-event-market"));
                for location in &locations {
                    keys.push(json!(format!("place:{}", location.country_code)));
                    keys.push(json!(format!("place-name:{}", location.name)));
                }
                properties.insert("correlationKeys".into(), json!(keys));
            }
            entity.properties = properties;
            Some(entity)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::yahoo::SourceContext;

    #[test]
    fn parses_kalshi_probability_and_location() {
        let payload = json!({"markets":[{
            "ticker":"KXFED-26DEC-T4.75","title":"Will the United States federal funds rate be above 4.75%?",
            "updated_time":"2026-11-29T13:21:08.312212Z","yes_bid_dollars":"0.44","yes_ask_dollars":"0.46",
            "last_price_dollars":"0.45","volume_24h_fp":"1200","open_interest_fp":"5000"
        }]});
        let context = SourceContext {
            latitude: 38.9,
            longitude: -77.0,
            anchor_label: "Washington DC".into(),
            theme: "prediction-markets".into(),
            asset_class: "macro-political-risk".into(),
            keywords: vec![],
            related_layers: vec![],
        };
        let entities = parse_kalshi_markets(&payload, "earth.test", &context, 10);
        assert_eq!(entities.len(), 1);
        assert_eq!(entities[0].properties["impliedProbabilityPct"], json!(45.0));
        assert_eq!(entities[0].properties["locationCountryCode"], json!("US"));
        // volume_24h 1200 saturates turnover (40), OI 5000 saturates (30),
        // spread 0.02 is tight (30) — fully liquid contract scores 100/high.
        assert_eq!(entities[0].properties["liquidityQuality"], json!("high"));
        assert_eq!(entities[0].properties["isIlliquid"], json!(false));
    }

    #[test]
    fn illiquid_contract_is_flagged() {
        let payload = json!({"markets":[{
            "ticker":"KXILLIQUID-27JAN-T1","title":"Obscure forward contract?",
            "yes_bid_dollars":"0.30","yes_ask_dollars":"0.55",
            "volume_24h_fp":"3","open_interest_fp":"40"
        }]});
        let context = SourceContext {
            latitude: 38.9,
            longitude: -77.0,
            anchor_label: "Washington DC".into(),
            theme: "prediction-markets".into(),
            asset_class: "macro-political-risk".into(),
            keywords: vec![],
            related_layers: vec![],
        };
        let entities = parse_kalshi_markets(&payload, "earth.test", &context, 10);
        assert_eq!(entities.len(), 1);
        // 3/day turnover (~0.1pt), 40 OI (~0.24pt), 25-cent spread (0pts) → illiquid.
        assert_eq!(
            entities[0].properties["liquidityQuality"],
            json!("illiquid")
        );
        assert_eq!(entities[0].properties["isIlliquid"], json!(true));
    }
}
