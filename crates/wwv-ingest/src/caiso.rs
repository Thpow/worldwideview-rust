use crate::external::extract_archive_bytes;
use crate::support::valid_coordinates;
use crate::yahoo::{entity_with_context, shared_correlation_properties, SourceContext};
use chrono::{DateTime, Utc};
use serde_json::{json, Value};
use std::collections::HashMap;
use wwv_core::GeoEntity;

fn number(value: Option<&str>) -> Option<f64> {
    value?.trim().parse().ok()
}

fn column(headers: &csv::StringRecord, names: &[&str]) -> Option<usize> {
    names.iter().find_map(|name| {
        headers
            .iter()
            .position(|header| header.eq_ignore_ascii_case(name))
    })
}

fn field<'a>(row: &'a csv::StringRecord, index: Option<usize>) -> Option<&'a str> {
    index.and_then(|index| row.get(index))
}

fn parse_time(value: Option<&str>) -> Option<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(value?)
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

fn node_profile(node: &str, context: &SourceContext) -> (String, String, f64, f64) {
    if node.contains("NP15") {
        (
            "CAISO NP15 Real-Time LMP".into(),
            "NP15 trading hub (Northern California)".into(),
            37.8,
            -122.2,
        )
    } else if node.contains("SP15") {
        (
            "CAISO SP15 Real-Time LMP".into(),
            "SP15 trading hub (Southern California)".into(),
            34.05,
            -118.24,
        )
    } else if node.contains("ZP26") {
        (
            "CAISO ZP26 Real-Time LMP".into(),
            "ZP26 trading hub (Central California)".into(),
            36.75,
            -119.75,
        )
    } else {
        (
            format!("CAISO {node} Real-Time LMP"),
            format!("{node} power pricing node"),
            context.latitude,
            context.longitude,
        )
    }
}

#[derive(Default)]
struct NodeObservation {
    operating_date: String,
    market_run_id: String,
    latest_time: Option<DateTime<Utc>>,
    latest_price: Option<f64>,
    energy: Option<(DateTime<Utc>, f64)>,
    congestion: Option<(DateTime<Utc>, f64)>,
    loss: Option<(DateTime<Utc>, f64)>,
    history: Vec<(DateTime<Utc>, f64)>,
}

pub fn parse_caiso_lmp(
    bytes: &[u8],
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
) -> Vec<GeoEntity> {
    if !valid_coordinates(context.latitude, context.longitude) {
        return vec![];
    }
    let Ok(csv_bytes) = extract_archive_bytes(bytes, &[".csv"], "CAISO") else {
        return vec![];
    };
    let mut reader = csv::ReaderBuilder::new()
        .flexible(true)
        .from_reader(csv_bytes.as_slice());
    let Ok(headers) = reader.headers() else {
        return vec![];
    };
    let headers = headers.clone();
    let end_idx = column(&headers, &["INTERVALENDTIME_GMT"]);
    let operating_date_idx = column(&headers, &["OPR_DT"]);
    let node_idx = column(&headers, &["NODE_ID", "NODE"]);
    let market_idx = column(&headers, &["MARKET_RUN_ID"]);
    let item_idx = column(&headers, &["XML_DATA_ITEM"]);
    let price_idx = column(&headers, &["MW", "PRC", "VALUE"]);
    let (Some(node_idx), Some(item_idx), Some(price_idx)) = (node_idx, item_idx, price_idx) else {
        return vec![];
    };

    let mut nodes: HashMap<String, NodeObservation> = HashMap::new();
    for row in reader.records().flatten() {
        let Some(node) = field(&row, Some(node_idx)).filter(|value| !value.is_empty()) else {
            continue;
        };
        let Some(item) = field(&row, Some(item_idx)) else {
            continue;
        };
        let Some(price) = number(field(&row, Some(price_idx))) else {
            continue;
        };
        let Some(timestamp) = parse_time(field(&row, end_idx)) else {
            continue;
        };
        let observation = nodes.entry(node.to_owned()).or_default();
        match item {
            "LMP_PRC" => {
                observation.history.push((timestamp, price));
                if observation
                    .latest_time
                    .is_none_or(|existing| timestamp >= existing)
                {
                    observation.latest_time = Some(timestamp);
                    observation.latest_price = Some(price);
                    observation.operating_date = field(&row, operating_date_idx)
                        .unwrap_or_default()
                        .to_owned();
                    observation.market_run_id =
                        field(&row, market_idx).unwrap_or_default().to_owned();
                }
            }
            "LMP_ENE_PRC" => {
                if observation
                    .energy
                    .is_none_or(|(existing, _)| timestamp >= existing)
                {
                    observation.energy = Some((timestamp, price));
                }
            }
            "LMP_CONG_PRC" => {
                if observation
                    .congestion
                    .is_none_or(|(existing, _)| timestamp >= existing)
                {
                    observation.congestion = Some((timestamp, price));
                }
            }
            "LMP_LOSS_PRC" => {
                if observation
                    .loss
                    .is_none_or(|(existing, _)| timestamp >= existing)
                {
                    observation.loss = Some((timestamp, price));
                }
            }
            _ => {}
        }
    }

    let mut node_names = nodes.keys().cloned().collect::<Vec<_>>();
    node_names.sort();
    let mut entities = Vec::new();
    for node in node_names {
        let Some(observation) = nodes.get_mut(&node) else {
            continue;
        };
        let (Some(timestamp), Some(latest_price)) =
            (observation.latest_time, observation.latest_price)
        else {
            continue;
        };
        observation.history.sort_by_key(|(time, _)| *time);
        observation.history.dedup_by_key(|(time, _)| *time);
        let prices = observation
            .history
            .iter()
            .map(|(_, price)| *price)
            .collect::<Vec<_>>();
        let Some(first_price) = prices.first().copied() else {
            continue;
        };
        let day_low = prices.iter().copied().fold(f64::INFINITY, f64::min);
        let day_high = prices.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let day_average = prices.iter().sum::<f64>() / prices.len() as f64;
        let day_midpoint = (day_low + day_high) / 2.0;
        let day_range = day_high - day_low;
        let range_position = if day_range > 0.0 {
            Some((latest_price - day_low) / day_range)
        } else {
            None
        };
        let price_change = latest_price - first_price;
        let price_change_pct = if first_price != 0.0 {
            Some(price_change / first_price)
        } else {
            None
        };
        let interval_moves = observation
            .history
            .windows(2)
            .map(|window| (window[1].1 - window[0].1).abs())
            .collect::<Vec<_>>();
        let average_five_minute_move = if interval_moves.is_empty() {
            None
        } else {
            Some(interval_moves.iter().sum::<f64>() / interval_moves.len() as f64)
        };
        let trend_state = if prices.len() < 4 {
            "insufficient-history"
        } else if range_position.is_some_and(|position| position > 0.75) && price_change > 0.0 {
            "price-strengthening"
        } else if range_position.is_some_and(|position| position < 0.25) && price_change < 0.0 {
            "price-weakening"
        } else if price_change.abs() <= day_range * 0.15 {
            "range-bound"
        } else if price_change > 0.0 {
            "price-recovering"
        } else {
            "price-fading"
        };
        let (label, location_name, latitude, longitude) = node_profile(&node, context);
        let energy_price = observation.energy.map(|(_, price)| price);
        let congestion_price = observation.congestion.map(|(_, price)| price);
        let loss_price = observation.loss.map(|(_, price)| price);
        let congestion_state = match congestion_price {
            Some(value) if value > 2.0 => "positive-congestion",
            Some(value) if value < -2.0 => "negative-congestion",
            Some(_) => "low-congestion",
            None => "unknown",
        };
        let mut entity = entity_with_context(slug(&node), plugin_id, context, timestamp, label);
        entity.latitude = latitude;
        entity.longitude = longitude;
        let mut properties = shared_correlation_properties(context);
        properties.insert("newsCategory".into(), json!("power-market-price"));
        properties.insert("market".into(), json!("CAISO real-time market"));
        properties.insert("marketRunId".into(), json!(observation.market_run_id));
        properties.insert("node".into(), json!(node));
        properties.insert("operatingDate".into(), json!(observation.operating_date));
        properties.insert("currentLmp".into(), json!(latest_price));
        properties.insert("energyPrice".into(), json!(energy_price));
        properties.insert("congestionPrice".into(), json!(congestion_price));
        properties.insert("lossPrice".into(), json!(loss_price));
        properties.insert("priceUnit".into(), json!("USD/MWh"));
        properties.insert("intervalMinutes".into(), json!(5));
        properties.insert("utcDayOpenPrice".into(), json!(first_price));
        properties.insert("utcDayLow".into(), json!(day_low));
        properties.insert("utcDayHigh".into(), json!(day_high));
        properties.insert("utcDayAverage".into(), json!(day_average));
        properties.insert("priceChange".into(), json!(price_change));
        properties.insert("priceChangePct".into(), json!(price_change_pct));
        properties.insert("utcDayRangePosition".into(), json!(range_position));
        properties.insert(
            "averageAbsoluteFiveMinuteMove".into(),
            json!(average_five_minute_move),
        );
        properties.insert("observationCount".into(), json!(prices.len()));
        properties.insert(
            "keyLevels".into(),
            json!([
                {"type":"utc-day-low","label":"UTC day low","value":day_low,"unit":"USD/MWh"},
                {"type":"utc-day-midpoint","label":"UTC day midpoint","value":day_midpoint,"unit":"USD/MWh"},
                {"type":"latest-lmp","label":"Latest real-time LMP","value":latest_price,"unit":"USD/MWh"},
                {"type":"utc-day-high","label":"UTC day high","value":day_high,"unit":"USD/MWh"}
            ]),
        );
        properties.insert(
            "marketStructureAnalysis".into(),
            json!({
                "alias":"MSA",
                "scope":"CAISO five-minute real-time locational marginal prices",
                "trendState":trend_state,
                "supportLevel":day_low,
                "resistanceLevel":day_high,
                "midpointLevel":day_midpoint,
                "rangePosition":range_position,
                "momentum":price_change,
                "congestionState":congestion_state,
                "interpretation":"CAISO real-time LMP levels, congestion components, and UTC-day ranges are power-market trading inputs; positive congestion indicates transmission scarcity raising this node's price relative to system energy."
            }),
        );
        properties.insert(
            "timestampMeaning".into(),
            json!("End time in GMT of the latest published five-minute real-time market interval."),
        );
        properties.insert("locationName".into(), json!(location_name));
        properties.insert("locationType".into(), json!("power-trading-hub"));
        properties.insert("isEventLocation".into(), json!(false));
        properties.insert(
            "geographicMeaning".into(),
            json!("Coordinates are representative points for broad CAISO trading-hub zones, not individual power plants or precise substations."),
        );
        if let Some(keys) = properties
            .get("correlationKeys")
            .and_then(Value::as_array)
            .cloned()
        {
            let mut keys = keys;
            keys.push(json!("energy:caiso-real-time-lmp"));
            keys.push(json!(format!("power-node:{}", slug(&node))));
            keys.push(json!("region:california"));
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
            latitude: 36.7783,
            longitude: -119.4179,
            anchor_label: "California".into(),
            theme: "power-markets".into(),
            asset_class: "energy".into(),
            keywords: vec![],
            related_layers: vec![],
        }
    }

    #[test]
    fn parses_real_time_lmp_components_and_levels() {
        let data = br#"INTERVALSTARTTIME_GMT,INTERVALENDTIME_GMT,OPR_DT,OPR_HR,NODE_ID_XML,NODE_ID,NODE,MARKET_RUN_ID,LMP_TYPE,XML_DATA_ITEM,PNODE_RESMRID,GRP_TYPE,POS,MW,OPR_INTERVAL,GROUP
2026-11-28T08:00:00-00:00,2026-11-28T08:05:00-00:00,2026-11-28,1,TH_NP15_GEN-APND,TH_NP15_GEN-APND,TH_NP15_GEN-APND,RTM,LMP,LMP_PRC,TH_NP15_GEN-APND,ALL_APNODES,0,50.0,1,1
2026-11-28T17:15:00-00:00,2026-11-28T17:20:00-00:00,2026-11-28,10,TH_NP15_GEN-APND,TH_NP15_GEN-APND,TH_NP15_GEN-APND,RTM,LMP,LMP_PRC,TH_NP15_GEN-APND,ALL_APNODES,0,65.0,4,24
2026-11-28T17:15:00-00:00,2026-11-28T17:20:00-00:00,2026-11-28,10,TH_NP15_GEN-APND,TH_NP15_GEN-APND,TH_NP15_GEN-APND,RTM,MCE,LMP_ENE_PRC,TH_NP15_GEN-APND,ALL_APNODES,0,62.0,4,24
2026-11-28T17:15:00-00:00,2026-11-28T17:20:00-00:00,2026-11-28,10,TH_NP15_GEN-APND,TH_NP15_GEN-APND,TH_NP15_GEN-APND,RTM,MCC,LMP_CONG_PRC,TH_NP15_GEN-APND,ALL_APNODES,0,2.0,4,24
2026-11-28T17:15:00-00:00,2026-11-28T17:20:00-00:00,2026-11-28,10,TH_NP15_GEN-APND,TH_NP15_GEN-APND,TH_NP15_GEN-APND,RTM,MCL,LMP_LOSS_PRC,TH_NP15_GEN-APND,ALL_APNODES,0,1.0,4,24
2026-11-28T08:00:00-00:00,2026-11-28T08:05:00-00:00,2026-11-28,1,TH_SP15_GEN-APND,TH_SP15_GEN-APND,TH_SP15_GEN-APND,RTM,LMP,LMP_PRC,TH_SP15_GEN-APND,ALL_APNODES,0,55.0,1,1
2026-11-28T17:15:00-00:00,2026-11-28T17:20:00-00:00,2026-11-28,10,TH_SP15_GEN-APND,TH_SP15_GEN-APND,TH_SP15_GEN-APND,RTM,LMP,LMP_PRC,TH_SP15_GEN-APND,ALL_APNODES,0,70.0,4,24
"#;
        let entities = parse_caiso_lmp(data, "test", &ctx(), 10);
        assert_eq!(entities.len(), 2);
        let np15 = entities
            .iter()
            .find(|entity| entity.properties["node"] == json!("TH_NP15_GEN-APND"))
            .unwrap();
        assert_eq!(np15.label.as_deref(), Some("CAISO NP15 Real-Time LMP"));
        assert_eq!(np15.latitude, 37.8);
        assert_eq!(np15.properties["currentLmp"], json!(65.0));
        assert_eq!(np15.properties["energyPrice"], json!(62.0));
        assert_eq!(np15.properties["congestionPrice"], json!(2.0));
        assert_eq!(np15.properties["utcDayLow"], json!(50.0));
        assert_eq!(np15.properties["utcDayHigh"], json!(65.0));
        assert_eq!(
            np15.properties["marketStructureAnalysis"]["congestionState"],
            json!("low-congestion")
        );
        assert!(np15.properties["correlationKeys"]
            .as_array()
            .unwrap()
            .contains(&json!("energy:caiso-real-time-lmp")));
    }

    #[test]
    fn operating_date_tracks_the_latest_lmp_row() {
        let data = br#"INTERVALSTARTTIME_GMT,INTERVALENDTIME_GMT,OPR_DT,OPR_HR,NODE_ID_XML,NODE_ID,NODE,MARKET_RUN_ID,LMP_TYPE,XML_DATA_ITEM,PNODE_RESMRID,GRP_TYPE,POS,MW,OPR_INTERVAL,GROUP
2026-11-27T23:55:00-00:00,2026-11-28T00:00:00-00:00,2026-11-27,16,TH_NP15_GEN-APND,TH_NP15_GEN-APND,TH_NP15_GEN-APND,RTM,LMP,LMP_PRC,TH_NP15_GEN-APND,ALL_APNODES,0,50.0,4,24
2026-11-28T00:00:00-00:00,2026-11-28T00:05:00-00:00,2026-11-28,17,TH_NP15_GEN-APND,TH_NP15_GEN-APND,TH_NP15_GEN-APND,RTM,LMP,LMP_PRC,TH_NP15_GEN-APND,ALL_APNODES,0,51.0,1,1
"#;
        let entities = parse_caiso_lmp(data, "test", &ctx(), 10);
        assert_eq!(entities.len(), 1);
        assert_eq!(entities[0].properties["currentLmp"], json!(51.0));
        assert_eq!(entities[0].properties["operatingDate"], json!("2026-11-28"));
    }
}
