use crate::external::extract_archive_bytes;
use crate::support::valid_coordinates;
use crate::yahoo::{entity_with_context, shared_correlation_properties, SourceContext};
use chrono::{DateTime, NaiveTime, TimeZone, Utc};
use chrono_tz::America::Los_Angeles;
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

fn outlook_number(row: &csv::StringRecord, index: usize) -> Option<f64> {
    row.get(index)?.trim().parse().ok()
}

fn parse_caiso_outlook_rows(bytes: &[u8]) -> Vec<(DateTime<Utc>, NaiveTime, csv::StringRecord)> {
    let mut reader = csv::ReaderBuilder::new().flexible(true).from_reader(bytes);
    let mut rows = Vec::new();
    let date = Utc::now().with_timezone(&Los_Angeles).date_naive();
    let mut previous_time = None;
    let mut day_offset = 0_i64;
    let mut occurrences: HashMap<(i64, NaiveTime), usize> = HashMap::new();
    for row in reader.records().flatten() {
        let Some(time_text) = row.get(0) else {
            continue;
        };
        let Some(time) = NaiveTime::parse_from_str(time_text.trim(), "%H:%M").ok() else {
            continue;
        };
        if previous_time.is_some_and(|previous| time < previous)
            || (time == NaiveTime::from_hms_opt(0, 0, 0).unwrap()
                && previous_time
                    .is_some_and(|previous| previous >= NaiveTime::from_hms_opt(23, 0, 0).unwrap()))
        {
            day_offset += 1;
        }
        previous_time = Some(time);
        let occurrence = occurrences.entry((day_offset, time)).or_insert(0);
        let repeated = *occurrence > 0;
        *occurrence += 1;
        let naive = (date + chrono::Duration::days(day_offset)).and_time(time);
        let timestamp = match Los_Angeles.from_local_datetime(&naive) {
            chrono::LocalResult::Single(value) => value.with_timezone(&Utc),
            chrono::LocalResult::Ambiguous(first, second) => {
                let first = first.with_timezone(&Utc);
                let second = second.with_timezone(&Utc);
                if repeated {
                    first.max(second)
                } else {
                    first.min(second)
                }
            }
            chrono::LocalResult::None => continue,
        };
        rows.push((timestamp, time, row));
    }
    rows
}

fn day_stats(values: &[f64]) -> (Option<f64>, Option<f64>, Option<f64>, Option<f64>) {
    let low = values.iter().copied().reduce(f64::min);
    let high = values.iter().copied().reduce(f64::max);
    let midpoint = low.zip(high).map(|(low, high)| (low + high) / 2.0);
    let average = (!values.is_empty()).then_some(values.iter().sum::<f64>() / values.len() as f64);
    (low, high, midpoint, average)
}

pub fn parse_caiso_net_demand(
    bytes: &[u8],
    plugin_id: &str,
    context: &SourceContext,
) -> Vec<GeoEntity> {
    if !valid_coordinates(context.latitude, context.longitude) {
        return vec![];
    }
    let rows = parse_caiso_outlook_rows(bytes);
    let actual = rows
        .iter()
        .filter_map(|(timestamp, _, row)| {
            outlook_number(row, 2)
                .zip(outlook_number(row, 3))
                .map(|(demand, net)| {
                    (
                        *timestamp,
                        demand,
                        net,
                        outlook_number(row, 1),
                        outlook_number(row, 4),
                        outlook_number(row, 5),
                    )
                })
        })
        .collect::<Vec<_>>();
    let Some((latest_time, demand, net_demand, hour_forecast, net_forecast, demand_response)) =
        actual.last().copied()
    else {
        return vec![];
    };
    let demands = actual.iter().map(|row| row.1).collect::<Vec<_>>();
    let net_demands = actual.iter().map(|row| row.2).collect::<Vec<_>>();
    let (low, high, midpoint, average) = day_stats(&demands);
    let (net_low, net_high, net_midpoint, net_average) = day_stats(&net_demands);
    let range_position = low.zip(high).and_then(|(low, high)| {
        let range = high - low;
        (range > 0.0).then_some((demand - low) / range)
    });
    let net_range_position = net_low.zip(net_high).and_then(|(low, high)| {
        let range = high - low;
        (range > 0.0).then_some((net_demand - low) / range)
    });
    let renewable_demand_reduction = demand - net_demand;
    let forecast_error = hour_forecast.map(|forecast| demand - forecast);
    let net_forecast_error = net_forecast.map(|forecast| net_demand - forecast);
    let ramps = actual
        .windows(2)
        .filter(|pair| pair[1].0 - pair[0].0 == chrono::Duration::minutes(5))
        .map(|pair| pair[1].1 - pair[0].1)
        .collect::<Vec<_>>();
    let max_ramp = ramps.iter().copied().filter(|v| *v > 0.0).reduce(f64::max);
    let max_drop = ramps.iter().copied().filter(|v| *v < 0.0).reduce(f64::min);
    let net_ramps = actual
        .windows(2)
        .filter(|pair| pair[1].0 - pair[0].0 == chrono::Duration::minutes(5))
        .map(|pair| pair[1].2 - pair[0].2)
        .collect::<Vec<_>>();
    let max_net_ramp = net_ramps
        .iter()
        .copied()
        .filter(|v| *v > 0.0)
        .reduce(f64::max);
    let stress_state = if max_net_ramp.is_some_and(|v| v >= 500.0) {
        "steep-net-demand-ramp"
    } else if range_position.is_some_and(|v| v >= 0.8) {
        "near-demand-high"
    } else if range_position.is_some_and(|v| v <= 0.2) {
        "near-demand-low"
    } else {
        "normal-demand-shape"
    };
    let mut entity = entity_with_context(
        "caiso-net-demand".into(),
        plugin_id,
        context,
        latest_time,
        "CAISO Demand and Net Demand".into(),
    );
    let mut properties = shared_correlation_properties(context);
    properties.insert("newsCategory".into(), json!("power-demand"));
    properties.insert("market".into(), json!("CAISO real-time demand"));
    properties.insert("currentDemandMw".into(), json!(demand));
    properties.insert("netDemandMw".into(), json!(net_demand));
    properties.insert(
        "renewableDemandReductionMw".into(),
        json!(renewable_demand_reduction),
    );
    properties.insert("hourAheadForecastMw".into(), json!(hour_forecast));
    properties.insert("netDemandForecastMw".into(), json!(net_forecast));
    properties.insert("demandForecastErrorMw".into(), json!(forecast_error));
    properties.insert("netDemandForecastErrorMw".into(), json!(net_forecast_error));
    properties.insert("demandResponseMw".into(), json!(demand_response));
    properties.insert("operatingDayLowMw".into(), json!(low));
    properties.insert("operatingDayHighMw".into(), json!(high));
    properties.insert("operatingDayMidpointMw".into(), json!(midpoint));
    properties.insert("operatingDayAverageMw".into(), json!(average));
    properties.insert("operatingDayRangePosition".into(), json!(range_position));
    properties.insert("netDemandLowMw".into(), json!(net_low));
    properties.insert("netDemandHighMw".into(), json!(net_high));
    properties.insert("netDemandMidpointMw".into(), json!(net_midpoint));
    properties.insert("netDemandAverageMw".into(), json!(net_average));
    properties.insert("netDemandRangePosition".into(), json!(net_range_position));
    properties.insert("maxFiveMinuteRampMw".into(), json!(max_ramp));
    properties.insert("maxFiveMinuteDropMw".into(), json!(max_drop.map(f64::abs)));
    properties.insert("maxFiveMinuteNetRampMw".into(), json!(max_net_ramp));
    properties.insert("stressState".into(), json!(stress_state));
    properties.insert("keyLevels".into(), json!([
        {"type":"demand-low","label":"Operating-day demand low","value":low,"unit":"MW"},
        {"type":"demand-midpoint","label":"Operating-day demand midpoint","value":midpoint,"unit":"MW"},
        {"type":"demand-high","label":"Operating-day demand high","value":high,"unit":"MW"},
        {"type":"net-demand-low","label":"Operating-day net-demand low","value":net_low,"unit":"MW"},
        {"type":"net-demand-high","label":"Operating-day net-demand high","value":net_high,"unit":"MW"}
    ]));
    properties.insert("marketStructureAnalysis".into(), json!({
        "alias":"MSA","scope":"CAISO five-minute demand and net-demand outlook","trendState":stress_state,
        "supportLevel":low,"resistanceLevel":high,"midpointLevel":midpoint,"rangePosition":range_position,
        "netSupportLevel":net_low,"netResistanceLevel":net_high,"netRangePosition":net_range_position,
        "forecastErrorMw":forecast_error,"netForecastErrorMw":net_forecast_error,
        "interpretation":"Current demand, net demand, ramp rate, and forecast error frame California power-price volatility, natural-gas burn, renewable duck-curve stress, and ancillary-service risk. Net demand is demand minus wind and solar."
    }));
    properties.insert("timestampMeaning".into(), json!("CAISO outlook chart times are America/Los_Angeles local five-minute timestamps converted to UTC; blank future actual values are ignored."));
    properties.insert("dataCaveat".into(), json!("CAISO states that outlook demand trend data excludes dispatchable pump load and charging battery storage and is informational rather than settlement data."));
    properties.insert("locationName".into(), json!(context.anchor_label));
    properties.insert("locationType".into(), json!("power-demand"));
    properties.insert("isEventLocation".into(), json!(false));
    if let Some(keys) = properties
        .get("correlationKeys")
        .and_then(Value::as_array)
        .cloned()
    {
        let mut keys = keys;
        keys.push(json!("energy:caiso-power"));
        keys.push(json!("market:us-energy"));
        keys.push(json!("commodity:natural-gas"));
        keys.push(json!("theme:renewable-duck-curve"));
        properties.insert("correlationKeys".into(), json!(keys));
    }
    entity.properties = properties;
    vec![entity]
}

pub fn parse_caiso_fuel_mix(
    bytes: &[u8],
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
) -> Vec<GeoEntity> {
    if !valid_coordinates(context.latitude, context.longitude) || limit == 0 {
        return vec![];
    }
    let mut reader = csv::ReaderBuilder::new().flexible(true).from_reader(bytes);
    let Ok(headers) = reader.headers().cloned() else {
        return vec![];
    };
    let mut rows = Vec::new();
    let date = Utc::now().with_timezone(&Los_Angeles).date_naive();
    for row in reader.records().flatten() {
        let Some(time) = row
            .get(0)
            .and_then(|value| NaiveTime::parse_from_str(value.trim(), "%H:%M").ok())
        else {
            continue;
        };
        let naive = date.and_time(time);
        let timestamp = match Los_Angeles.from_local_datetime(&naive) {
            chrono::LocalResult::Single(value) => value.with_timezone(&Utc),
            chrono::LocalResult::Ambiguous(first, _) => first.with_timezone(&Utc),
            chrono::LocalResult::None => continue,
        };
        rows.push((timestamp, row));
    }
    let Some((latest_time, latest_row)) = rows.last().cloned() else {
        return vec![];
    };
    let fuels = headers
        .iter()
        .enumerate()
        .skip(1)
        .map(|(i, name)| (i, name.to_owned()))
        .collect::<Vec<_>>();
    let fuel_type_count = fuels.len();
    let reported_fuel_count = fuels
        .iter()
        .filter(|(index, _)| outlook_number(&latest_row, *index).is_some())
        .count();
    let positive_total = fuels
        .iter()
        .filter_map(|(index, _)| outlook_number(&latest_row, *index))
        .filter(|v| *v > 0.0)
        .sum::<f64>();
    let latest_mix_coverage = if fuel_type_count > 0 {
        Some(reported_fuel_count as f64 / fuel_type_count as f64)
    } else {
        None
    };
    let mut entities = Vec::new();
    for (index, fuel) in fuels.into_iter().take(limit) {
        let Some(latest) = outlook_number(&latest_row, index) else {
            continue;
        };
        let values = rows
            .iter()
            .filter_map(|(_, row)| outlook_number(row, index))
            .collect::<Vec<_>>();
        let (low, high, midpoint, average) = day_stats(&values);
        let share = if latest > 0.0 && positive_total > 0.0 {
            Some(latest / positive_total)
        } else {
            None
        };
        let range_position = low.zip(high).and_then(|(low, high)| {
            let range = high - low;
            (range > 0.0).then_some((latest - low) / range)
        });
        let first = values.first().copied();
        let day_change = first.map(|first| latest - first);
        let trend = if latest < 0.0 {
            "net-charging-or-negative-output"
        } else if range_position.is_some_and(|v| v >= 0.8) {
            "near-operating-day-high"
        } else if range_position.is_some_and(|v| v <= 0.2) {
            "near-operating-day-low"
        } else {
            "mid-range-output"
        };
        let mut entity = entity_with_context(
            format!("caiso-fuel-{}", slug(&fuel)),
            plugin_id,
            context,
            latest_time,
            format!("CAISO {fuel} Output"),
        );
        let mut properties = shared_correlation_properties(context);
        properties.insert("newsCategory".into(), json!("power-generation"));
        properties.insert("market".into(), json!("CAISO generation fuel mix"));
        properties.insert("fuelType".into(), json!(fuel));
        properties.insert("latestOutputMw".into(), json!(latest));
        properties.insert("positiveOutputShare".into(), json!(share));
        properties.insert("latestMixCoverage".into(), json!(latest_mix_coverage));
        properties.insert(
            "missingLatestFuelCount".into(),
            json!(fuel_type_count - reported_fuel_count),
        );
        properties.insert("operatingDayLowMw".into(), json!(low));
        properties.insert("operatingDayHighMw".into(), json!(high));
        properties.insert("operatingDayMidpointMw".into(), json!(midpoint));
        properties.insert("operatingDayAverageMw".into(), json!(average));
        properties.insert("operatingDayRangePosition".into(), json!(range_position));
        properties.insert("operatingDayChangeMw".into(), json!(day_change));
        properties.insert("trendState".into(), json!(trend));
        properties.insert("keyLevels".into(), json!([
            {"type":"operating-day-low","label":"Operating-day output low","value":low,"unit":"MW"},
            {"type":"operating-day-midpoint","label":"Operating-day output midpoint","value":midpoint,"unit":"MW"},
            {"type":"latest-output","label":"Latest output","value":latest,"unit":"MW"},
            {"type":"operating-day-high","label":"Operating-day output high","value":high,"unit":"MW"}
        ]));
        properties.insert("marketStructureAnalysis".into(), json!({
            "alias":"MSA","scope":"CAISO five-minute generation output by fuel type","trendState":trend,
            "supportLevel":low,"resistanceLevel":high,"midpointLevel":midpoint,"rangePosition":range_position,
            "positiveOutputShare":share,"operatingDayChangeMw":day_change,
            "interpretation":"Fuel-level output and operating-day positioning frame California power-price formation, renewable curtailment risk, battery charging/discharging, imports, and natural-gas demand. Negative values indicate net charging or net reverse flow rather than generation. When latestMixCoverage is below 1.0, shares cover only the fuels present in the latest interval."
        }));
        properties.insert("timestampMeaning".into(), json!("CAISO outlook chart times are America/Los_Angeles local five-minute timestamps converted to UTC."));
        properties.insert("locationName".into(), json!(context.anchor_label));
        properties.insert("locationType".into(), json!("power-generation-fuel-mix"));
        properties.insert("isEventLocation".into(), json!(false));
        if let Some(keys) = properties
            .get("correlationKeys")
            .and_then(Value::as_array)
            .cloned()
        {
            let mut keys = keys;
            keys.push(json!("energy:caiso-power"));
            keys.push(json!("market:us-energy"));
            keys.push(json!(format!("fuel:{}", slug(&fuel))));
            if fuel == "Natural Gas" {
                keys.push(json!("commodity:natural-gas"));
            }
            if matches!(
                fuel.as_str(),
                "Solar" | "Wind" | "Geothermal" | "Biomass" | "Biogas" | "Small hydro"
            ) {
                keys.push(json!("theme:renewable-generation"));
            }
            properties.insert("correlationKeys".into(), json!(keys));
        }
        entity.properties = properties;
        entities.push(entity);
    }
    entities
}

fn parse_caiso_dated_time(value: &str) -> Option<DateTime<Utc>> {
    let naive = chrono::NaiveDateTime::parse_from_str(value.trim(), "%m/%d/%Y %H:%M").ok()?;
    match Los_Angeles.from_local_datetime(&naive) {
        chrono::LocalResult::Single(value) => Some(value.with_timezone(&Utc)),
        chrono::LocalResult::Ambiguous(first, _) => Some(first.with_timezone(&Utc)),
        chrono::LocalResult::None => None,
    }
}

pub fn parse_caiso_ra_capacity(
    bytes: &[u8],
    plugin_id: &str,
    context: &SourceContext,
) -> Vec<GeoEntity> {
    if !valid_coordinates(context.latitude, context.longitude) {
        return vec![];
    }
    let mut reader = csv::ReaderBuilder::new().flexible(true).from_reader(bytes);
    let mut rows = Vec::new();
    for row in reader.records().flatten() {
        let Some(timestamp) = row.get(0).and_then(parse_caiso_dated_time) else {
            continue;
        };
        let demand = outlook_number(&row, 3);
        let capacity = outlook_number(&row, 5);
        let reserve = outlook_number(&row, 8).or_else(|| outlook_number(&row, 7));
        let net_demand = outlook_number(&row, 4);
        let net_capacity = outlook_number(&row, 6);
        if let (Some(demand), Some(capacity)) = (demand, capacity) {
            rows.push((
                timestamp,
                demand,
                capacity,
                reserve,
                net_demand,
                net_capacity,
            ));
        }
    }
    if rows.is_empty() {
        return vec![];
    }
    let now = Utc::now();
    let forward = rows
        .iter()
        .filter(|row| row.0 >= now)
        .copied()
        .collect::<Vec<_>>();
    let analysis_rows = if forward.is_empty() {
        rows.clone()
    } else {
        forward
    };
    let tightest = analysis_rows
        .iter()
        .min_by(|a, b| {
            let ac = a.2 - a.1 - a.3.unwrap_or(0.0);
            let bc = b.2 - b.1 - b.3.unwrap_or(0.0);
            ac.total_cmp(&bc)
        })
        .copied();
    let Some((tightest_time, tightest_demand, tightest_capacity, tightest_reserve, _, _)) =
        tightest
    else {
        return vec![];
    };
    let tightest_cushion = tightest_capacity - tightest_demand;
    let reserve_adjusted = tightest_reserve.map(|r| tightest_cushion - r);
    let peak_demand = analysis_rows.iter().map(|r| r.1).reduce(f64::max);
    let min_capacity = analysis_rows.iter().map(|r| r.2).reduce(f64::min);
    let max_cushion = analysis_rows.iter().map(|r| r.2 - r.1).reduce(f64::max);
    let cushions = analysis_rows.iter().map(|r| r.2 - r.1).collect::<Vec<_>>();
    let (low, high, midpoint, average) = day_stats(&cushions);
    let scarcity = if reserve_adjusted.is_some_and(|v| v < 1000.0) {
        "critical-forward-reserve-cushion"
    } else if reserve_adjusted.is_some_and(|v| v < 3000.0) {
        "tight-forward-reserve-cushion"
    } else {
        "adequate-forward-capacity"
    };
    let mut entity = entity_with_context(
        "caiso-resource-adequacy".into(),
        plugin_id,
        context,
        tightest_time,
        "CAISO Resource Adequacy Outlook".into(),
    );
    let mut properties = shared_correlation_properties(context);
    properties.insert("newsCategory".into(), json!("power-capacity"));
    properties.insert("market".into(), json!("CAISO resource adequacy outlook"));
    properties.insert(
        "tightestForwardInterval".into(),
        json!(tightest_time.to_rfc3339()),
    );
    properties.insert("tightestDemandForecastMw".into(), json!(tightest_demand));
    properties.insert(
        "tightestCapacityForecastMw".into(),
        json!(tightest_capacity),
    );
    properties.insert(
        "tightestReserveRequirementMw".into(),
        json!(tightest_reserve),
    );
    properties.insert("tightestCapacityCushionMw".into(), json!(tightest_cushion));
    properties.insert("reserveAdjustedCushionMw".into(), json!(reserve_adjusted));
    properties.insert("peakForwardDemandMw".into(), json!(peak_demand));
    properties.insert("minimumForwardCapacityMw".into(), json!(min_capacity));
    properties.insert("maximumCapacityCushionMw".into(), json!(max_cushion));
    properties.insert("capacityCushionLowMw".into(), json!(low));
    properties.insert("capacityCushionHighMw".into(), json!(high));
    properties.insert("capacityCushionMidpointMw".into(), json!(midpoint));
    properties.insert("capacityCushionAverageMw".into(), json!(average));
    properties.insert(
        "forwardHoursAnalyzed".into(),
        json!(analysis_rows.len() as f64 / 12.0),
    );
    properties.insert(
        "forwardIntervalsAnalyzed".into(),
        json!(analysis_rows.len()),
    );
    properties.insert("scarcityState".into(), json!(scarcity));
    properties.insert("keyLevels".into(),json!([
      {"type":"cushion-low","label":"Minimum capacity cushion","value":low,"unit":"MW"},
      {"type":"cushion-midpoint","label":"Capacity-cushion midpoint","value":midpoint,"unit":"MW"},
      {"type":"reserve-adjusted-low","label":"Reserve-adjusted cushion floor","value":reserve_adjusted,"unit":"MW"},
      {"type":"forward-demand-peak","label":"Peak forward demand","value":peak_demand,"unit":"MW"}
    ]));
    properties.insert("marketStructureAnalysis".into(),json!({"alias":"MSA","scope":"CAISO seven-day resource adequacy capacity outlook","trendState":scarcity,"supportLevel":low,"resistanceLevel":high,"midpointLevel":midpoint,"reserveAdjustedFloorMw":reserve_adjusted,"peakForwardDemandMw":peak_demand,"interpretation":"Resource-adequacy capacity relative to demand and reserve requirements is a forward scarcity input for California power prices, natural-gas burn, and ancillary-service risk."}));
    properties.insert("timestampMeaning".into(),json!("Entity timestamp is the tightest forward hourly interval in America/Los_Angeles converted to UTC; forward metrics use the official seven-day outlook table."));
    properties.insert("dataCaveat".into(),json!("CAISO outlook data is informational and not settlement-grade operational planning data."));
    properties.insert("locationName".into(), json!(context.anchor_label));
    properties.insert("locationType".into(), json!("power-capacity-outlook"));
    properties.insert("isEventLocation".into(), json!(false));
    if let Some(keys) = properties
        .get("correlationKeys")
        .and_then(Value::as_array)
        .cloned()
    {
        let mut keys = keys;
        keys.push(json!("energy:caiso-power"));
        keys.push(json!("market:us-energy"));
        keys.push(json!("commodity:natural-gas"));
        keys.push(json!("theme:power-scarcity"));
        properties.insert("correlationKeys".into(), json!(keys));
    }
    entity.properties = properties;
    vec![entity]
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
    fn parses_net_demand_and_forecast_error() {
        let data = br#"Time,Hour ahead forecast,Current demand,Net demand,Net demand forecast,Demand response
00:00,21000,20500,16000,15800,
00:05,21000,20800,16200,15850,25
"#;
        let entities = parse_caiso_net_demand(data, "test", &ctx());
        assert_eq!(entities.len(), 1);
        let entity = &entities[0];
        assert_eq!(entity.properties["currentDemandMw"], json!(20800.0));
        assert_eq!(entity.properties["netDemandMw"], json!(16200.0));
        assert_eq!(entity.properties["demandForecastErrorMw"], json!(-200.0));
        assert_eq!(entity.properties["netDemandForecastErrorMw"], json!(350.0));
        assert_eq!(
            entity.properties["renewableDemandReductionMw"],
            json!(4600.0)
        );
        assert_eq!(entity.properties["operatingDayLowMw"], json!(20500.0));
        assert_eq!(entity.properties["operatingDayHighMw"], json!(20800.0));
        assert!(entity.properties["correlationKeys"]
            .as_array()
            .unwrap()
            .contains(&json!("theme:renewable-duck-curve")));
    }

    #[test]
    fn parses_fuel_mix_output_shares_and_negative_storage() {
        let data = br#"Time,Solar,Wind,Batteries
00:00,100,50,-10
00:05,120,60,-20
"#;
        let entities = parse_caiso_fuel_mix(data, "test", &ctx(), 10);
        assert_eq!(entities.len(), 3);
        let solar = entities
            .iter()
            .find(|entity| entity.properties["fuelType"] == json!("Solar"))
            .unwrap();
        assert_eq!(solar.properties["latestOutputMw"], json!(120.0));
        assert_eq!(solar.properties["operatingDayHighMw"], json!(120.0));
        assert_eq!(
            solar.properties["positiveOutputShare"],
            json!(120.0 / 180.0)
        );
        let batteries = entities
            .iter()
            .find(|entity| entity.properties["fuelType"] == json!("Batteries"))
            .unwrap();
        assert_eq!(batteries.properties["latestOutputMw"], json!(-20.0));
        assert_eq!(
            batteries.properties["trendState"],
            json!("net-charging-or-negative-output")
        );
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
