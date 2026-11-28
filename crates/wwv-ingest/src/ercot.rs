use crate::support::valid_coordinates;
use crate::yahoo::{entity_with_context, shared_correlation_properties, SourceContext};
use chrono::{DateTime, NaiveDate, Utc};
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::HashMap;
use wwv_core::GeoEntity;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ErcotPayload {
    last_updated: String,
    rt_spp_data: Vec<ErcotPriceRow>,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ErcotPriceRow {
    interval_ending: String,
    dst_flag: String,
    timestamp: String,
    hb_bus_avg: Option<f64>,
    hb_hub_avg: Option<f64>,
    hb_houston: Option<f64>,
    hb_north: Option<f64>,
    hb_pan: Option<f64>,
    hb_south: Option<f64>,
    hb_west: Option<f64>,
}

impl ErcotPriceRow {
    fn price(&self, key: &str) -> Option<f64> {
        match key {
            "hbBusAvg" => self.hb_bus_avg,
            "hbHubAvg" => self.hb_hub_avg,
            "hbHouston" => self.hb_houston,
            "hbNorth" => self.hb_north,
            "hbPan" => self.hb_pan,
            "hbSouth" => self.hb_south,
            "hbWest" => self.hb_west,
            _ => None,
        }
    }
}

struct HubProfile {
    key: &'static str,
    slug: &'static str,
    label: &'static str,
    latitude: f64,
    longitude: f64,
    aggregate: bool,
}

const HUBS: &[HubProfile] = &[
    HubProfile {
        key: "hbHubAvg",
        slug: "hub-average",
        label: "Hub Average",
        latitude: 30.267,
        longitude: -97.743,
        aggregate: true,
    },
    HubProfile {
        key: "hbHouston",
        slug: "houston-hub",
        label: "Houston Hub",
        latitude: 29.760,
        longitude: -95.363,
        aggregate: false,
    },
    HubProfile {
        key: "hbNorth",
        slug: "north-hub",
        label: "North Hub",
        latitude: 32.777,
        longitude: -96.797,
        aggregate: false,
    },
    HubProfile {
        key: "hbPan",
        slug: "panhandle-hub",
        label: "Panhandle Hub",
        latitude: 35.222,
        longitude: -101.831,
        aggregate: false,
    },
    HubProfile {
        key: "hbSouth",
        slug: "south-hub",
        label: "South Hub",
        latitude: 29.424,
        longitude: -98.494,
        aggregate: false,
    },
    HubProfile {
        key: "hbWest",
        slug: "west-hub",
        label: "West Hub",
        latitude: 31.997,
        longitude: -102.078,
        aggregate: false,
    },
];

fn slug(value: &str) -> String {
    value
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() {
                character.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect::<String>()
        .split('-')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

fn parse_ercot_timestamp(value: &str) -> Option<(DateTime<Utc>, NaiveDate)> {
    for format in ["%Y-%m-%d %H:%M:%S%z", "%Y-%m-%d %H:%M:%S%:z"] {
        if let Ok(timestamp) = DateTime::parse_from_str(value, format) {
            return Some((timestamp.with_timezone(&Utc), timestamp.date_naive()));
        }
    }
    None
}

pub fn parse_ercot_realtime_prices(
    bytes: &[u8],
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
) -> Vec<GeoEntity> {
    if !valid_coordinates(context.latitude, context.longitude) {
        return vec![];
    }
    let Ok(payload) = serde_json::from_slice::<ErcotPayload>(bytes) else {
        return vec![];
    };
    let mut rows = payload
        .rt_spp_data
        .iter()
        .filter_map(|row| {
            parse_ercot_timestamp(&row.timestamp)
                .map(|(timestamp, operating_date)| (timestamp, operating_date, row))
        })
        .collect::<Vec<_>>();
    rows.sort_by_key(|(timestamp, _, _)| *timestamp);
    rows.dedup_by_key(|(timestamp, _, _)| *timestamp);
    if let Some(latest_operating_date) = rows.last().map(|(_, operating_date, _)| *operating_date) {
        rows.retain(|(_, operating_date, _)| *operating_date == latest_operating_date);
    }
    let Some((latest_timestamp, operating_date, latest_row)) = rows.last().copied() else {
        return vec![];
    };

    let hub_average = latest_row.price("hbHubAvg");
    let latest_hub_prices = HUBS
        .iter()
        .filter(|hub| !hub.aggregate)
        .filter_map(|hub| latest_row.price(hub.key).map(|price| (hub.label, price)))
        .collect::<Vec<_>>();
    let highest_hub = latest_hub_prices
        .iter()
        .max_by(|(_, left), (_, right)| left.total_cmp(right));
    let lowest_hub = latest_hub_prices
        .iter()
        .min_by(|(_, left), (_, right)| left.total_cmp(right));
    let cross_hub_spread = highest_hub
        .zip(lowest_hub)
        .map(|((_, high), (_, low))| high - low);

    let mut entities = Vec::new();
    for hub in HUBS {
        let observations = rows
            .iter()
            .filter_map(|(timestamp, _, row)| row.price(hub.key).map(|price| (*timestamp, price)))
            .collect::<Vec<_>>();
        let Some((latest_observation_timestamp, latest_price)) = observations.last().copied()
        else {
            continue;
        };
        if latest_observation_timestamp != latest_timestamp {
            continue;
        }
        let first_price = observations
            .first()
            .map(|(_, price)| *price)
            .unwrap_or(latest_price);
        let prices = observations
            .iter()
            .map(|(_, price)| *price)
            .collect::<Vec<_>>();
        let day_low = prices.iter().copied().reduce(f64::min);
        let day_high = prices.iter().copied().reduce(f64::max);
        let day_midpoint = day_low.zip(day_high).map(|(low, high)| (low + high) / 2.0);
        let day_range = day_low.zip(day_high).map(|(low, high)| high - low);
        let day_average =
            (!prices.is_empty()).then_some(prices.iter().sum::<f64>() / prices.len() as f64);
        let range_position = day_low
            .zip(day_range)
            .and_then(|(low, range)| (range > 0.0).then_some((latest_price - low) / range));
        let price_change = latest_price - first_price;
        let price_change_pct = (first_price != 0.0).then_some(price_change / first_price.abs());
        let negative_interval_count = prices.iter().filter(|price| **price < 0.0).count();
        let negative_interval_share_pct = (!prices.is_empty())
            .then_some(negative_interval_count as f64 / prices.len() as f64 * 100.0);
        let variance = day_average.map(|average| {
            prices
                .iter()
                .map(|price| (price - average).powi(2))
                .sum::<f64>()
                / prices.len() as f64
        });
        let price_std_dev = variance.map(f64::sqrt);
        let price_state = if latest_price < 0.0 {
            "negative-price-renewable-congestion"
        } else if latest_price == 0.0 {
            "zero-price"
        } else {
            "positive-price"
        };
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
        let premium_to_hub_average = hub_average.map(|average| latest_price - average);
        let mut hub_context = context.clone();
        hub_context.latitude = hub.latitude;
        hub_context.longitude = hub.longitude;
        hub_context.anchor_label = format!("ERCOT {} Texas", hub.label);
        let display_name = format!("ERCOT {} Real-Time Power Price", hub.label);
        let mut entity = entity_with_context(
            hub.slug.to_owned(),
            plugin_id,
            &hub_context,
            latest_timestamp,
            display_name.clone(),
        );
        let mut properties = shared_correlation_properties(&hub_context);
        properties.insert("newsCategory".into(), json!("power-market-price"));
        properties.insert("market".into(), json!("ERCOT Texas electricity market"));
        properties.insert("hubKey".into(), json!(hub.key));
        properties.insert("hubName".into(), json!(hub.label));
        properties.insert(
            "hubType".into(),
            json!(if hub.aggregate {
                "system-hub-average"
            } else {
                "trading-hub"
            }),
        );
        properties.insert("currentRealTimePrice".into(), json!(latest_price));
        properties.insert("priceUnit".into(), json!("USD/MWh"));
        properties.insert("settlementPointType".into(), json!("hub"));
        properties.insert("ercotLastUpdated".into(), json!(payload.last_updated));
        properties.insert("operatingDate".into(), json!(operating_date.to_string()));
        properties.insert("intervalEnding".into(), json!(latest_row.interval_ending));
        properties.insert("dstFlag".into(), json!(latest_row.dst_flag));
        properties.insert("ercotHubAveragePrice".into(), json!(hub_average));
        properties.insert(
            "premiumToErcotHubAverage".into(),
            json!(premium_to_hub_average),
        );
        properties.insert(
            "highestPricedHub".into(),
            json!(highest_hub.map(|(hub, _)| hub)),
        );
        properties.insert(
            "lowestPricedHub".into(),
            json!(lowest_hub.map(|(hub, _)| hub)),
        );
        properties.insert("crossHubPriceSpread".into(), json!(cross_hub_spread));
        properties.insert("operatingDayOpenPrice".into(), json!(first_price));
        properties.insert("operatingDayLow".into(), json!(day_low));
        properties.insert("operatingDayHigh".into(), json!(day_high));
        properties.insert("operatingDayAveragePrice".into(), json!(day_average));
        properties.insert("operatingDayPriceStdDev".into(), json!(price_std_dev));
        properties.insert("priceChange".into(), json!(price_change));
        properties.insert("priceChangePct".into(), json!(price_change_pct));
        properties.insert("operatingDayRangePosition".into(), json!(range_position));
        properties.insert(
            "negativeIntervalCount".into(),
            json!(negative_interval_count),
        );
        properties.insert(
            "negativeIntervalSharePct".into(),
            json!(negative_interval_share_pct),
        );
        properties.insert("priceState".into(), json!(price_state));
        properties.insert("observationCount".into(), json!(observations.len()));
        properties.insert(
            "keyLevels".into(),
            json!([
                {"type":"operating-day-low","label":"ERCOT operating-day low","value":day_low,"unit":"USD/MWh"},
                {"type":"operating-day-midpoint","label":"ERCOT operating-day midpoint","value":day_midpoint,"unit":"USD/MWh"},
                {"type":"operating-day-average","label":"ERCOT operating-day average","value":day_average,"unit":"USD/MWh"},
                {"type":"latest-real-time-price","label":"Latest real-time price","value":latest_price,"unit":"USD/MWh"},
                {"type":"operating-day-high","label":"ERCOT operating-day high","value":day_high,"unit":"USD/MWh"}
            ]),
        );
        properties.insert(
            "marketStructureAnalysis".into(),
            json!({
                "alias":"MSA",
                "scope":"ERCOT fifteen-minute real-time hub settlement prices",
                "trendState":trend_state,
                "supportLevel":day_low,
                "resistanceLevel":day_high,
                "midpointLevel":day_midpoint,
                "rangePosition":range_position,
                "priceChange":price_change,
                "priceChangePct":price_change_pct,
                "negativePriceState":price_state,
                "interpretation":"ERCOT real-time hub prices expose Texas power scarcity, renewable congestion, natural-gas generation demand, and negative-price stress; cross-hub spreads are transmission congestion and regional energy-flow signals."
            }),
        );
        properties.insert(
            "timestampMeaning".into(),
            json!("End time of the ERCOT fifteen-minute real-time settlement interval in Central market time, converted to UTC."),
        );
        properties.insert("locationName".into(), json!(hub.label));
        properties.insert("locationType".into(), json!("power-trading-hub"));
        properties.insert("isEventLocation".into(), json!(false));
        properties.insert(
            "geographicMeaning".into(),
            json!(if hub.aggregate {
                "Coordinates anchor the calculated ERCOT hub-average benchmark near the Texas power-market control center; it is not a physical trading point."
            } else {
                "Coordinates are an approximate representative centroid of the named ERCOT trading hub, not a physical power plant or substation."
            }),
        );
        if let Some(keys) = properties
            .get("correlationKeys")
            .and_then(Value::as_array)
            .cloned()
        {
            let mut keys = keys;
            keys.push(json!("energy:ercot-power"));
            keys.push(json!(format!("power-hub:{}", hub.slug)));
            keys.push(json!("region:texas"));
            keys.push(json!("market:us-energy"));
            keys.push(json!("commodity:natural-gas"));
            properties.insert("correlationKeys".into(), json!(keys));
        }
        entity.properties = properties;
        entities.push(entity);
    }
    entities.truncate(limit);
    entities
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ErcotFuelMixPayload {
    monthly_capacity: HashMap<String, f64>,
    data: HashMap<String, HashMap<String, HashMap<String, ErcotFuelObservation>>>,
}

#[derive(Clone, Deserialize)]
struct ErcotFuelObservation {
    gen: Option<f64>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ErcotSupplyDemandPayload {
    data: Vec<ErcotSupplyDemandRow>,
    forecast: Vec<ErcotSupplyDemandForecast>,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ErcotSupplyDemandRow {
    capacity: Option<f64>,
    demand: Option<f64>,
    forecast: Option<i64>,
    timestamp: String,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ErcotSupplyDemandForecast {
    avail_cap_gen: Option<f64>,
    forecasted_demand: Option<f64>,
    timestamp: String,
}

fn value_stats(values: &[f64]) -> (Option<f64>, Option<f64>, Option<f64>, Option<f64>) {
    let low = values.iter().copied().reduce(f64::min);
    let high = values.iter().copied().reduce(f64::max);
    (
        low,
        high,
        low.zip(high).map(|(l, h)| (l + h) / 2.0),
        (!values.is_empty()).then_some(values.iter().sum::<f64>() / values.len() as f64),
    )
}

pub fn parse_ercot_fuel_mix(
    bytes: &[u8],
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
) -> Vec<GeoEntity> {
    if !valid_coordinates(context.latitude, context.longitude) || limit == 0 {
        return vec![];
    }
    let Ok(payload) = serde_json::from_slice::<ErcotFuelMixPayload>(bytes) else {
        return vec![];
    };
    let mut observations: HashMap<String, Vec<(DateTime<Utc>, NaiveDate, f64)>> = HashMap::new();
    for day in payload.data.values() {
        for (time_text, fuels) in day {
            let Some((timestamp, date)) = parse_ercot_timestamp(time_text) else {
                continue;
            };
            for (fuel, observation) in fuels {
                if let Some(value) = observation.gen {
                    observations
                        .entry(fuel.clone())
                        .or_default()
                        .push((timestamp, date, value));
                }
            }
        }
    }
    let latest_date = observations
        .values()
        .flat_map(|rows| rows.iter().map(|row| row.1))
        .max();
    let mut fuels = observations.into_iter().collect::<Vec<_>>();
    fuels.sort_by_key(|(fuel, _)| fuel.clone());
    let positive_total = fuels
        .iter()
        .filter(|(fuel, _)| {
            !matches!(
                fuel.as_str(),
                "Power Storage Charging" | "Power Storage Discharging"
            )
        })
        .filter_map(|(_, rows)| {
            rows.iter()
                .filter(|row| Some(row.1) == latest_date)
                .max_by_key(|row| row.0)
                .map(|row| row.2)
        })
        .filter(|value| *value > 0.0)
        .sum::<f64>();
    let mut entities = Vec::new();
    for (fuel, mut rows) in fuels.into_iter().take(limit) {
        rows.sort_by_key(|row| row.0);
        let current_rows = rows
            .iter()
            .filter(|row| Some(row.1) == latest_date)
            .copied()
            .collect::<Vec<_>>();
        let Some((latest_time, _, latest)) = current_rows.last().copied() else {
            continue;
        };
        let values = current_rows.iter().map(|row| row.2).collect::<Vec<_>>();
        let (low, high, midpoint, average) = value_stats(&values);
        let range_position = low
            .zip(high)
            .and_then(|(l, h)| ((h - l) > 0.0).then_some((latest - l) / (h - l)));
        let day_change = values.first().map(|first| latest - first);
        let capacity = payload.monthly_capacity.get(&fuel).copied();
        let capacity_utilization = capacity
            .filter(|capacity| *capacity > 0.0)
            .map(|capacity| latest / capacity);
        let share = (latest > 0.0 && positive_total > 0.0).then_some(latest / positive_total);
        let trend = if latest < 0.0 {
            "net-negative-or-charging"
        } else if range_position.is_some_and(|v| v >= 0.8) {
            "near-operating-day-high"
        } else if range_position.is_some_and(|v| v <= 0.2) {
            "near-operating-day-low"
        } else {
            "mid-range-output"
        };
        let mut entity = entity_with_context(
            format!("ercot-fuel-{}", slug(&fuel)),
            plugin_id,
            context,
            latest_time,
            format!("ERCOT {fuel} Output"),
        );
        let mut properties = shared_correlation_properties(context);
        properties.insert("newsCategory".into(), json!("power-generation"));
        properties.insert("market".into(), json!("ERCOT generation fuel mix"));
        properties.insert("fuelType".into(), json!(fuel));
        properties.insert("latestOutputMw".into(), json!(latest));
        properties.insert("positiveOutputShare".into(), json!(share));
        properties.insert("monthlyCapacityMw".into(), json!(capacity));
        properties.insert("capacityUtilization".into(), json!(capacity_utilization));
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
            "alias":"MSA","scope":"ERCOT five-minute generation output by fuel type","trendState":trend,
            "supportLevel":low,"resistanceLevel":high,"midpointLevel":midpoint,"rangePosition":range_position,
            "capacityUtilization":capacity_utilization,"positiveOutputShare":share,"operatingDayChangeMw":day_change,
            "interpretation":"ERCOT fuel-level output, especially wind/solar/gas/storage, frames Texas power scarcity, renewable congestion, natural-gas burn, and ancillary-service risk. Storage charging can appear as negative net generation."
        }));
        properties.insert("timestampMeaning".into(), json!("ERCOT dashboard timestamps are Central-prevailing local times converted to UTC; operating-day analytics use the latest local operating date."));
        properties.insert("locationName".into(), json!(context.anchor_label));
        properties.insert("locationType".into(), json!("power-generation-fuel-mix"));
        properties.insert("isEventLocation".into(), json!(false));
        if let Some(keys) = properties
            .get("correlationKeys")
            .and_then(Value::as_array)
            .cloned()
        {
            let mut keys = keys;
            keys.push(json!("energy:ercot-power"));
            keys.push(json!("market:us-energy"));
            keys.push(json!(format!("fuel:{}", slug(&fuel))));
            if fuel == "Natural Gas" {
                keys.push(json!("commodity:natural-gas"));
            }
            if matches!(fuel.as_str(), "Wind" | "Solar" | "Hydro") {
                keys.push(json!("theme:renewable-generation"));
            }
            properties.insert("correlationKeys".into(), json!(keys));
        }
        entity.properties = properties;
        entities.push(entity);
    }
    entities
}

pub fn parse_ercot_supply_demand(
    bytes: &[u8],
    plugin_id: &str,
    context: &SourceContext,
) -> Vec<GeoEntity> {
    if !valid_coordinates(context.latitude, context.longitude) {
        return vec![];
    }
    let Ok(payload) = serde_json::from_slice::<ErcotSupplyDemandPayload>(bytes) else {
        return vec![];
    };
    let mut rows = payload
        .data
        .iter()
        .filter_map(|row| {
            let (timestamp, date) = parse_ercot_timestamp(&row.timestamp)?;
            Some((
                timestamp,
                date,
                row.capacity?,
                row.demand?,
                row.forecast.unwrap_or(0),
            ))
        })
        .collect::<Vec<_>>();
    rows.sort_by_key(|row| row.0);
    let actual = rows
        .iter()
        .filter(|row| row.4 == 0)
        .copied()
        .collect::<Vec<_>>();
    let Some((latest_time, _, capacity, demand, _)) = actual.last().copied() else {
        return vec![];
    };
    let demands = actual.iter().map(|row| row.3).collect::<Vec<_>>();
    let capacities = actual.iter().map(|row| row.2).collect::<Vec<_>>();
    let (low, high, midpoint, average) = value_stats(&demands);
    let (cap_low, cap_high, _, cap_average) = value_stats(&capacities);
    let reserve = capacity - demand;
    let reserve_margin = (demand != 0.0).then_some(reserve / demand);
    let range_position = low
        .zip(high)
        .and_then(|(l, h)| ((h - l) > 0.0).then_some((demand - l) / (h - l)));
    let tightest = actual.iter().map(|row| row.2 - row.3).reduce(f64::min);
    let scarcity = if reserve_margin.is_some_and(|v| v < 0.08) {
        "critical-reserve-margin"
    } else if reserve_margin.is_some_and(|v| v < 0.15) {
        "tight-reserve-margin"
    } else if range_position.is_some_and(|v| v >= 0.8) {
        "high-demand"
    } else {
        "adequate-reserves"
    };
    let forecasts = payload
        .forecast
        .iter()
        .filter_map(|row| {
            let (timestamp, _) = parse_ercot_timestamp(&row.timestamp)?;
            Some((timestamp, row.avail_cap_gen?, row.forecasted_demand?))
        })
        .collect::<Vec<_>>();
    let min_forecast_reserve = forecasts.iter().map(|row| row.1 - row.2).reduce(f64::min);
    let peak_forecast_demand = forecasts.iter().map(|row| row.2).reduce(f64::max);
    let mut entity = entity_with_context(
        "ercot-supply-demand".into(),
        plugin_id,
        context,
        latest_time,
        "ERCOT Supply-Demand Balance".into(),
    );
    let mut properties = shared_correlation_properties(context);
    properties.insert("newsCategory".into(), json!("power-demand"));
    properties.insert("market".into(), json!("ERCOT supply-demand balance"));
    properties.insert("currentDemandMw".into(), json!(demand));
    properties.insert("currentCapacityMw".into(), json!(capacity));
    properties.insert("currentReserveMw".into(), json!(reserve));
    properties.insert("currentReserveMargin".into(), json!(reserve_margin));
    properties.insert("operatingDayDemandLowMw".into(), json!(low));
    properties.insert("operatingDayDemandHighMw".into(), json!(high));
    properties.insert("operatingDayDemandMidpointMw".into(), json!(midpoint));
    properties.insert("operatingDayDemandAverageMw".into(), json!(average));
    properties.insert("operatingDayCapacityLowMw".into(), json!(cap_low));
    properties.insert("operatingDayCapacityHighMw".into(), json!(cap_high));
    properties.insert("operatingDayCapacityAverageMw".into(), json!(cap_average));
    properties.insert(
        "operatingDayDemandRangePosition".into(),
        json!(range_position),
    );
    properties.insert("tightestObservedReserveMw".into(), json!(tightest));
    properties.insert(
        "minimumForwardReserveMw".into(),
        json!(min_forecast_reserve),
    );
    properties.insert("peakForwardDemandMw".into(), json!(peak_forecast_demand));
    properties.insert("scarcityState".into(), json!(scarcity));
    properties.insert("keyLevels".into(),json!([
        {"type":"demand-low","label":"Observed demand low","value":low,"unit":"MW"},
        {"type":"demand-midpoint","label":"Observed demand midpoint","value":midpoint,"unit":"MW"},
        {"type":"demand-high","label":"Observed demand high","value":high,"unit":"MW"},
        {"type":"reserve-low","label":"Tightest observed reserve","value":tightest,"unit":"MW"},
        {"type":"forward-reserve-low","label":"Minimum forward reserve","value":min_forecast_reserve,"unit":"MW"}
    ]));
    properties.insert("marketStructureAnalysis".into(),json!({
        "alias":"MSA","scope":"ERCOT five-minute supply-demand balance and seven-day hourly forecast","trendState":scarcity,
        "supportLevel":low,"resistanceLevel":high,"midpointLevel":midpoint,"rangePosition":range_position,
        "currentReserveMargin":reserve_margin,"minimumForwardReserveMw":min_forecast_reserve,"peakForwardDemandMw":peak_forecast_demand,
        "interpretation":"ERCOT demand, committed capacity, reserve margin, and forward scarcity are direct power-price and natural-gas demand inputs; tight margins increase scarcity-price and ancillary-service risk."
    }));
    properties.insert("timestampMeaning".into(),json!("ERCOT dashboard timestamps are Central-prevailing local times converted to UTC. Rows flagged as forecast are excluded from realized operating statistics; separate forward reserve metrics use the official hourly forecast."));
    properties.insert("locationName".into(), json!(context.anchor_label));
    properties.insert("locationType".into(), json!("power-supply-demand"));
    properties.insert("isEventLocation".into(), json!(false));
    if let Some(keys) = properties
        .get("correlationKeys")
        .and_then(Value::as_array)
        .cloned()
    {
        let mut keys = keys;
        keys.push(json!("energy:ercot-power"));
        keys.push(json!("market:us-energy"));
        keys.push(json!("commodity:natural-gas"));
        properties.insert("correlationKeys".into(), json!(keys));
    }
    entity.properties = properties;
    vec![entity]
}

fn json_number(value: Option<&Value>) -> Option<f64> {
    value?.as_f64()
}

fn insert_common_power_correlations(properties: &mut serde_json::Map<String, Value>, extra: &str) {
    if let Some(keys) = properties
        .get("correlationKeys")
        .and_then(Value::as_array)
        .cloned()
    {
        let mut keys = keys;
        keys.push(json!("energy:ercot-power"));
        keys.push(json!("market:us-energy"));
        keys.push(json!("commodity:natural-gas"));
        keys.push(json!(extra));
        properties.insert("correlationKeys".into(), json!(keys));
    }
}

pub fn parse_ercot_system_demand(
    bytes: &[u8],
    plugin_id: &str,
    context: &SourceContext,
) -> Vec<GeoEntity> {
    if !valid_coordinates(context.latitude, context.longitude) {
        return vec![];
    }
    let Ok(root) = serde_json::from_slice::<Value>(bytes) else {
        return vec![];
    };
    let read_rows = |section: &str| {
        root.get(section)
            .and_then(|s| s.get("data"))
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default()
    };
    let mut actual = Vec::new();
    for row in read_rows("currentDay") {
        let Some((timestamp, _)) = row
            .get("timestamp")
            .and_then(Value::as_str)
            .and_then(parse_ercot_timestamp)
        else {
            continue;
        };
        let Some(load) = json_number(row.get("systemLoad")) else {
            continue;
        };
        actual.push((
            timestamp,
            load,
            json_number(row.get("currentLoadForecast")),
            json_number(row.get("dayAheadForecast")),
            json_number(row.get("currentDayHsl")),
        ));
    }
    actual.sort_by_key(|r| r.0);
    let Some((latest_time, load, forecast, day_ahead, hsl)) = actual.last().copied() else {
        return vec![];
    };
    let loads = actual.iter().map(|r| r.1).collect::<Vec<_>>();
    let (low, high, midpoint, average) = value_stats(&loads);
    let hsls = actual.iter().filter_map(|r| r.4).collect::<Vec<_>>();
    let (hsl_low, hsl_high, _, _) = value_stats(&hsls);
    let forecast_error = forecast.map(|f| load - f);
    let day_ahead_error = day_ahead.map(|f| load - f);
    let hsl_headroom = hsl.map(|h| h - load);
    let ramps = actual
        .windows(2)
        .filter(|p| p[1].0 - p[0].0 == chrono::Duration::hours(1))
        .map(|p| p[1].1 - p[0].1)
        .collect::<Vec<_>>();
    let max_ramp = ramps.iter().copied().filter(|v| *v > 0.0).reduce(f64::max);
    let max_drop = ramps.iter().copied().filter(|v| *v < 0.0).reduce(f64::min);
    let range_position = low
        .zip(high)
        .and_then(|(l, h)| ((h - l) > 0.0).then_some((load - l) / (h - l)));
    let mut forward = Vec::new();
    for row in read_rows("nextDay") {
        let Some((timestamp, _)) = row
            .get("timestamp")
            .and_then(Value::as_str)
            .and_then(parse_ercot_timestamp)
        else {
            continue;
        };
        let Some(demand) = json_number(row.get("currentLoadForecast"))
            .or_else(|| json_number(row.get("dayAheadForecast")))
        else {
            continue;
        };
        let capacity =
            json_number(row.get("currentDayHsl")).or_else(|| json_number(row.get("dayAheadHsl")));
        forward.push((timestamp, demand, capacity));
    }
    let tightest_forward = headroom_min(&forward);
    let peak_forward = forward.iter().map(|r| r.1).reduce(f64::max);
    let scarcity = if hsl_headroom.is_some_and(|v| v < 3000.0) {
        "tight-current-supply-cushion"
    } else if tightest_forward.is_some_and(|v| v < 3000.0) {
        "tight-forward-supply-cushion"
    } else if range_position.is_some_and(|v| v >= 0.85) {
        "near-demand-peak"
    } else {
        "adequate-supply-cushion"
    };
    let mut entity = entity_with_context(
        "ercot-system-demand".into(),
        plugin_id,
        context,
        latest_time,
        "ERCOT System Demand".into(),
    );
    let mut properties = shared_correlation_properties(context);
    properties.insert("newsCategory".into(), json!("power-demand"));
    properties.insert("market".into(), json!("ERCOT system demand"));
    properties.insert("currentSystemLoadMw".into(), json!(load));
    properties.insert("currentLoadForecastMw".into(), json!(forecast));
    properties.insert("dayAheadForecastMw".into(), json!(day_ahead));
    properties.insert("loadForecastErrorMw".into(), json!(forecast_error));
    properties.insert("dayAheadForecastErrorMw".into(), json!(day_ahead_error));
    properties.insert("currentDayHslMw".into(), json!(hsl));
    properties.insert("supplyCushionMw".into(), json!(hsl_headroom));
    properties.insert("operatingDayLoadLowMw".into(), json!(low));
    properties.insert("operatingDayLoadHighMw".into(), json!(high));
    properties.insert("operatingDayLoadMidpointMw".into(), json!(midpoint));
    properties.insert("operatingDayLoadAverageMw".into(), json!(average));
    properties.insert("operatingDayRangePosition".into(), json!(range_position));
    properties.insert("hslLowMw".into(), json!(hsl_low));
    properties.insert("hslHighMw".into(), json!(hsl_high));
    properties.insert("maxHourlyRampMw".into(), json!(max_ramp));
    properties.insert("maxHourlyDropMw".into(), json!(max_drop.map(f64::abs)));
    properties.insert(
        "tightestForwardSupplyCushionMw".into(),
        json!(tightest_forward),
    );
    properties.insert("peakForwardDemandMw".into(), json!(peak_forward));
    properties.insert("scarcityState".into(), json!(scarcity));
    properties.insert("keyLevels".into(),json!([{"type":"load-low","label":"Operating-day load low","value":low,"unit":"MW"},{"type":"load-midpoint","label":"Operating-day load midpoint","value":midpoint,"unit":"MW"},{"type":"load-high","label":"Operating-day load high","value":high,"unit":"MW"},{"type":"supply-cushion","label":"Current supply cushion","value":hsl_headroom,"unit":"MW"},{"type":"forward-cushion-low","label":"Tightest forward supply cushion","value":tightest_forward,"unit":"MW"}]));
    properties.insert("marketStructureAnalysis".into(),json!({"alias":"MSA","scope":"ERCOT hourly actual and forecast system demand","trendState":scarcity,"supportLevel":low,"resistanceLevel":high,"midpointLevel":midpoint,"rangePosition":range_position,"forecastErrorMw":forecast_error,"supplyCushionMw":hsl_headroom,"forwardSupplyCushionMw":tightest_forward,"interpretation":"ERCOT system demand, forecast error, high-sustained-limit headroom, and hourly ramps are direct scarcity-price, power-volatility, and natural-gas demand inputs."}));
    properties.insert("timestampMeaning".into(),json!("ERCOT timestamps are Central-prevailing local hour-ending times converted to UTC. Current-day rows with actual system load drive realized statistics; next-day rows drive forward cushion metrics."));
    properties.insert("locationName".into(), json!(context.anchor_label));
    properties.insert("locationType".into(), json!("power-demand"));
    properties.insert("isEventLocation".into(), json!(false));
    insert_common_power_correlations(&mut properties, "theme:power-scarcity");
    entity.properties = properties;
    vec![entity]
}

fn headroom_min(rows: &[(DateTime<Utc>, f64, Option<f64>)]) -> Option<f64> {
    rows.iter()
        .filter_map(|(_, demand, capacity)| capacity.map(|capacity| capacity - demand))
        .reduce(f64::min)
}

pub fn parse_ercot_ancillary_services(
    bytes: &[u8],
    plugin_id: &str,
    context: &SourceContext,
) -> Vec<GeoEntity> {
    if !valid_coordinates(context.latitude, context.longitude) {
        return vec![];
    }
    let Ok(root) = serde_json::from_slice::<Value>(bytes) else {
        return vec![];
    };
    let mut frequency_rows = Vec::new();
    for row in root
        .get("data")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
    {
        let Some((timestamp, _)) = row
            .get("timestamp")
            .and_then(Value::as_str)
            .and_then(parse_ercot_timestamp)
        else {
            continue;
        };
        let Some(freq) = json_number(row.get("currentFrequency")) else {
            continue;
        };
        frequency_rows.push((timestamp, freq));
    }
    frequency_rows.sort_by_key(|r| r.0);
    let Some((latest_time, frequency)) = frequency_rows.last().copied() else {
        return vec![];
    };
    let values = frequency_rows.iter().map(|r| r.1).collect::<Vec<_>>();
    let (low, high, midpoint, average) = value_stats(&values);
    let deviation = frequency - 60.0;
    let max_deviation = values.iter().map(|v| (v - 60.0).abs()).reduce(f64::max);
    let reg_up = json_number(root.get("lastUndeployedRegUp"));
    let reg_down = json_number(root.get("lastUndeployedRegDown"));
    let rrs = json_number(root.get("lastRrs"));
    let nsrs = json_number(root.get("lastNsrs"));
    let ecrs = json_number(root.get("lastEcrs"));
    let deployed_up = json_number(root.get("lastDeployedRegUp"));
    let deployed_down = json_number(root.get("lastDeployedRegDown"));
    let undeployed_total = [reg_up, reg_down].into_iter().flatten().sum::<f64>();
    let awarded_reserve_total = [rrs, nsrs, ecrs].into_iter().flatten().sum::<f64>();
    let state = if frequency < 59.9 || frequency > 60.1 {
        "frequency-excursion"
    } else if undeployed_total < 1000.0 {
        "thin-ancillary-reserves"
    } else {
        "normal-frequency-and-reserves"
    };
    let mut entity = entity_with_context(
        "ercot-ancillary-services".into(),
        plugin_id,
        context,
        latest_time,
        "ERCOT Frequency and Ancillary Reserves".into(),
    );
    let mut properties = shared_correlation_properties(context);
    properties.insert("newsCategory".into(), json!("power-grid-stress"));
    properties.insert("market".into(), json!("ERCOT ancillary services"));
    properties.insert("currentFrequencyHz".into(), json!(frequency));
    properties.insert("frequencyDeviationHz".into(), json!(deviation));
    properties.insert("frequencyLowHz".into(), json!(low));
    properties.insert("frequencyHighHz".into(), json!(high));
    properties.insert("frequencyMidpointHz".into(), json!(midpoint));
    properties.insert("frequencyAverageHz".into(), json!(average));
    properties.insert(
        "maxAbsoluteFrequencyDeviationHz".into(),
        json!(max_deviation),
    );
    properties.insert("undeployedRegUpMw".into(), json!(reg_up));
    properties.insert("undeployedRegDownMw".into(), json!(reg_down));
    properties.insert("responsiveReserveMw".into(), json!(rrs));
    properties.insert("nonSpinningReserveMw".into(), json!(nsrs));
    properties.insert("contingencyReserveMw".into(), json!(ecrs));
    properties.insert("deployedRegUpMw".into(), json!(deployed_up));
    properties.insert("deployedRegDownMw".into(), json!(deployed_down));
    properties.insert(
        "undeployedRegulationTotalMw".into(),
        json!(undeployed_total),
    );
    properties.insert(
        "ancillaryAwardedReserveTotalMw".into(),
        json!(awarded_reserve_total),
    );
    properties.insert("gridStressState".into(), json!(state));
    properties.insert("keyLevels".into(),json!([{"type":"frequency-low","label":"Observed frequency low","value":low,"unit":"Hz"},{"type":"nominal-frequency","label":"Nominal frequency","value":60.0,"unit":"Hz"},{"type":"frequency-high","label":"Observed frequency high","value":high,"unit":"Hz"},{"type":"ancillary-total","label":"Undeployed regulation total","value":undeployed_total,"unit":"MW"}]));
    properties.insert("marketStructureAnalysis".into(),json!({"alias":"MSA","scope":"ERCOT ten-second frequency and ancillary reserve posture","trendState":state,"supportLevel":low,"resistanceLevel":high,"midpointLevel":midpoint,"frequencyDeviationHz":deviation,"undeployedRegulationTotalMw":undeployed_total,"awardedReserveTotalMw":awarded_reserve_total,"interpretation":"Frequency deviation and undeployed regulation/contingency reserves reveal real-time grid stress and scarcity-pricing risk, especially when renewable ramps or demand spikes tighten balancing capacity."}));
    properties.insert("timestampMeaning".into(),json!("ERCOT frequency timestamps are Central-prevailing local ten-second observations converted to UTC; reserve quantities are the latest dashboard values."));
    properties.insert("locationName".into(), json!(context.anchor_label));
    properties.insert("locationType".into(), json!("power-grid-stress"));
    properties.insert("isEventLocation".into(), json!(false));
    insert_common_power_correlations(&mut properties, "theme:grid-frequency");
    entity.properties = properties;
    vec![entity]
}

fn ercot_json_number(value: Option<&Value>) -> Option<f64> {
    value?.as_f64()
}

pub fn parse_ercot_dc_tie_flows(
    bytes: &[u8],
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
) -> Vec<GeoEntity> {
    if !valid_coordinates(context.latitude, context.longitude) || limit == 0 {
        return vec![];
    }
    let Ok(root) = serde_json::from_slice::<Value>(bytes) else {
        return vec![];
    };
    let rows = root
        .get("data")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let profiles = [
        ("dcE", "welsh-dc-tie", "Welsh DC Tie", 33.0553, -94.8418),
        ("dcN", "north-dc-tie", "North DC Tie", 34.1302, -99.1424),
        ("dcL", "laredo-dc-tie", "Laredo DC Tie", 27.5035, -99.5075),
        (
            "dcR",
            "railroad-dc-tie",
            "Railroad DC Tie",
            26.2159,
            -98.3253,
        ),
    ];
    let mut entities = Vec::new();
    for (key, slug_name, label, lat, lon) in profiles.into_iter().take(limit) {
        let mut observations = rows
            .iter()
            .filter_map(|row| {
                let timestamp = row
                    .get("updateTs")
                    .and_then(Value::as_i64)
                    .and_then(|seconds| DateTime::from_timestamp(seconds, 0))?;
                ercot_json_number(row.get(key)).map(|v| (timestamp.with_timezone(&Utc), v))
            })
            .collect::<Vec<_>>();
        observations.sort_by_key(|r| r.0);
        let Some((latest_time, latest)) = observations.last().copied() else {
            continue;
        };
        let values = observations.iter().map(|r| r.1).collect::<Vec<_>>();
        let (low, high, midpoint, average) = value_stats(&values);
        let range_position = low
            .zip(high)
            .and_then(|(l, h)| ((h - l) > 0.0).then_some((latest - l) / (h - l)));
        let mut last_sign = None;
        let mut reversal_count = 0;
        for (_, value) in &observations {
            if *value == 0.0 {
                continue;
            }
            let sign = value.signum();
            if last_sign.is_some_and(|last| last != sign) {
                reversal_count += 1;
            }
            last_sign = Some(sign);
        }
        let state = if latest.abs() >= 100.0 {
            "large-interchange-flow"
        } else if reversal_count > 0 {
            "flow-direction-variable"
        } else {
            "steady-interchange-flow"
        };
        let mut entity = entity_with_context(
            format!("ercot-{slug_name}"),
            plugin_id,
            context,
            latest_time,
            format!("ERCOT {label} Flow"),
        );
        entity.latitude = lat;
        entity.longitude = lon;
        let mut properties = shared_correlation_properties(context);
        properties.insert("newsCategory".into(), json!("power-transmission"));
        properties.insert("market".into(), json!("ERCOT DC tie flows"));
        properties.insert("tie".into(), json!(label));
        properties.insert("latestFlowMw".into(), json!(latest));
        properties.insert("operatingDayLowMw".into(), json!(low));
        properties.insert("operatingDayHighMw".into(), json!(high));
        properties.insert("operatingDayMidpointMw".into(), json!(midpoint));
        properties.insert("operatingDayAverageMw".into(), json!(average));
        properties.insert("operatingDayRangePosition".into(), json!(range_position));
        properties.insert("flowReversalCount".into(), json!(reversal_count));
        properties.insert("flowState".into(), json!(state));
        properties.insert("keyLevels".into(),json!([{"type":"flow-low","label":"Operating-day flow low","value":low,"unit":"MW"},{"type":"flow-midpoint","label":"Operating-day flow midpoint","value":midpoint,"unit":"MW"},{"type":"latest-flow","label":"Latest flow","value":latest,"unit":"MW"},{"type":"flow-high","label":"Operating-day flow high","value":high,"unit":"MW"}]));
        properties.insert("marketStructureAnalysis".into(),json!({"alias":"MSA","scope":"ERCOT five-minute DC tie interchange","trendState":state,"supportLevel":low,"resistanceLevel":high,"midpointLevel":midpoint,"rangePosition":range_position,"flowReversalCount":reversal_count,"interpretation":"DC tie flows reveal regional power arbitrage, scarcity imports/exports, and transmission stress linking ERCOT with neighboring systems. Preserve the signed ERCOT dashboard convention rather than inferring direction."}));
        properties.insert("timestampMeaning".into(),json!("ERCOT updateTs values are Unix-millisecond timestamps converted to UTC; dashboard flow sign conventions are preserved without reinterpretation."));
        properties.insert("dataCaveat".into(),json!("ERCOT publishes DC tie codes without direction metadata in this endpoint; values are signed exactly as published."));
        properties.insert("locationName".into(), json!(label));
        properties.insert("locationType".into(), json!("power-dc-tie"));
        properties.insert("isEventLocation".into(), json!(false));
        if let Some(keys) = properties
            .get("correlationKeys")
            .and_then(Value::as_array)
            .cloned()
        {
            let mut keys = keys;
            keys.push(json!("energy:ercot-power"));
            keys.push(json!("market:us-energy"));
            keys.push(json!("theme:power-transmission"));
            keys.push(json!(format!("dc-tie:{slug_name}")));
            properties.insert("correlationKeys".into(), json!(keys));
        }
        entity.properties = properties;
        entities.push(entity);
    }
    entities
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx() -> SourceContext {
        SourceContext {
            latitude: 30.267,
            longitude: -97.743,
            anchor_label: "Austin".into(),
            theme: "power-markets".into(),
            asset_class: "energy".into(),
            keywords: vec![],
            related_layers: vec![],
        }
    }

    #[test]
    fn parses_hub_levels_spreads_offsets_and_negative_prices() {
        let data = br#"{
            "lastUpdated":"2026-11-28 12:32:00-0600",
            "rtSppData":[
                {"intervalEnding":"00:15","dstFlag":"N","timestamp":"2026-11-28 00:15:00-0600","hbBusAvg":16.71,"hbHubAvg":16.72,"hbHouston":16.7,"hbNorth":16.7,"hbPan":16.75,"hbSouth":16.69,"hbWest":16.77},
                {"intervalEnding":"12:30","dstFlag":"N","timestamp":"2026-11-28 12:30:00-0600","hbBusAvg":0.19,"hbHubAvg":-0.19,"hbHouston":-0.24,"hbNorth":0.64,"hbPan":-2.23,"hbSouth":0.37,"hbWest":-1.55}
            ],
            "damSppData":[]
        }"#;
        let entities = parse_ercot_realtime_prices(data, "test", &ctx(), 10);
        assert_eq!(entities.len(), 6);
        let west = entities
            .iter()
            .find(|entity| entity.properties["hubName"] == json!("West Hub"))
            .unwrap();
        assert_eq!(west.properties["currentRealTimePrice"], json!(-1.55));
        assert_eq!(west.properties["operatingDayLow"], json!(-1.55));
        assert_eq!(west.properties["operatingDayHigh"], json!(16.77));
        assert_eq!(
            west.properties["priceState"],
            json!("negative-price-renewable-congestion")
        );
        assert_eq!(west.properties["crossHubPriceSpread"], json!(2.87));
        assert_eq!(west.timestamp.to_rfc3339(), "2026-11-28T18:30:00+00:00");
        assert!(west.properties["correlationKeys"]
            .as_array()
            .unwrap()
            .contains(&json!("energy:ercot-power")));
    }
}
