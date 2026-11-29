use crate::news_geo::infer_locations;
use crate::support::{as_f64, as_string, parse_timestamp_str};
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

fn encoded_values(value: Option<&Value>) -> Vec<Value> {
    match value {
        Some(Value::String(raw)) => serde_json::from_str(raw).unwrap_or_default(),
        Some(Value::Array(values)) => values.clone(),
        _ => vec![],
    }
}

fn encoded_strings(value: Option<&Value>) -> Vec<String> {
    encoded_values(value)
        .iter()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect()
}

fn encoded_numbers(value: Option<&Value>) -> Vec<f64> {
    encoded_values(value)
        .iter()
        .filter_map(|value| as_f64(Some(value)))
        .collect()
}

fn round_probability(value: f64) -> f64 {
    (value.clamp(0.0, 1.0) * 10_000.0).round() / 10_000.0
}

pub fn parse_polymarket_markets(
    payload: &Value,
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
) -> Vec<GeoEntity> {
    let Some(markets) = payload.as_array() else {
        return vec![];
    };
    markets
        .iter()
        .take(limit)
        .filter_map(|market| {
            let question = text(market.get("question"))?;
            let id = text(market.get("id"))
                .or_else(|| text(market.get("slug")))
                .unwrap_or_else(|| question.clone());
            let timestamp = text(market.get("updatedAt"))
                .and_then(|value| parse_timestamp_str(&value))
                .unwrap_or_else(Utc::now);
            let mut entity = entity_with_context(id, plugin_id, context, timestamp, question.clone());
            let description = text(market.get("description")).unwrap_or_default();
            let group_title = text(market.get("groupItemTitle")).unwrap_or_default();
            let location_text = format!("{question} {description} {group_title}");
            let locations = infer_locations(&location_text);
            if let Some(location) = locations.first() {
                entity.latitude = location.latitude;
                entity.longitude = location.longitude;
            }

            let outcomes = encoded_strings(market.get("outcomes"));
            let prices = encoded_numbers(market.get("outcomePrices"));
            let yes_position = outcomes
                .iter()
                .position(|outcome| outcome.eq_ignore_ascii_case("yes"));
            let primary_position = yes_position.unwrap_or(0);
            let probability = prices
                .get(primary_position)
                .copied()
                .or_else(|| as_f64(market.get("lastTradePrice")))
                .map(round_probability);
            let last_trade = as_f64(market.get("lastTradePrice"));
            let best_bid = as_f64(market.get("bestBid"));
            let best_ask = as_f64(market.get("bestAsk"));
            let spread = as_f64(market.get("spread")).or_else(|| {
                match (best_bid, best_ask) {
                    (Some(bid), Some(ask)) => Some(ask - bid),
                    _ => None,
                }
            });

            let mut properties = shared_correlation_properties(context);
            properties.insert("title".into(), json!(question));
            properties.insert("newsCategory".into(), json!("prediction-market"));
            properties.insert("publisher".into(), json!("Polymarket"));
            properties.insert("link".into(), text(market.get("slug")).map(|slug| json!(format!("https://polymarket.com/event/{slug}"))).unwrap_or(Value::Null));
            properties.insert("description".into(), json!(description));
            properties.insert("marketSlug".into(), text(market.get("slug")).map(Value::from).unwrap_or(Value::Null));
            properties.insert("conditionId".into(), text(market.get("conditionId")).map(Value::from).unwrap_or(Value::Null));
            properties.insert("outcomes".into(), json!(outcomes));
            properties.insert("outcomePrices".into(), json!(prices));
            properties.insert("impliedProbabilityPct".into(), probability.map(|value| json!(value * 100.0)).unwrap_or(Value::Null));
            properties.insert("lastTradePrice".into(), last_trade.map(Value::from).unwrap_or(Value::Null));
            properties.insert("bestBid".into(), best_bid.map(Value::from).unwrap_or(Value::Null));
            properties.insert("bestAsk".into(), best_ask.map(Value::from).unwrap_or(Value::Null));
            properties.insert("spread".into(), spread.map(Value::from).unwrap_or(Value::Null));
            properties.insert("liquidity".into(), as_f64(market.get("liquidity")).or_else(|| as_f64(market.get("liquidityNum"))).map(Value::from).unwrap_or(Value::Null));
            properties.insert("volume".into(), as_f64(market.get("volume")).or_else(|| as_f64(market.get("volumeNum"))).map(Value::from).unwrap_or(Value::Null));
            properties.insert("volume24hr".into(), as_f64(market.get("volume24hr")).or_else(|| as_f64(market.get("volume24hrClob"))).map(Value::from).unwrap_or(Value::Null));
            properties.insert("endDate".into(), text(market.get("endDate")).map(Value::from).unwrap_or(Value::Null));
            properties.insert("resolutionSource".into(), text(market.get("resolutionSource")).map(Value::from).unwrap_or(Value::Null));
            properties.insert("groupItemTitle".into(), json!(group_title));
            for (property, key) in [
                ("oneHourPriceChangePct", "oneHourPriceChange"),
                ("oneWeekPriceChangePct", "oneWeekPriceChange"),
                ("oneMonthPriceChangePct", "oneMonthPriceChange"),
                ("oneYearPriceChangePct", "oneYearPriceChange"),
            ] {
                if let Some(change) = as_f64(market.get(key)) {
                    properties.insert(property.into(), json!(change * 100.0));
                }
            }

            let precise_event_location = locations.first().is_some_and(|location| location.kind == "city");
            properties.insert("isEventLocation".into(), json!(precise_event_location));
            properties.insert("geographicMeaning".into(), json!(if locations.first().is_some() {
                "Coordinates are inferred from explicit places in the prediction-market question or resolution text."
            } else {
                "No explicit place was confidently detected; the market is anchored to the configured prediction-market hub."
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
                let dominant = outcomes.get(primary_position).cloned().unwrap_or_else(|| "primary outcome".into());
                properties.insert("keyLevels".into(), json!([
                    {"name": "crowd probability pivot", "price": probability, "type": "prediction-probability"},
                    {"name": "lower 20-point probability band", "price": round_probability(lower), "type": "probability-support"},
                    {"name": "upper 20-point probability band", "price": round_probability(upper), "type": "probability-resistance"},
                    {"name": "best bid", "price": best_bid, "type": "bid"},
                    {"name": "best ask", "price": best_ask, "type": "ask"}
                ]));
                properties.insert("marketStructureAnalysis".into(), json!({
                    "alias": "MSA",
                    "method": "Prediction-market crowd probability, outcome dominance, bid/ask spread, liquidity, turnover, and short-horizon probability changes.",
                    "dominantOutcome": dominant,
                    "probability": probability,
                    "probabilityPct": probability * 100.0,
                    "bidAskSpread": spread,
                    "liquidity": properties.get("liquidity").cloned().unwrap_or(Value::Null),
                    "volume24hr": properties.get("volume24hr").cloned().unwrap_or(Value::Null)
                }));
            }

            if let Some(keys) = properties.get("correlationKeys").and_then(Value::as_array).cloned() {
                let mut keys = keys;
                keys.push(json!("prediction-market"));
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
    fn parses_polymarket_probability_and_location() {
        let payload = json!([{
            "id":"1","question":"Will United States GDP growth in 2026 be less than 0.5%?","slug":"gdp-test",
            "updatedAt":"2026-11-29T13:15:21.608195Z","outcomes":"[\"Yes\", \"No\"]",
            "outcomePrices":"[\"0.002\", \"0.998\"]","lastTradePrice":0.003,"bestBid":0.001,
            "bestAsk":0.003,"liquidity":"1332.9","volume":"50000","endDate":"2027-01-29T00:00:00Z"
        }]);
        let context = SourceContext {
            latitude: 38.9,
            longitude: -77.0,
            anchor_label: "Washington DC".into(),
            theme: "prediction-markets".into(),
            asset_class: "macro-political-risk".into(),
            keywords: vec![],
            related_layers: vec![],
        };
        let entities = parse_polymarket_markets(&payload, "earth.test", &context, 10);
        assert_eq!(entities.len(), 1);
        assert_eq!(entities[0].properties["impliedProbabilityPct"], json!(0.2));
        assert_eq!(entities[0].properties["locationCountryCode"], json!("US"));
    }
}
