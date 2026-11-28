use crate::support::valid_coordinates;
use crate::yahoo::{entity_with_context, shared_correlation_properties, SourceContext};
use chrono::{DateTime, Utc};
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::HashMap;
use wwv_core::GeoEntity;

#[derive(Deserialize)]
struct MarketIndexPayload {
    #[serde(default)]
    data: Vec<MarketIndexRow>,
}

#[derive(Deserialize)]
struct MarketIndexRow {
    #[serde(rename = "startTime")]
    start_time: String,
    #[serde(rename = "dataProvider")]
    data_provider: String,
    #[serde(rename = "settlementDate", default)]
    settlement_date: String,
    #[serde(rename = "settlementPeriod", default)]
    settlement_period: u32,
    price: f64,
    volume: f64,
}

fn parse_time(value: &str) -> Option<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(value)
        .ok()
        .map(|timestamp| timestamp.with_timezone(&Utc))
}

fn slug(value: &str) -> String {
    value
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect::<String>()
        .split('-')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("-")
        .to_ascii_lowercase()
}

fn provider_name(provider: &str) -> String {
    match provider {
        "APXMIDP" => "APX Power UK Market Index".into(),
        "N2EXMIDP" => "N2EX Power UK Market Index".into(),
        other => format!("{other} UK Market Index"),
    }
}

pub fn parse_elexon_market_index(
    bytes: &[u8],
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
) -> Vec<GeoEntity> {
    if !valid_coordinates(context.latitude, context.longitude) {
        return vec![];
    }
    let Ok(payload) = serde_json::from_slice::<MarketIndexPayload>(bytes) else {
        return vec![];
    };
    let mut providers: HashMap<String, Vec<(DateTime<Utc>, MarketIndexRow)>> = HashMap::new();
    for row in payload.data {
        let Some(timestamp) = parse_time(&row.start_time) else {
            continue;
        };
        providers
            .entry(row.data_provider.clone())
            .or_default()
            .push((timestamp, row));
    }

    let mut provider_names = providers.keys().cloned().collect::<Vec<_>>();
    provider_names.sort();
    let mut entities = Vec::new();
    for provider in provider_names {
        let Some(rows) = providers.get_mut(&provider) else {
            continue;
        };
        rows.sort_by_key(|(timestamp, _)| *timestamp);
        rows.dedup_by_key(|(timestamp, _)| *timestamp);
        let Some((latest_timestamp, latest_row)) = rows.last() else {
            continue;
        };
        let latest_price = (latest_row.volume > 0.0).then_some(latest_row.price);
        let priced_rows = rows
            .iter()
            .filter(|(_, row)| row.volume > 0.0)
            .collect::<Vec<_>>();
        let first_price = priced_rows.first().map(|(_, row)| row.price);
        let prices = priced_rows
            .iter()
            .map(|(_, row)| row.price)
            .collect::<Vec<_>>();
        let day_low = prices.iter().copied().reduce(f64::min);
        let day_high = prices.iter().copied().reduce(f64::max);
        let day_midpoint = day_low.zip(day_high).map(|(low, high)| (low + high) / 2.0);
        let day_range = day_low.zip(day_high).map(|(low, high)| high - low);
        let total_volume = rows.iter().map(|(_, row)| row.volume).sum::<f64>();
        let volume_weighted_average = if total_volume > 0.0 {
            Some(
                rows.iter()
                    .map(|(_, row)| row.price * row.volume)
                    .sum::<f64>()
                    / total_volume,
            )
        } else {
            None
        };
        let range_position = latest_price
            .zip(day_low.zip(day_range))
            .and_then(|(latest, (low, range))| (range > 0.0).then_some((latest - low) / range));
        let price_change = latest_price
            .zip(first_price)
            .map(|(latest, first)| latest - first);
        let price_change_pct = latest_price
            .zip(first_price)
            .and_then(|(latest, first)| (first != 0.0).then_some((latest - first) / first.abs()));
        let trend_state = if priced_rows.len() < 3 {
            "insufficient-history"
        } else if latest_price.is_none() {
            "no-current-volume"
        } else if range_position.is_some_and(|position| position > 0.75)
            && price_change.is_some_and(|change| change > 0.0)
        {
            "price-strengthening"
        } else if range_position.is_some_and(|position| position < 0.25)
            && price_change.is_some_and(|change| change < 0.0)
        {
            "price-weakening"
        } else if price_change
            .is_some_and(|change| day_range.is_some_and(|range| change.abs() <= range * 0.15))
        {
            "range-bound"
        } else if price_change.is_some_and(|change| change > 0.0) {
            "price-recovering"
        } else {
            "price-fading"
        };
        let display_name = provider_name(&provider);
        let mut entity = entity_with_context(
            slug(&provider),
            plugin_id,
            context,
            *latest_timestamp,
            display_name.clone(),
        );
        let mut properties = shared_correlation_properties(context);
        properties.insert("newsCategory".into(), json!("power-market-price"));
        properties.insert("market".into(), json!("GB wholesale power market"));
        properties.insert("dataProvider".into(), json!(provider));
        properties.insert("providerName".into(), json!(display_name));
        properties.insert("settlementDate".into(), json!(latest_row.settlement_date));
        properties.insert(
            "settlementPeriod".into(),
            json!(latest_row.settlement_period),
        );
        properties.insert("currentMarketIndexPrice".into(), json!(latest_price));
        properties.insert("latestVolume".into(), json!(latest_row.volume));
        properties.insert("totalTradedVolume".into(), json!(total_volume));
        properties.insert("priceUnit".into(), json!("GBP/MWh"));
        properties.insert("volumeUnit".into(), json!("MWh"));
        properties.insert("utcDayOpenPrice".into(), json!(first_price));
        properties.insert("utcDayLow".into(), json!(day_low));
        properties.insert("utcDayHigh".into(), json!(day_high));
        properties.insert(
            "utcDayVolumeWeightedAveragePrice".into(),
            json!(volume_weighted_average),
        );
        properties.insert("priceChange".into(), json!(price_change));
        properties.insert("priceChangePct".into(), json!(price_change_pct));
        properties.insert("utcDayRangePosition".into(), json!(range_position));
        properties.insert("observationCount".into(), json!(priced_rows.len()));
        properties.insert("reportedRowCount".into(), json!(rows.len()));
        properties.insert(
            "marketDataState".into(),
            json!(if latest_price.is_some() {
                "active"
            } else {
                "no-current-volume"
            }),
        );
        properties.insert(
            "keyLevels".into(),
            json!([
                {"type":"utc-day-low","label":"UTC day low","value":day_low,"unit":"GBP/MWh"},
                {"type":"utc-day-midpoint","label":"UTC day midpoint","value":day_midpoint,"unit":"GBP/MWh"},
                {"type":"volume-weighted-average","label":"UTC day volume-weighted average","value":volume_weighted_average,"unit":"GBP/MWh"},
                {"type":"latest-market-index-price","label":"Latest market index price","value":latest_price,"unit":"GBP/MWh"},
                {"type":"utc-day-high","label":"UTC day high","value":day_high,"unit":"GBP/MWh"}
            ]),
        );
        properties.insert(
            "marketStructureAnalysis".into(),
            json!({
                "alias":"MSA",
                "scope":"Elexon GB wholesale power market index prices",
                "trendState":trend_state,
                "supportLevel":day_low,
                "resistanceLevel":day_high,
                "midpointLevel":day_midpoint,
                "volumeWeightedAverage":volume_weighted_average,
                "rangePosition":range_position,
                "momentum":price_change,
                "interpretation":"Elexon market index prices measure short-term wholesale electricity trading by provider and are inputs to UK power and natural-gas correlation; they are not themselves the final System Buy Price or System Sell Price."
            }),
        );
        properties.insert(
            "timestampMeaning".into(),
            json!("Start time in UTC of the half-hour settlement period reported by Elexon; market-index rows are published after trading data is received."),
        );
        properties.insert(
            "locationName".into(),
            json!("Great Britain wholesale power market"),
        );
        properties.insert("locationType".into(), json!("power-market"));
        properties.insert("isEventLocation".into(), json!(false));
        properties.insert(
            "geographicMeaning".into(),
            json!("Coordinates anchor a national wholesale electricity market index in London; they do not represent a power plant, substation, or discrete event."),
        );
        if let Some(keys) = properties
            .get("correlationKeys")
            .and_then(Value::as_array)
            .cloned()
        {
            let mut keys = keys;
            keys.push(json!("energy:uk-power-market-index"));
            keys.push(json!(format!("power-provider:{}", slug(&provider))));
            keys.push(json!("region:great-britain"));
            properties.insert("correlationKeys".into(), json!(keys));
        }
        entity.properties = properties;
        entities.push(entity);
    }
    entities.truncate(limit);
    entities
}

#[derive(Deserialize)]
struct SystemPricePayload {
    #[serde(default)]
    data: Vec<SystemPriceRow>,
}

#[derive(Clone, Deserialize)]
struct SystemPriceRow {
    #[serde(rename = "settlementDate", default)]
    settlement_date: String,
    #[serde(rename = "settlementPeriod", default)]
    settlement_period: u32,
    #[serde(rename = "startTime")]
    start_time: String,
    #[serde(rename = "createdDateTime", default)]
    created_date_time: Option<String>,
    #[serde(rename = "systemSellPrice", default)]
    system_sell_price: Option<f64>,
    #[serde(rename = "systemBuyPrice", default)]
    system_buy_price: Option<f64>,
    #[serde(rename = "bsadDefaulted", default)]
    bsad_defaulted: Option<bool>,
    #[serde(rename = "priceDerivationCode", default)]
    price_derivation_code: Option<String>,
    #[serde(rename = "reserveScarcityPrice", default)]
    reserve_scarcity_price: Option<f64>,
    #[serde(rename = "netImbalanceVolume", default)]
    net_imbalance_volume: Option<f64>,
    #[serde(rename = "replacementPrice", default)]
    replacement_price: Option<f64>,
    #[serde(rename = "totalAcceptedOfferVolume", default)]
    total_accepted_offer_volume: Option<f64>,
    #[serde(rename = "totalAcceptedBidVolume", default)]
    total_accepted_bid_volume: Option<f64>,
}

fn system_price_side(row: &SystemPriceRow, side: &str) -> Option<f64> {
    match side {
        "sell" => row.system_sell_price,
        _ => row.system_buy_price,
    }
}

pub fn parse_elexon_system_prices(
    bytes: &[u8],
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
) -> Vec<GeoEntity> {
    if !valid_coordinates(context.latitude, context.longitude) {
        return vec![];
    }
    let Ok(payload) = serde_json::from_slice::<SystemPricePayload>(bytes) else {
        return vec![];
    };
    let mut rows = payload
        .data
        .into_iter()
        .filter_map(|row| parse_time(&row.start_time).map(|timestamp| (timestamp, row)))
        .collect::<Vec<_>>();
    rows.sort_by_key(|(timestamp, _)| *timestamp);
    rows.dedup_by_key(|(timestamp, _)| *timestamp);

    let mut entities = Vec::new();
    for side in ["sell", "buy"] {
        let observations = rows
            .iter()
            .filter_map(|(timestamp, row)| {
                system_price_side(row, side).map(|price| (*timestamp, row, price))
            })
            .collect::<Vec<_>>();
        let Some((latest_timestamp, latest_row, latest_price)) = observations.last() else {
            continue;
        };
        let first_price = observations
            .first()
            .map(|(_, _, price)| *price)
            .unwrap_or(*latest_price);
        let prices = observations
            .iter()
            .map(|(_, _, price)| *price)
            .collect::<Vec<_>>();
        let day_low = prices.iter().copied().reduce(f64::min);
        let day_high = prices.iter().copied().reduce(f64::max);
        let day_midpoint = day_low.zip(day_high).map(|(low, high)| (low + high) / 2.0);
        let day_range = day_low.zip(day_high).map(|(low, high)| high - low);
        let day_average =
            (!prices.is_empty()).then_some(prices.iter().sum::<f64>() / prices.len() as f64);
        let range_position = day_low
            .zip(day_range)
            .and_then(|(low, range)| (range > 0.0).then_some((*latest_price - low) / range));
        let price_change = *latest_price - first_price;
        let price_change_pct = (first_price != 0.0).then_some(price_change / first_price.abs());
        let trend_state = if observations.len() < 3 {
            "insufficient-history"
        } else if range_position.is_some_and(|position| position > 0.75) && price_change > 0.0 {
            "price-strengthening"
        } else if range_position.is_some_and(|position| position < 0.25) && price_change < 0.0 {
            "price-weakening"
        } else if day_range.is_some_and(|range| price_change.abs() <= range * 0.15) {
            "range-bound"
        } else if price_change > 0.0 {
            "price-recovering"
        } else {
            "price-fading"
        };
        let system_price_spread = latest_row
            .system_buy_price
            .zip(latest_row.system_sell_price)
            .map(|(buy, sell)| buy - sell);
        let balance_direction = latest_row.net_imbalance_volume.map(|volume| {
            if volume > 0.0 {
                "system-short"
            } else if volume < 0.0 {
                "system-long"
            } else {
                "system-balanced"
            }
        });
        let display_name = if side == "sell" {
            "Elexon GB System Sell Price"
        } else {
            "Elexon GB System Buy Price"
        };
        let mut entity = entity_with_context(
            format!("system-{side}-price"),
            plugin_id,
            context,
            *latest_timestamp,
            display_name.to_owned(),
        );
        let mut properties = shared_correlation_properties(context);
        properties.insert("newsCategory".into(), json!("power-system-price"));
        properties.insert("market".into(), json!("GB balancing market"));
        properties.insert("priceSide".into(), json!(side));
        properties.insert("settlementDate".into(), json!(latest_row.settlement_date));
        properties.insert(
            "settlementPeriod".into(),
            json!(latest_row.settlement_period),
        );
        properties.insert(
            "createdDateTime".into(),
            json!(latest_row.created_date_time),
        );
        properties.insert("currentSystemPrice".into(), json!(latest_price));
        properties.insert(
            "systemSellPrice".into(),
            json!(latest_row.system_sell_price),
        );
        properties.insert("systemBuyPrice".into(), json!(latest_row.system_buy_price));
        properties.insert("systemPriceSpread".into(), json!(system_price_spread));
        properties.insert("priceUnit".into(), json!("GBP/MWh"));
        properties.insert("volumeUnit".into(), json!("MWh"));
        properties.insert(
            "priceDerivationCode".into(),
            json!(latest_row.price_derivation_code),
        );
        properties.insert("bsadDefaulted".into(), json!(latest_row.bsad_defaulted));
        properties.insert(
            "reserveScarcityPrice".into(),
            json!(latest_row.reserve_scarcity_price),
        );
        properties.insert(
            "netImbalanceVolume".into(),
            json!(latest_row.net_imbalance_volume),
        );
        properties.insert("systemBalanceDirection".into(), json!(balance_direction));
        properties.insert(
            "totalAcceptedOfferVolume".into(),
            json!(latest_row.total_accepted_offer_volume),
        );
        properties.insert(
            "totalAcceptedBidVolume".into(),
            json!(latest_row.total_accepted_bid_volume),
        );
        properties.insert(
            "replacementPrice".into(),
            json!(latest_row.replacement_price),
        );
        properties.insert(
            "volumeSignConvention".into(),
            json!(
                "Elexon accepted offer volumes are positive and accepted bid volumes are negative."
            ),
        );
        properties.insert("settlementDayOpenPrice".into(), json!(first_price));
        properties.insert("settlementDayLow".into(), json!(day_low));
        properties.insert("settlementDayHigh".into(), json!(day_high));
        properties.insert("settlementDayAveragePrice".into(), json!(day_average));
        properties.insert("priceChange".into(), json!(price_change));
        properties.insert("priceChangePct".into(), json!(price_change_pct));
        properties.insert("settlementDayRangePosition".into(), json!(range_position));
        properties.insert("observationCount".into(), json!(observations.len()));
        properties.insert(
            "keyLevels".into(),
            json!([
                {"type":"settlement-day-low","label":"Settlement day low","value":day_low,"unit":"GBP/MWh"},
                {"type":"settlement-day-midpoint","label":"Settlement day midpoint","value":day_midpoint,"unit":"GBP/MWh"},
                {"type":"settlement-day-average","label":"Settlement day average","value":day_average,"unit":"GBP/MWh"},
                {"type":"latest-system-price","label":"Latest system price","value":latest_price,"unit":"GBP/MWh"},
                {"type":"settlement-day-high","label":"Settlement day high","value":day_high,"unit":"GBP/MWh"}
            ]),
        );
        properties.insert(
            "marketStructureAnalysis".into(),
            json!({
                "alias":"MSA",
                "scope":"Elexon GB balancing-system prices",
                "trendState":trend_state,
                "supportLevel":day_low,
                "resistanceLevel":day_high,
                "midpointLevel":day_midpoint,
                "averageLevel":day_average,
                "rangePosition":range_position,
                "momentum":price_change,
                "systemPriceSpread":system_price_spread,
                "systemBalanceDirection":balance_direction,
                "interpretation":"System Sell and System Buy Prices are the balancing-market cash-out prices derived from accepted actions, BSAD, reserve scarcity, and market-index inputs. Positive net imbalance volume means the system is short; negative means it is long."
            }),
        );
        properties.insert(
            "timestampMeaning".into(),
            json!("Start time in UTC of the half-hour settlement period; the requested settlementDate is the UK market settlement date, and indicative system prices are published after the period and can be refreshed on the following day."),
        );
        properties.insert(
            "locationName".into(),
            json!("Great Britain balancing market"),
        );
        properties.insert("locationType".into(), json!("balancing-market"));
        properties.insert("isEventLocation".into(), json!(false));
        properties.insert(
            "geographicMeaning".into(),
            json!("Coordinates anchor the national Great Britain balancing market in London; they do not represent a power plant, substation, or discrete event."),
        );
        if let Some(keys) = properties
            .get("correlationKeys")
            .and_then(Value::as_array)
            .cloned()
        {
            let mut keys = keys;
            keys.push(json!("energy:uk-system-prices"));
            keys.push(json!(format!("power-system-price:{side}")));
            keys.push(json!("region:great-britain"));
            properties.insert("correlationKeys".into(), json!(keys));
        }
        entity.properties = properties;
        entities.push(entity);
    }
    entities.truncate(limit);
    entities
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx() -> SourceContext {
        SourceContext {
            latitude: 51.507,
            longitude: -0.128,
            anchor_label: "London".into(),
            theme: "power-markets".into(),
            asset_class: "energy".into(),
            keywords: vec![],
            related_layers: vec![],
        }
    }

    #[test]
    fn parses_market_index_levels_and_ignores_zero_volume_rows() {
        let data = br#"{"data":[
            {"startTime":"2026-11-28T00:00:00Z","dataProvider":"APXMIDP","settlementDate":"2026-11-28","settlementPeriod":1,"price":100.0,"volume":10.0},
            {"startTime":"2026-11-28T00:30:00Z","dataProvider":"APXMIDP","settlementDate":"2026-11-28","settlementPeriod":2,"price":120.0,"volume":20.0},
            {"startTime":"2026-11-28T00:00:00Z","dataProvider":"N2EXMIDP","settlementDate":"2026-11-28","settlementPeriod":1,"price":0.0,"volume":0.0},
            {"startTime":"2026-11-28T00:30:00Z","dataProvider":"N2EXMIDP","settlementDate":"2026-11-28","settlementPeriod":2,"price":110.0,"volume":5.0}
        ]}"#;
        let entities = parse_elexon_market_index(data, "test", &ctx(), 10);
        assert_eq!(entities.len(), 2);
        let apx = entities
            .iter()
            .find(|entity| entity.properties["dataProvider"] == json!("APXMIDP"))
            .unwrap();
        assert_eq!(apx.properties["currentMarketIndexPrice"], json!(120.0));
        assert_eq!(apx.properties["utcDayLow"], json!(100.0));
        assert_eq!(apx.properties["utcDayHigh"], json!(120.0));
        assert_eq!(
            apx.properties["utcDayVolumeWeightedAveragePrice"],
            json!(3400.0 / 30.0)
        );
        let n2ex = entities
            .iter()
            .find(|entity| entity.properties["dataProvider"] == json!("N2EXMIDP"))
            .unwrap();
        assert_eq!(n2ex.properties["utcDayLow"], json!(110.0));
        assert!(n2ex.properties["correlationKeys"]
            .as_array()
            .unwrap()
            .contains(&json!("energy:uk-power-market-index")));
    }

    #[test]
    fn latest_zero_volume_does_not_report_stale_price_or_volume() {
        let data = br#"{"data":[
            {"startTime":"2026-11-28T00:00:00Z","dataProvider":"APXMIDP","settlementDate":"2026-11-28","settlementPeriod":1,"price":100.0,"volume":10.0},
            {"startTime":"2026-11-28T00:30:00Z","dataProvider":"APXMIDP","settlementDate":"2026-11-28","settlementPeriod":2,"price":0.0,"volume":0.0}
        ]}"#;
        let entities = parse_elexon_market_index(data, "test", &ctx(), 10);
        assert_eq!(entities.len(), 1);
        let entity = &entities[0];
        assert_eq!(entity.properties["currentMarketIndexPrice"], json!(null));
        assert_eq!(entity.properties["latestVolume"], json!(0.0));
        assert_eq!(entity.properties["utcDayLow"], json!(100.0));
        assert_eq!(entity.properties["observationCount"], json!(1));
        assert_eq!(entity.properties["reportedRowCount"], json!(2));
        assert_eq!(
            entity.properties["marketDataState"],
            json!("no-current-volume")
        );
    }

    #[test]
    fn zero_volume_rows_do_not_count_toward_price_history() {
        let data = br#"{"data":[
            {"startTime":"2026-11-28T00:00:00Z","dataProvider":"APXMIDP","settlementDate":"2026-11-28","settlementPeriod":1,"price":0.0,"volume":0.0},
            {"startTime":"2026-11-28T00:30:00Z","dataProvider":"APXMIDP","settlementDate":"2026-11-28","settlementPeriod":2,"price":0.0,"volume":0.0},
            {"startTime":"2026-11-28T01:00:00Z","dataProvider":"APXMIDP","settlementDate":"2026-11-28","settlementPeriod":3,"price":100.0,"volume":10.0}
        ]}"#;
        let entities = parse_elexon_market_index(data, "test", &ctx(), 10);
        assert_eq!(
            entities[0].properties["marketStructureAnalysis"]["trendState"],
            json!("insufficient-history")
        );
    }

    #[test]
    fn negative_opening_price_preserves_percent_change_direction() {
        let data = br#"{"data":[
            {"startTime":"2026-11-28T00:00:00Z","dataProvider":"APXMIDP","settlementDate":"2026-11-28","settlementPeriod":1,"price":-100.0,"volume":10.0},
            {"startTime":"2026-11-28T00:30:00Z","dataProvider":"APXMIDP","settlementDate":"2026-11-28","settlementPeriod":2,"price":-50.0,"volume":10.0}
        ]}"#;
        let entities = parse_elexon_market_index(data, "test", &ctx(), 10);
        assert_eq!(entities[0].properties["priceChangePct"], json!(0.5));
    }

    #[test]
    fn parses_system_price_key_levels_and_balance_state() {
        let data = br#"{"data":[
            {"settlementDate":"2026-11-28","settlementPeriod":1,"startTime":"2026-11-28T00:00:00Z","createdDateTime":"2026-11-28T00:48:24Z","systemSellPrice":100.0,"systemBuyPrice":110.0,"bsadDefaulted":false,"priceDerivationCode":"P","reserveScarcityPrice":0.0,"netImbalanceVolume":10.0,"totalAcceptedOfferVolume":20.0,"totalAcceptedBidVolume":-10.0},
            {"settlementDate":"2026-11-28","settlementPeriod":2,"startTime":"2026-11-28T00:30:00Z","createdDateTime":"2026-11-28T01:18:25Z","systemSellPrice":120.0,"systemBuyPrice":125.0,"bsadDefaulted":false,"priceDerivationCode":"P","reserveScarcityPrice":0.0,"netImbalanceVolume":-5.0,"totalAcceptedOfferVolume":15.0,"totalAcceptedBidVolume":-20.0}
        ]}"#;
        let entities = parse_elexon_system_prices(data, "test", &ctx(), 10);
        assert_eq!(entities.len(), 2);
        let sell = entities
            .iter()
            .find(|entity| entity.properties["priceSide"] == json!("sell"))
            .unwrap();
        assert_eq!(sell.properties["currentSystemPrice"], json!(120.0));
        assert_eq!(sell.properties["settlementDayLow"], json!(100.0));
        assert_eq!(sell.properties["settlementDayHigh"], json!(120.0));
        assert_eq!(sell.properties["systemPriceSpread"], json!(5.0));
        assert_eq!(
            sell.properties["systemBalanceDirection"],
            json!("system-long")
        );
        assert_eq!(sell.properties["priceChangePct"], json!(0.2));
        let buy = entities
            .iter()
            .find(|entity| entity.properties["priceSide"] == json!("buy"))
            .unwrap();
        assert_eq!(buy.properties["settlementDayLow"], json!(110.0));
    }
}
