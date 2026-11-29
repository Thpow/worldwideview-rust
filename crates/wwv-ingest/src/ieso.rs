use crate::support::valid_coordinates;
use crate::yahoo::{entity_with_context, shared_correlation_properties, SourceContext};
use chrono::{DateTime, FixedOffset, NaiveDate, TimeZone, Utc};
use chrono_tz::America::Toronto;
use serde_json::{json, Value};
use std::collections::HashMap;
use wwv_core::GeoEntity;

#[derive(Clone)]
struct ZoneObservation {
    timestamp: DateTime<Utc>,
    interval: u32,
    price: f64,
    loss_price: Option<f64>,
    congestion_price: Option<f64>,
    flag: Option<String>,
}

fn child_text(node: roxmltree::Node<'_, '_>, name: &str) -> Option<String> {
    node.children()
        .find(|child| child.is_element() && child.tag_name().name() == name)
        .and_then(|child| child.text())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}

fn document_text(document: &roxmltree::Document<'_>, name: &str) -> Option<String> {
    document
        .descendants()
        .find(|node| node.is_element() && node.tag_name().name() == name)
        .and_then(|node| node.text())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}

fn parse_number(value: Option<String>) -> Option<f64> {
    value?
        .parse::<f64>()
        .ok()
        .filter(|number| number.is_finite())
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

fn interval_timestamp(date: &str, hour: u32, interval: u32) -> Option<DateTime<Utc>> {
    if !(1..=24).contains(&hour) || !(1..=12).contains(&interval) {
        return None;
    }
    let date = NaiveDate::parse_from_str(date, "%Y-%m-%d").ok()?;
    let hour_start = date.and_hms_opt(hour - 1, 0, 0)?;
    let naive = hour_start + chrono::Duration::minutes((interval - 1) as i64 * 5);
    let eastern_standard = FixedOffset::west_opt(5 * 60 * 60)?;
    Some(
        eastern_standard
            .from_local_datetime(&naive)
            .single()?
            .with_timezone(&Utc),
    )
}

fn zone_profile(zone: &str) -> Option<(&'static str, f64, f64)> {
    match zone {
        "EAST:HUB" => Some(("Eastern Ontario", 44.231, -76.486)),
        "ESSA:HUB" => Some(("Essa / Barrie", 44.389, -79.690)),
        "NIAGARA:HUB" => Some(("Niagara", 43.089, -79.084)),
        "NORTHEAST:HUB" => Some(("Northeastern Ontario", 46.490, -80.990)),
        "NORTHWEST:HUB" => Some(("Northwestern Ontario", 48.380, -89.250)),
        "OTTAWA:HUB" => Some(("Ottawa", 45.421, -75.697)),
        "SOUTHWEST:HUB" => Some(("Southwestern Ontario", 42.984, -81.246)),
        "TORONTO:HUB" => Some(("Toronto", 43.653, -79.383)),
        "WEST:HUB" => Some(("Western Ontario", 43.451, -80.492)),
        _ => None,
    }
}

pub fn parse_ieso_zonal_prices(
    bytes: &[u8],
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
) -> Vec<GeoEntity> {
    if !valid_coordinates(context.latitude, context.longitude) {
        return vec![];
    }
    let Ok(document) = roxmltree::Document::parse(std::str::from_utf8(bytes).unwrap_or_default())
    else {
        return vec![];
    };
    let Some(delivery_date) = document_text(&document, "DELIVERYDATE") else {
        return vec![];
    };
    let Some(delivery_hour) =
        document_text(&document, "DELIVERYHOUR").and_then(|value| value.parse::<u32>().ok())
    else {
        return vec![];
    };

    let mut zones = Vec::new();
    for zone_node in document
        .descendants()
        .filter(|node| node.is_element() && node.tag_name().name() == "TransactionZone")
    {
        let Some(zone_name) = child_text(zone_node, "ZoneName") else {
            continue;
        };
        let mut observations = Vec::new();
        for interval_node in zone_node
            .children()
            .filter(|node| node.is_element() && node.tag_name().name() == "IntervalPrice")
        {
            let Some(interval) =
                child_text(interval_node, "Interval").and_then(|value| value.parse::<u32>().ok())
            else {
                continue;
            };
            let Some(price) = parse_number(child_text(interval_node, "ZonalPrice")) else {
                continue;
            };
            let Some(timestamp) = interval_timestamp(&delivery_date, delivery_hour, interval)
            else {
                continue;
            };
            observations.push(ZoneObservation {
                timestamp,
                interval,
                price,
                loss_price: parse_number(child_text(interval_node, "EnergyLossPrice")),
                congestion_price: parse_number(child_text(interval_node, "EnergyCongPrice")),
                flag: child_text(interval_node, "FlagNo"),
            });
        }
        observations.sort_by_key(|observation| observation.timestamp);
        if !observations.is_empty() {
            zones.push((zone_name, observations));
        }
    }
    zones.sort_by(|(left, _), (right, _)| left.cmp(right));

    let latest_timestamp = zones
        .iter()
        .filter_map(|(_, observations)| observations.last())
        .map(|observation| observation.timestamp)
        .max();
    let latest_prices = zones
        .iter()
        .filter_map(|(zone, observations)| {
            observations.last().and_then(|observation| {
                (Some(observation.timestamp) == latest_timestamp)
                    .then_some((zone.clone(), observation.price))
            })
        })
        .collect::<Vec<_>>();
    let average_price = (!latest_prices.is_empty()).then_some(
        latest_prices.iter().map(|(_, price)| price).sum::<f64>() / latest_prices.len() as f64,
    );
    let highest_zone = latest_prices
        .iter()
        .max_by(|(_, left), (_, right)| left.total_cmp(right));
    let lowest_zone = latest_prices
        .iter()
        .min_by(|(_, left), (_, right)| left.total_cmp(right));
    let cross_zone_spread = highest_zone
        .zip(lowest_zone)
        .map(|((_, high), (_, low))| high - low);

    let mut entities = Vec::new();
    for (zone_name, observations) in zones {
        let Some(latest) = observations.last() else {
            continue;
        };
        let first_price = observations
            .first()
            .map(|observation| observation.price)
            .unwrap_or(latest.price);
        let prices = observations
            .iter()
            .map(|observation| observation.price)
            .collect::<Vec<_>>();
        let hour_low = prices.iter().copied().reduce(f64::min);
        let hour_high = prices.iter().copied().reduce(f64::max);
        let hour_midpoint = hour_low
            .zip(hour_high)
            .map(|(low, high)| (low + high) / 2.0);
        let hour_range = hour_low.zip(hour_high).map(|(low, high)| high - low);
        let hour_average =
            (!prices.is_empty()).then_some(prices.iter().sum::<f64>() / prices.len() as f64);
        let range_position = hour_low
            .zip(hour_range)
            .and_then(|(low, range)| (range > 0.0).then_some((latest.price - low) / range));
        let price_change = latest.price - first_price;
        let price_change_pct = (first_price != 0.0).then_some(price_change / first_price.abs());
        let trend_state = if observations.len() < 3 {
            "insufficient-history"
        } else if range_position.is_some_and(|position| position > 0.75) && price_change > 0.0 {
            "price-strengthening"
        } else if range_position.is_some_and(|position| position < 0.25) && price_change < 0.0 {
            "price-weakening"
        } else if hour_range.is_some_and(|range| price_change.abs() <= range * 0.15) {
            "range-bound"
        } else if price_change > 0.0 {
            "price-recovering"
        } else {
            "price-fading"
        };
        let implied_reference_price = latest
            .loss_price
            .zip(latest.congestion_price)
            .map(|(loss, congestion)| latest.price - loss - congestion);
        let premium_to_average = average_price.map(|average| latest.price - average);
        let (zone_label, latitude, longitude) = zone_profile(&zone_name).unwrap_or((
            zone_name.as_str(),
            context.latitude,
            context.longitude,
        ));
        let mut zone_context = context.clone();
        zone_context.latitude = latitude;
        zone_context.longitude = longitude;
        zone_context.anchor_label = zone_label.into();
        let display_name = format!("IESO {} Zonal Power Price", zone_label);
        let mut entity = entity_with_context(
            slug(&zone_name),
            plugin_id,
            &zone_context,
            latest.timestamp,
            display_name.clone(),
        );
        let mut properties = shared_correlation_properties(&zone_context);
        properties.insert("newsCategory".into(), json!("power-market-price"));
        properties.insert("market".into(), json!("Ontario electricity market"));
        properties.insert("zoneName".into(), json!(zone_name));
        properties.insert("zoneDisplayName".into(), json!(zone_label));
        properties.insert("deliveryDate".into(), json!(delivery_date));
        properties.insert("deliveryHour".into(), json!(delivery_hour));
        properties.insert("deliveryInterval".into(), json!(latest.interval));
        properties.insert("intervalFlag".into(), json!(latest.flag));
        properties.insert("currentZonalPrice".into(), json!(latest.price));
        properties.insert("energyLossPrice".into(), json!(latest.loss_price));
        properties.insert(
            "energyCongestionPrice".into(),
            json!(latest.congestion_price),
        );
        properties.insert(
            "impliedReferencePrice".into(),
            json!(implied_reference_price),
        );
        properties.insert("priceUnit".into(), json!("CAD/MWh"));
        properties.insert(
            "unweightedVirtualZoneAveragePrice".into(),
            json!(average_price),
        );
        properties.insert(
            "premiumToUnweightedVirtualZoneAverage".into(),
            json!(premium_to_average),
        );
        properties.insert(
            "highestPricedZone".into(),
            json!(highest_zone.map(|(zone, _)| zone)),
        );
        properties.insert(
            "lowestPricedZone".into(),
            json!(lowest_zone.map(|(zone, _)| zone)),
        );
        properties.insert("crossZonePriceSpread".into(), json!(cross_zone_spread));
        properties.insert("pricedZoneCount".into(), json!(latest_prices.len()));
        properties.insert("currentHourOpenPrice".into(), json!(first_price));
        properties.insert("currentHourLow".into(), json!(hour_low));
        properties.insert("currentHourHigh".into(), json!(hour_high));
        properties.insert("currentHourAveragePrice".into(), json!(hour_average));
        properties.insert("priceChange".into(), json!(price_change));
        properties.insert("priceChangePct".into(), json!(price_change_pct));
        properties.insert("currentHourRangePosition".into(), json!(range_position));
        properties.insert("observationCount".into(), json!(observations.len()));
        properties.insert(
            "keyLevels".into(),
            json!([
                {"type":"current-hour-low","label":"Current delivery-hour low","value":hour_low,"unit":"CAD/MWh"},
                {"type":"current-hour-midpoint","label":"Current delivery-hour midpoint","value":hour_midpoint,"unit":"CAD/MWh"},
                {"type":"current-hour-average","label":"Current delivery-hour average","value":hour_average,"unit":"CAD/MWh"},
                {"type":"latest-zonal-price","label":"Latest zonal price","value":latest.price,"unit":"CAD/MWh"},
                {"type":"current-hour-high","label":"Current delivery-hour high","value":hour_high,"unit":"CAD/MWh"}
            ]),
        );
        properties.insert(
            "marketStructureAnalysis".into(),
            json!({
                "alias":"MSA",
                "scope":"IESO Ontario five-minute virtual zonal power prices",
                "trendState":trend_state,
                "supportLevel":hour_low,
                "resistanceLevel":hour_high,
                "midpointLevel":hour_midpoint,
                "averageLevel":hour_average,
                "rangePosition":range_position,
                "momentum":price_change,
                "crossZoneSpread":cross_zone_spread,
                "interpretation":"IESO virtual zonal price equals the reference energy price plus zonal loss and congestion components. Unweighted cross-zone spreads expose transmission stress and regional power-market dislocations relevant to Canadian energy trading."
            }),
        );
        properties.insert(
            "timestampMeaning".into(),
            json!("Start time of the five-minute dispatch interval in fixed Eastern Standard Time, converted to UTC; IESO delivery hours use the market's hour-ending convention and EST is used year-round."),
        );
        properties.insert("locationName".into(), json!(zone_label));
        properties.insert("locationType".into(), json!("power-market-zone"));
        properties.insert("isEventLocation".into(), json!(false));
        properties.insert(
            "geographicMeaning".into(),
            json!("Coordinates are an approximate representative centroid of the named IESO virtual transaction zone, not a physical substation or power plant."),
        );
        if let Some(keys) = properties
            .get("correlationKeys")
            .and_then(Value::as_array)
            .cloned()
        {
            let mut keys = keys;
            keys.push(json!("energy:ontario-power"));
            keys.push(json!(format!("power-zone:{}", slug(&zone_name))));
            keys.push(json!("region:ontario"));
            keys.push(json!("market:canada-energy"));
            properties.insert("correlationKeys".into(), json!(keys));
        }
        entity.properties = properties;
        entities.push(entity);
    }
    entities.truncate(limit);
    entities
}

fn ieso_hour_timestamp(date: &str, hour: u32) -> Option<DateTime<Utc>> {
    let date = NaiveDate::parse_from_str(date, "%Y-%m-%d").ok()?;
    if !(1..=24).contains(&hour) {
        return None;
    }
    let naive = date.and_hms_opt(0, 0, 0)? + chrono::Duration::hours(hour as i64);
    let eastern_standard = FixedOffset::west_opt(5 * 60 * 60)?;
    Some(
        eastern_standard
            .from_local_datetime(&naive)
            .single()?
            .with_timezone(&Utc),
    )
}

fn ieso_interval_timestamp(date: &str, hour: u32, interval: u32) -> Option<DateTime<Utc>> {
    let date = NaiveDate::parse_from_str(date, "%Y-%m-%d").ok()?;
    if !(1..=24).contains(&hour) || !(1..=12).contains(&interval) {
        return None;
    }
    let naive = date.and_hms_opt(0, 0, 0)?
        + chrono::Duration::hours((hour - 1) as i64)
        + chrono::Duration::minutes(interval as i64 * 5);
    let eastern_standard = FixedOffset::west_opt(5 * 60 * 60)?;
    Some(
        eastern_standard
            .from_local_datetime(&naive)
            .single()?
            .with_timezone(&Utc),
    )
}

fn ieso_interval_start_timestamp(date: &str, hour: u32, interval: u32) -> Option<DateTime<Utc>> {
    let end = ieso_interval_timestamp(date, hour, interval)?;
    Some(end - chrono::Duration::minutes(5))
}

fn ieso_stats(values: &[f64]) -> (Option<f64>, Option<f64>, Option<f64>, Option<f64>) {
    let low = values.iter().copied().reduce(f64::min);
    let high = values.iter().copied().reduce(f64::max);
    (
        low,
        high,
        low.zip(high).map(|(l, h)| (l + h) / 2.0),
        (!values.is_empty()).then_some(values.iter().sum::<f64>() / values.len() as f64),
    )
}

pub fn parse_ieso_fuel_mix(
    bytes: &[u8],
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
) -> Vec<GeoEntity> {
    if !valid_coordinates(context.latitude, context.longitude) || limit == 0 {
        return vec![];
    }
    let Ok(document) = roxmltree::Document::parse(std::str::from_utf8(bytes).unwrap_or_default())
    else {
        return vec![];
    };
    let mut latest_day: Option<String> = None;
    for daily in document
        .descendants()
        .filter(|n| n.is_element() && n.tag_name().name() == "DailyData")
    {
        let Some(day) = child_text(daily, "Day") else {
            continue;
        };
        latest_day = Some(match latest_day {
            Some(existing) if existing >= day => existing,
            _ => day,
        });
    }
    let Some(latest_day) = latest_day else {
        return vec![];
    };
    let mut rows: HashMap<String, Vec<(DateTime<Utc>, f64, Option<i64>)>> = HashMap::new();
    for daily in document
        .descendants()
        .filter(|n| n.is_element() && n.tag_name().name() == "DailyData")
    {
        let Some(day) = child_text(daily, "Day") else {
            continue;
        };
        if day != latest_day {
            continue;
        }
        for hourly in daily
            .children()
            .filter(|n| n.is_element() && n.tag_name().name() == "HourlyData")
        {
            let Some(hour) = child_text(hourly, "Hour").and_then(|v| v.parse::<u32>().ok()) else {
                continue;
            };
            let Some(timestamp) = ieso_hour_timestamp(&day, hour) else {
                continue;
            };
            for fuel_node in hourly
                .children()
                .filter(|n| n.is_element() && n.tag_name().name() == "FuelTotal")
            {
                let Some(fuel) = child_text(fuel_node, "Fuel") else {
                    continue;
                };
                let energy = fuel_node
                    .children()
                    .find(|n| n.is_element() && n.tag_name().name() == "EnergyValue");
                let output = energy.and_then(|n| parse_number(child_text(n, "Output")));
                let quality = energy
                    .and_then(|n| child_text(n, "OutputQuality"))
                    .and_then(|v| v.parse::<i64>().ok());
                if let Some(output) = output {
                    rows.entry(fuel)
                        .or_default()
                        .push((timestamp, output, quality));
                }
            }
        }
    }
    let mut fuels = rows.into_iter().collect::<Vec<_>>();
    fuels.sort_by_key(|(fuel, _)| fuel.clone());
    let latest_time = fuels.iter().flat_map(|(_, r)| r.iter().map(|x| x.0)).max();
    let positive_total = fuels
        .iter()
        .filter_map(|(_, rows)| {
            rows.iter()
                .filter(|r| Some(r.0) == latest_time)
                .map(|r| r.1)
                .next()
        })
        .filter(|v| *v > 0.0)
        .sum::<f64>();
    let mut entities = Vec::new();
    for (fuel, mut rows) in fuels.into_iter() {
        rows.sort_by_key(|r| r.0);
        let Some((latest_time, latest, quality)) = rows.last().copied() else {
            continue;
        };
        let values = rows.iter().map(|r| r.1).collect::<Vec<_>>();
        let (low, high, midpoint, average) = ieso_stats(&values);
        let range_position = low
            .zip(high)
            .and_then(|(l, h)| ((h - l) > 0.0).then_some((latest - l) / (h - l)));
        let share = (latest > 0.0 && positive_total > 0.0).then_some(latest / positive_total);
        let day_change = values.first().map(|first| latest - first);
        let trend = if range_position.is_some_and(|v| v >= 0.8) {
            "near-operating-day-high"
        } else if range_position.is_some_and(|v| v <= 0.2) {
            "near-operating-day-low"
        } else {
            "mid-range-output"
        };
        let mut entity = entity_with_context(
            format!("ieso-fuel-{}", slug(&fuel)),
            plugin_id,
            context,
            latest_time,
            format!("IESO {fuel} Output"),
        );
        let mut properties = shared_correlation_properties(context);
        properties.insert("newsCategory".into(), json!("power-generation"));
        properties.insert("market".into(), json!("IESO generator output by fuel"));
        properties.insert("fuelType".into(), json!(fuel));
        properties.insert("latestOutputMw".into(), json!(latest));
        properties.insert("outputQuality".into(), json!(quality));
        properties.insert("positiveOutputShare".into(), json!(share));
        properties.insert("operatingDayLowMw".into(), json!(low));
        properties.insert("operatingDayHighMw".into(), json!(high));
        properties.insert("operatingDayMidpointMw".into(), json!(midpoint));
        properties.insert("operatingDayAverageMw".into(), json!(average));
        properties.insert("operatingDayRangePosition".into(), json!(range_position));
        properties.insert("operatingDayChangeMw".into(), json!(day_change));
        properties.insert("trendState".into(), json!(trend));
        properties.insert("keyLevels".into(),json!([{"type":"operating-day-low","label":"Operating-day output low","value":low,"unit":"MW"},{"type":"operating-day-midpoint","label":"Operating-day output midpoint","value":midpoint,"unit":"MW"},{"type":"latest-output","label":"Latest output","value":latest,"unit":"MW"},{"type":"operating-day-high","label":"Operating-day output high","value":high,"unit":"MW"}]));
        properties.insert("marketStructureAnalysis".into(),json!({"alias":"MSA","scope":"IESO hourly generator output by fuel type","trendState":trend,"supportLevel":low,"resistanceLevel":high,"midpointLevel":midpoint,"rangePosition":range_position,"positiveOutputShare":share,"operatingDayChangeMw":day_change,"outputQuality":quality,"interpretation":"Ontario fuel-level output frames power-price formation, natural-gas burn, nuclear baseload, hydro flexibility, wind/solar ramp risk, and intertie value."}));
        properties.insert("timestampMeaning".into(),json!("IESO hour-ending values use fixed Eastern Standard Time (UTC-5) throughout the year and are converted to UTC. OutputQuality is preserved because some reported values are estimates."));
        properties.insert("locationName".into(), json!(context.anchor_label));
        properties.insert("locationType".into(), json!("power-generation-fuel-mix"));
        properties.insert("isEventLocation".into(), json!(false));
        if let Some(keys) = properties
            .get("correlationKeys")
            .and_then(Value::as_array)
            .cloned()
        {
            let mut keys = keys;
            keys.push(json!("energy:ieso-power"));
            keys.push(json!("market:canada-energy"));
            keys.push(json!(format!("fuel:{}", slug(&fuel))));
            if fuel == "GAS" {
                keys.push(json!("commodity:natural-gas"));
            }
            if matches!(fuel.as_str(), "WIND" | "SOLAR" | "HYDRO" | "BIOFUEL") {
                keys.push(json!("theme:renewable-generation"));
            }
            properties.insert("correlationKeys".into(), json!(keys));
        }
        entity.properties = properties;
        entities.push(entity);
    }
    entities.truncate(limit);
    entities
}

fn intertie_profile(name: &str) -> (&str, f64, f64) {
    match name {
        "MANITOBA" => ("Manitoba interface", 49.9, -97.1),
        "MANITOBA SK" => ("Manitoba-Saskatchewan interface", 49.0, -101.4),
        "MICHIGAN" => ("Michigan interface", 42.7, -84.5),
        "MINNESOTA" => ("Minnesota interface", 46.8, -92.1),
        "NEW-YORK" => ("New York interface", 43.0, -76.0),
        _ if name.starts_with("PQ.") => ("Quebec interface", 45.5, -73.6),
        _ => (name, 45.0, -75.0),
    }
}

pub fn parse_ieso_intertie_flows(
    bytes: &[u8],
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
) -> Vec<GeoEntity> {
    if !valid_coordinates(context.latitude, context.longitude) || limit == 0 {
        return vec![];
    }
    let Ok(document) = roxmltree::Document::parse(std::str::from_utf8(bytes).unwrap_or_default())
    else {
        return vec![];
    };
    let Some(date) = document_text(&document, "Date") else {
        return vec![];
    };
    let mut entities = Vec::new();
    for zone_node in document
        .descendants()
        .filter(|n| n.is_element() && n.tag_name().name() == "IntertieZone")
        .take(limit)
    {
        let Some(zone) = child_text(zone_node, "IntertieZoneName") else {
            continue;
        };
        let mut schedules = HashMap::new();
        for schedule in zone_node
            .descendants()
            .filter(|n| n.is_element() && n.tag_name().name() == "Schedule")
        {
            let Some(hour) = child_text(schedule, "Hour").and_then(|v| v.parse::<u32>().ok())
            else {
                continue;
            };
            let import = parse_number(child_text(schedule, "Import")).unwrap_or(0.0);
            let export = parse_number(child_text(schedule, "Export")).unwrap_or(0.0);
            schedules.insert(hour, (import, export));
        }
        let mut actuals = Vec::new();
        for actual in zone_node
            .descendants()
            .filter(|n| n.is_element() && n.tag_name().name() == "Actual")
        {
            let (Some(hour), Some(interval)) = (
                child_text(actual, "Hour").and_then(|v| v.parse::<u32>().ok()),
                child_text(actual, "Interval").and_then(|v| v.parse::<u32>().ok()),
            ) else {
                continue;
            };
            let Some(flow) = parse_number(child_text(actual, "Flow")) else {
                continue;
            };
            let Some(timestamp) = ieso_interval_timestamp(&date, hour, interval) else {
                continue;
            };
            actuals.push((timestamp, hour, flow));
        }
        actuals.sort_by_key(|r| r.0);
        let Some((latest_time, latest_hour, latest_flow)) = actuals.last().copied() else {
            continue;
        };
        let values = actuals.iter().map(|r| r.2).collect::<Vec<_>>();
        let (low, high, midpoint, average) = ieso_stats(&values);
        let range_position = low
            .zip(high)
            .and_then(|(l, h)| ((h - l) > 0.0).then_some((latest_flow - l) / (h - l)));
        let mut last_sign = None;
        let mut reversal_count = 0;
        for (_, _, flow) in &actuals {
            if *flow == 0.0 {
                continue;
            }
            let sign = flow.signum();
            if last_sign.is_some_and(|last| last != sign) {
                reversal_count += 1;
            }
            last_sign = Some(sign);
        }
        let scheduled = schedules.get(&latest_hour).copied();
        let scheduled_net = scheduled.map(|(import, export)| import - export);
        let schedule_error = scheduled_net.map(|net| latest_flow + net); // actual sign appears opposite schedule import-positive convention
        let (location, lat, lon) = intertie_profile(&zone);
        let state = if latest_flow.abs() >= 500.0 {
            "large-intertie-flow"
        } else if reversal_count > 0 {
            "flow-direction-variable"
        } else {
            "steady-intertie-flow"
        };
        let mut entity = entity_with_context(
            format!("ieso-intertie-{}", slug(&zone)),
            plugin_id,
            context,
            latest_time,
            format!("IESO {zone} Intertie Flow"),
        );
        entity.latitude = lat;
        entity.longitude = lon;
        let mut properties = shared_correlation_properties(context);
        properties.insert("newsCategory".into(), json!("power-transmission"));
        properties.insert("market".into(), json!("IESO intertie schedule and flow"));
        properties.insert("intertieZone".into(), json!(zone));
        properties.insert("locationName".into(), json!(location));
        properties.insert("latestFlowMw".into(), json!(latest_flow));
        properties.insert("latestHour".into(), json!(latest_hour));
        properties.insert("scheduledImportMw".into(), json!(scheduled.map(|v| v.0)));
        properties.insert("scheduledExportMw".into(), json!(scheduled.map(|v| v.1)));
        properties.insert("scheduledNetImportMw".into(), json!(scheduled_net));
        properties.insert("signedScheduleFlowDeltaMw".into(), json!(schedule_error));
        properties.insert("operatingDayLowMw".into(), json!(low));
        properties.insert("operatingDayHighMw".into(), json!(high));
        properties.insert("operatingDayMidpointMw".into(), json!(midpoint));
        properties.insert("operatingDayAverageMw".into(), json!(average));
        properties.insert("operatingDayRangePosition".into(), json!(range_position));
        properties.insert("flowReversalCount".into(), json!(reversal_count));
        properties.insert("flowState".into(), json!(state));
        properties.insert("keyLevels".into(),json!([{"type":"flow-low","label":"Operating-day flow low","value":low,"unit":"MW"},{"type":"flow-midpoint","label":"Operating-day flow midpoint","value":midpoint,"unit":"MW"},{"type":"latest-flow","label":"Latest flow","value":latest_flow,"unit":"MW"},{"type":"flow-high","label":"Operating-day flow high","value":high,"unit":"MW"}]));
        properties.insert("marketStructureAnalysis".into(),json!({"alias":"MSA","scope":"IESO five-minute actual intertie flow versus hourly schedule","trendState":state,"supportLevel":low,"resistanceLevel":high,"midpointLevel":midpoint,"rangePosition":range_position,"flowReversalCount":reversal_count,"scheduledNetImportMw":scheduled_net,"interpretation":"Ontario intertie flows reveal regional power arbitrage, scarcity imports/exports, transmission stress, and price convergence or divergence with neighboring markets. Signs are preserved exactly as published by IESO."}));
        properties.insert("timestampMeaning".into(),json!("IESO hour/interval values use fixed Eastern Standard Time (UTC-5) throughout the year and are converted to UTC; flow sign conventions are preserved without reinterpretation."));
        properties.insert("locationType".into(), json!("power-intertie"));
        properties.insert("isEventLocation".into(), json!(false));
        if let Some(keys) = properties
            .get("correlationKeys")
            .and_then(Value::as_array)
            .cloned()
        {
            let mut keys = keys;
            keys.push(json!("energy:ieso-power"));
            keys.push(json!("market:canada-energy"));
            keys.push(json!("theme:power-transmission"));
            keys.push(json!(format!("intertie:{}", slug(&zone))));
            properties.insert("correlationKeys".into(), json!(keys));
        }
        entity.properties = properties;
        entities.push(entity);
    }
    entities
}

fn ieso_intertie_lmp_profile(name: &str) -> (&str, f64, f64) {
    if name == "MB.SEVENSISTERS_MBSK:LMP" {
        ("Manitoba-Saskatchewan interface", 49.0, -101.4)
    } else if name.starts_with("PQ.") {
        ("Quebec interface", 45.5, -73.6)
    } else if name.starts_with("MB.") {
        ("Manitoba interface", 49.9, -97.1)
    } else if name.starts_with("MN.") {
        ("Minnesota interface", 46.8, -92.1)
    } else if name.starts_with("MI.") || name.contains("MISI") {
        ("Michigan interface", 42.7, -84.5)
    } else if name.contains("NYSI") || name.starts_with("NY.") {
        ("New York interface", 43.0, -76.0)
    } else {
        (name, 45.0, -75.0)
    }
}

pub fn parse_ieso_rt_intertie_lmp(
    bytes: &[u8],
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
) -> Vec<GeoEntity> {
    if !valid_coordinates(context.latitude, context.longitude) || limit == 0 {
        return vec![];
    }
    let Ok(document) = roxmltree::Document::parse(std::str::from_utf8(bytes).unwrap_or_default())
    else {
        return vec![];
    };
    let (Some(date), Some(hour)) = (
        document_text(&document, "DeliveryDate"),
        document_text(&document, "DeliveryHour").and_then(|v| v.parse::<u32>().ok()),
    ) else {
        return vec![];
    };
    let mut entities = Vec::new();
    for price_node in document
        .descendants()
        .filter(|n| n.is_element() && n.tag_name().name() == "IntertieLMPrice")
        .take(limit)
    {
        let Some(name) = child_text(price_node, "IntertiePLName") else {
            continue;
        };
        let mut components: HashMap<String, HashMap<u32, f64>> = HashMap::new();
        for component in price_node
            .children()
            .filter(|n| n.is_element() && n.tag_name().name() == "Components")
        {
            let Some(kind) = child_text(component, "LMPComponent") else {
                continue;
            };
            for interval_node in component
                .children()
                .filter(|n| n.is_element() && n.tag_name().name() == "IntervalLMP")
            {
                let (Some(interval), Some(value)) = (
                    child_text(interval_node, "Interval").and_then(|v| v.parse::<u32>().ok()),
                    parse_number(child_text(interval_node, "LMP")),
                ) else {
                    continue;
                };
                components
                    .entry(kind.clone())
                    .or_default()
                    .insert(interval, value);
            }
        }
        let Some(lmps) = components.get("Intertie LMP") else {
            continue;
        };
        let mut rows = lmps
            .iter()
            .filter_map(|(interval, lmp)| {
                ieso_interval_start_timestamp(&date, hour, *interval)
                    .map(|time| (*interval, time, *lmp))
            })
            .collect::<Vec<_>>();
        rows.sort_by_key(|r| r.1);
        let Some((latest_interval, latest_time, latest_lmp)) = rows.last().copied() else {
            continue;
        };
        let empty = HashMap::new();
        let losses = components.get("Energy Loss Price").unwrap_or(&empty);
        let congestions = components.get("Energy Congestion Price").unwrap_or(&empty);
        let external_congestions = components
            .get("External Congestion Price")
            .unwrap_or(&empty);
        let nisl_prices = components
            .get("Net Interchange Scheduling Limit (NISL) Price")
            .unwrap_or(&empty);
        let loss = losses.get(&latest_interval).copied();
        let energy_congestion = congestions.get(&latest_interval).copied();
        let external_congestion = external_congestions.get(&latest_interval).copied();
        let nisl_price = nisl_prices.get(&latest_interval).copied();
        let congestion = energy_congestion
            .zip(external_congestion)
            .map(|(a, b)| a + b)
            .or(energy_congestion)
            .or(external_congestion);
        let values = rows.iter().map(|r| r.2).collect::<Vec<_>>();
        let (low, high, midpoint, average) = ieso_stats(&values);
        let range_position = low
            .zip(high)
            .and_then(|(l, h)| ((h - l) > 0.0).then_some((latest_lmp - l) / (h - l)));
        let state = if congestion.is_some_and(|v| v.abs() >= 5.0) {
            "congested-interface"
        } else if range_position.is_some_and(|v| v >= 0.8) {
            "upper-price-range"
        } else if range_position.is_some_and(|v| v <= 0.2) {
            "lower-price-range"
        } else {
            "mid-range-price"
        };
        let (location, lat, lon) = ieso_intertie_lmp_profile(&name);
        let mut entity = entity_with_context(
            format!("ieso-rt-intertie-lmp-{}", slug(&name)),
            plugin_id,
            context,
            latest_time,
            format!("IESO {name} Real-Time Intertie LMP"),
        );
        entity.latitude = lat;
        entity.longitude = lon;
        let mut properties = shared_correlation_properties(context);
        properties.insert("newsCategory".into(), json!("power-markets"));
        properties.insert("market".into(), json!("IESO real-time intertie energy LMP"));
        properties.insert("pricingLocation".into(), json!(name));
        properties.insert("locationName".into(), json!(location));
        properties.insert("latestLmp".into(), json!(latest_lmp));
        properties.insert("latestLossPrice".into(), json!(loss));
        properties.insert(
            "latestEnergyCongestionPrice".into(),
            json!(energy_congestion),
        );
        properties.insert(
            "latestExternalCongestionPrice".into(),
            json!(external_congestion),
        );
        properties.insert("latestNislPrice".into(), json!(nisl_price));
        properties.insert("latestCongestionPrice".into(), json!(congestion));
        properties.insert("deliveryHour".into(), json!(hour));
        properties.insert("deliveryInterval".into(), json!(latest_interval));
        properties.insert("operatingHourLow".into(), json!(low));
        properties.insert("operatingHourHigh".into(), json!(high));
        properties.insert("operatingHourMidpoint".into(), json!(midpoint));
        properties.insert("operatingHourAverage".into(), json!(average));
        properties.insert("operatingHourRangePosition".into(), json!(range_position));
        properties.insert("priceState".into(), json!(state));
        properties.insert("keyLevels".into(), json!([{"type":"hour-low","label":"Current-hour LMP low","value":low,"unit":"CAD/MWh"},{"type":"hour-midpoint","label":"Current-hour LMP midpoint","value":midpoint,"unit":"CAD/MWh"},{"type":"latest-lmp","label":"Latest intertie LMP","value":latest_lmp,"unit":"CAD/MWh"},{"type":"hour-high","label":"Current-hour LMP high","value":high,"unit":"CAD/MWh"}]));
        properties.insert("marketStructureAnalysis".into(), json!({"alias":"MSA","scope":"IESO five-minute real-time intertie energy prices","trendState":state,"supportLevel":low,"resistanceLevel":high,"midpointLevel":midpoint,"rangePosition":range_position,"congestionPrice":congestion,"lossPrice":loss,"interpretation":"Real-time intertie LMPs expose Ontario power-arbitrage value, congestion rents, scarcity pricing, and price convergence or divergence with neighboring markets."}));
        properties.insert("timestampMeaning".into(), json!("IESO delivery hour/interval values use fixed Eastern Standard Time (UTC-5) throughout the year and are converted to UTC. Empty future intervals are ignored."));
        properties.insert("locationType".into(), json!("power-intertie-price"));
        properties.insert("isEventLocation".into(), json!(false));
        if let Some(keys) = properties
            .get("correlationKeys")
            .and_then(Value::as_array)
            .cloned()
        {
            let mut keys = keys;
            keys.push(json!("energy:ieso-power"));
            keys.push(json!("market:canada-energy"));
            keys.push(json!("theme:power-transmission"));
            keys.push(json!(format!("intertie:{}", slug(&name))));
            properties.insert("correlationKeys".into(), json!(keys));
        }
        entity.properties = properties;
        entities.push(entity);
    }
    entities
}

fn fixed_est_naive_timestamp(naive: chrono::NaiveDateTime) -> Option<DateTime<Utc>> {
    let eastern_standard = FixedOffset::west_opt(5 * 60 * 60)?;
    Some(
        eastern_standard
            .from_local_datetime(&naive)
            .single()?
            .with_timezone(&Utc),
    )
}

fn ieso_forecast_zone_profile(zone: &str) -> (&str, f64, f64) {
    match zone {
        "BRUCE" => ("Bruce", 44.317, -81.600),
        "EAST" => ("Eastern Ontario", 44.231, -76.486),
        "ESSA" => ("Essa / Barrie", 44.389, -79.690),
        "NIAGARA" => ("Niagara", 43.089, -79.084),
        "NORTHEAST" => ("Northeastern Ontario", 46.490, -80.990),
        "NORTHWEST" => ("Northwestern Ontario", 48.380, -89.250),
        "OTTAWA" => ("Ottawa", 45.421, -75.697),
        "SOUTHWEST" => ("Southwestern Ontario", 42.984, -81.246),
        "TORONTO" => ("Toronto", 43.653, -79.383),
        "WEST" => ("Western Ontario", 43.451, -80.492),
        _ => ("Ontario", 43.653, -79.383),
    }
}

pub fn parse_ieso_variable_generation_forecast(
    bytes: &[u8],
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
) -> Vec<GeoEntity> {
    if !valid_coordinates(context.latitude, context.longitude) || limit == 0 {
        return vec![];
    }
    let Ok(document) = roxmltree::Document::parse(std::str::from_utf8(bytes).unwrap_or_default())
    else {
        return vec![];
    };
    let issue_time = document_text(&document, "ForecastTimeStamp")
        .and_then(|value| chrono::NaiveDateTime::parse_from_str(&value, "%Y-%m-%dT%H:%M:%S").ok())
        .and_then(fixed_est_naive_timestamp);
    let mut groups: HashMap<(String, String, String), Vec<(DateTime<Utc>, f64)>> = HashMap::new();
    for organization in document
        .descendants()
        .filter(|n| n.is_element() && n.tag_name().name() == "OrganizationData")
    {
        let organization_type =
            child_text(organization, "OrganizationType").unwrap_or_else(|| "UNKNOWN".into());
        for fuel_node in organization
            .children()
            .filter(|n| n.is_element() && n.tag_name().name() == "FuelData")
        {
            let Some(fuel) = child_text(fuel_node, "FuelType") else {
                continue;
            };
            for resource in fuel_node
                .children()
                .filter(|n| n.is_element() && n.tag_name().name() == "ResourceData")
            {
                let Some(zone) = child_text(resource, "ZoneName") else {
                    continue;
                };
                for energy in resource
                    .children()
                    .filter(|n| n.is_element() && n.tag_name().name() == "EnergyForecast")
                {
                    let Some(date) = child_text(energy, "ForecastDate") else {
                        continue;
                    };
                    for interval in energy
                        .children()
                        .filter(|n| n.is_element() && n.tag_name().name() == "ForecastInterval")
                    {
                        let (Some(hour), Some(output)) = (
                            child_text(interval, "ForecastHour")
                                .and_then(|v| v.parse::<u32>().ok()),
                            parse_number(child_text(interval, "MWOutput")),
                        ) else {
                            continue;
                        };
                        let Some(timestamp) = ieso_hour_timestamp(&date, hour) else {
                            continue;
                        };
                        groups
                            .entry((organization_type.clone(), fuel.clone(), zone.clone()))
                            .or_default()
                            .push((timestamp, output));
                    }
                }
            }
        }
    }
    let mut groups = groups.into_iter().collect::<Vec<_>>();
    groups.sort_by_key(|(key, _)| {
        (
            if key.2 == "OntarioTotal" { 0 } else { 1 },
            key.0.clone(),
            key.1.clone(),
            key.2.clone(),
        )
    });
    let mut entities = Vec::new();
    for ((organization_type, fuel, zone), mut observations) in groups {
        observations.sort_by_key(|row| row.0);
        observations.dedup_by_key(|row| row.0);
        if observations.is_empty() {
            continue;
        }
        let values = observations.iter().map(|row| row.1).collect::<Vec<_>>();
        let (low, high, midpoint, average) = ieso_stats(&values);
        let Some((peak_time, peak_output)) = observations
            .iter()
            .max_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
            .copied()
        else {
            continue;
        };
        let Some((trough_time, trough_output)) = observations
            .iter()
            .min_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
            .copied()
        else {
            continue;
        };
        let next_hour =
            issue_time.and_then(|issue| observations.iter().find(|row| row.0 >= issue).copied());
        let energy_window_start = next_hour
            .map(|row| row.0)
            .or_else(|| observations.first().map(|row| row.0));
        let next_24h_energy = energy_window_start.map(|start| {
            let cutoff = start + chrono::Duration::hours(24);
            observations
                .iter()
                .filter(|row| row.0 >= start && row.0 < cutoff)
                .map(|row| row.1)
                .sum::<f64>()
        });
        let max_hourly_ramp = observations
            .windows(2)
            .filter(|pair| pair[1].0 - pair[0].0 == chrono::Duration::hours(1))
            .map(|pair| pair[1].1 - pair[0].1)
            .reduce(|a, b| if a.abs() >= b.abs() { a } else { b });
        let range_position = low.zip(high).and_then(|(l, h)| {
            ((h - l) > 0.0)
                .then_some(
                    next_hour
                        .map(|row| row.1)
                        .unwrap_or(peak_output)
                        .max(l)
                        .min(h)
                        - l,
                )
                .map(|v| v / (h - l))
        });
        let state = if max_hourly_ramp.is_some_and(|ramp| ramp.abs() >= 100.0) {
            "steep-renewable-ramp"
        } else if peak_output <= 0.0 {
            "no-forecast-output"
        } else if range_position.is_some_and(|position| position >= 0.8) {
            "high-renewable-output"
        } else {
            "normal-renewable-output"
        };
        let (location, mut lat, mut lon) = ieso_forecast_zone_profile(&zone);
        if zone == "OntarioTotal" {
            lat = context.latitude;
            lon = context.longitude;
        }
        let timestamp = peak_time;
        let mut entity = entity_with_context(
            format!(
                "ieso-vg-forecast-{}-{}-{}",
                slug(&organization_type),
                slug(&fuel),
                slug(&zone)
            ),
            plugin_id,
            context,
            timestamp,
            format!("IESO {zone} {fuel} Forecast"),
        );
        entity.latitude = lat;
        entity.longitude = lon;
        let mut properties = shared_correlation_properties(context);
        properties.insert("newsCategory".into(), json!("power-generation"));
        properties.insert("market".into(), json!("IESO variable generation forecast"));
        properties.insert("organizationType".into(), json!(organization_type));
        properties.insert("fuelType".into(), json!(fuel));
        properties.insert("zoneName".into(), json!(zone));
        properties.insert("locationName".into(), json!(location));
        properties.insert(
            "forecastIssueTime".into(),
            json!(issue_time.map(|time| time.to_rfc3339())),
        );
        properties.insert(
            "nextHourForecastMw".into(),
            json!(next_hour.map(|row| row.1)),
        );
        properties.insert(
            "nextHourTimestamp".into(),
            json!(next_hour.map(|row| row.0.to_rfc3339())),
        );
        properties.insert("forecastLowMw".into(), json!(low));
        properties.insert("forecastHighMw".into(), json!(high));
        properties.insert("forecastMidpointMw".into(), json!(midpoint));
        properties.insert("forecastAverageMw".into(), json!(average));
        properties.insert("peakForecastMw".into(), json!(peak_output));
        properties.insert("peakForecastTime".into(), json!(peak_time.to_rfc3339()));
        properties.insert("troughForecastMw".into(), json!(trough_output));
        properties.insert("troughForecastTime".into(), json!(trough_time.to_rfc3339()));
        properties.insert("next24hEnergyMwh".into(), json!(next_24h_energy));
        properties.insert("maxHourlyRampMw".into(), json!(max_hourly_ramp));
        properties.insert("forecastRangePosition".into(), json!(range_position));
        properties.insert("forecastHours".into(), json!(observations.len()));
        properties.insert("forecastState".into(), json!(state));
        properties.insert("keyLevels".into(), json!([
            {"type":"forecast-low","label":"Forecast output low","value":low,"unit":"MW"},
            {"type":"forecast-midpoint","label":"Forecast output midpoint","value":midpoint,"unit":"MW"},
            {"type":"next-hour","label":"Next-hour forecast","value":next_hour.map(|row| row.1),"unit":"MW"},
            {"type":"forecast-high","label":"Peak forecast output","value":high,"unit":"MW"}
        ]));
        properties.insert("marketStructureAnalysis".into(), json!({
            "alias":"MSA",
            "scope":"IESO hourly variable-generation forecast by organization type, fuel, and zone",
            "trendState":state,
            "supportLevel":low,
            "resistanceLevel":high,
            "midpointLevel":midpoint,
            "rangePosition":range_position,
            "peakForecastMw":peak_output,
            "peakForecastTime":peak_time.to_rfc3339(),
            "maxHourlyRampMw":max_hourly_ramp,
            "next24hEnergyMwh":next_24h_energy,
            "interpretation":"Ontario wind and solar forecasts frame power-price pressure, natural-gas burn, ramping scarcity, intertie value, and renewable congestion risk. Market-participant and embedded forecasts are separated because they enter market visibility differently."
        }));
        properties.insert("timestampMeaning".into(), json!("Entity timestamp is the peak forecast hour. Forecast hours use fixed Eastern Standard Time (UTC-5); forecastIssueTime is the report issue time."));
        properties.insert("locationType".into(), json!("power-renewable-forecast"));
        properties.insert("isEventLocation".into(), json!(false));
        if let Some(keys) = properties
            .get("correlationKeys")
            .and_then(Value::as_array)
            .cloned()
        {
            let mut keys = keys;
            keys.push(json!("energy:ieso-power"));
            keys.push(json!("market:canada-energy"));
            keys.push(json!("theme:renewable-generation"));
            keys.push(json!(format!("fuel:{}", slug(&fuel))));
            keys.push(json!(format!("zone:{}", slug(&zone))));
            properties.insert("correlationKeys".into(), json!(keys));
        }
        entity.properties = properties;
        entities.push(entity);
        if entities.len() >= limit {
            break;
        }
    }
    entities
}

fn child_node<'a, 'input>(
    node: roxmltree::Node<'a, 'input>,
    name: &str,
) -> Option<roxmltree::Node<'a, 'input>> {
    node.children()
        .find(|child| child.is_element() && child.tag_name().name() == name)
}

fn hourly_section_values(
    section: Option<roxmltree::Node<'_, '_>>,
    item_name: &str,
    value_names: &[&str],
) -> HashMap<u32, f64> {
    let mut values = HashMap::new();
    let Some(section) = section else {
        return values;
    };
    for item in section
        .children()
        .filter(|node| node.is_element() && node.tag_name().name() == item_name)
    {
        let Some(hour) =
            child_text(item, "DeliveryHour").and_then(|value| value.parse::<u32>().ok())
        else {
            continue;
        };
        let value = value_names
            .iter()
            .find_map(|name| parse_number(child_text(item, name)));
        if let Some(value) = value {
            values.insert(hour, value);
        }
    }
    values
}

fn aligned_hourly_stats(
    values: &HashMap<u32, f64>,
) -> (Option<f64>, Option<f64>, Option<f64>, Option<f64>) {
    ieso_stats(&values.values().copied().collect::<Vec<_>>())
}

fn ieso_fuel_adequacy_profile(fuel: &str) -> (&'static str, f64, f64) {
    match fuel {
        "Nuclear" => ("Bruce nuclear region", 44.317, -81.600),
        "Gas" => ("Greater Toronto gas fleet", 43.653, -79.383),
        "Hydro" => ("Niagara hydroelectric region", 43.089, -79.084),
        "Wind" => ("Southwestern Ontario wind fleet", 42.700, -81.200),
        "Solar" => ("Southwestern Ontario solar fleet", 42.400, -82.000),
        "Biofuel" => ("Southern Ontario biofuel resources", 42.984, -81.246),
        "Storage" => ("Ontario storage fleet", 43.653, -79.383),
        _ => ("Ontario", 43.653, -79.383),
    }
}

pub fn parse_ieso_adequacy(
    bytes: &[u8],
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
) -> Vec<GeoEntity> {
    if !valid_coordinates(context.latitude, context.longitude) || limit == 0 {
        return vec![];
    }
    let Ok(document) = roxmltree::Document::parse(std::str::from_utf8(bytes).unwrap_or_default())
    else {
        return vec![];
    };
    let Some(delivery_date) = document_text(&document, "DeliveryDate") else {
        return vec![];
    };
    let report_created_at = document_text(&document, "CreatedAt")
        .and_then(|value| chrono::NaiveDateTime::parse_from_str(&value, "%Y-%m-%dT%H:%M:%S").ok())
        .and_then(fixed_est_naive_timestamp);
    let Some(doc_body) = document
        .descendants()
        .find(|node| node.is_element() && node.tag_name().name() == "DocBody")
    else {
        return vec![];
    };
    let supply = child_node(doc_body, "ForecastSupply");
    let demand = child_node(doc_body, "ForecastDemand");
    let capacity = hourly_section_values(
        supply.and_then(|node| child_node(node, "Capacities")),
        "Capacity",
        &["EnergyMW"],
    );
    let total_supply = hourly_section_values(
        supply.and_then(|node| child_node(node, "TotalSupplies")),
        "Supply",
        &["EnergyMW"],
    );
    let ontario_demand = demand.and_then(|node| child_node(node, "OntarioDemand"));
    let forecast_demand = hourly_section_values(
        ontario_demand.and_then(|node| child_node(node, "ForecastOntDemand")),
        "Demand",
        &["EnergyMW"],
    );
    let requirements = hourly_section_values(
        demand.and_then(|node| child_node(node, "TotalRequirements")),
        "Requirement",
        &["EnergyMW"],
    );
    let excess_capacity_reported = hourly_section_values(
        demand.and_then(|node| child_node(node, "ExcessCapacities")),
        "Capacity",
        &["EnergyMW"],
    );
    let excess_energy_reported = hourly_section_values(
        demand.and_then(|node| child_node(node, "ExcessEnergies")),
        "Energy",
        &["EnergyMWhr", "EnergyMW"],
    );
    let reserve_holdback = demand.and_then(|node| child_node(node, "GenerationReserveHoldback"));
    let total_reserve = hourly_section_values(
        reserve_holdback.and_then(|node| child_node(node, "TotalORReserve")),
        "ORReserve",
        &["EnergyMW"],
    );
    let ten_minute_reserve = hourly_section_values(
        reserve_holdback.and_then(|node| child_node(node, "Min10MinOR")),
        "Min10OR",
        &["EnergyMW"],
    );
    let spinning_reserve = hourly_section_values(
        reserve_holdback.and_then(|node| child_node(node, "Min10MinSpinOR")),
        "Min10SpinOR",
        &["EnergyMW"],
    );
    let uncertainty = hourly_section_values(
        reserve_holdback.and_then(|node| child_node(node, "LoadForecastUncertainties")),
        "Uncertainty",
        &["EnergyMW"],
    );

    let mut rows = Vec::new();
    for hour in 1..=24u32 {
        let Some(requirement) = requirements.get(&hour).copied() else {
            continue;
        };
        let demand_mw = forecast_demand.get(&hour).copied();
        let supply_mw = total_supply.get(&hour).copied();
        let excess_capacity = excess_capacity_reported
            .get(&hour)
            .copied()
            .or_else(|| supply_mw.map(|supply| supply - requirement));
        let excess_energy = excess_energy_reported.get(&hour).copied();
        let Some(timestamp) = ieso_hour_timestamp(&delivery_date, hour) else {
            continue;
        };
        rows.push((
            hour,
            timestamp,
            requirement,
            demand_mw,
            supply_mw,
            excess_capacity,
            excess_energy,
        ));
    }
    if rows.is_empty() {
        return vec![];
    }
    let demand_values = forecast_demand.values().copied().collect::<Vec<_>>();
    let (demand_low, demand_high, demand_midpoint, demand_average) = ieso_stats(&demand_values);
    let (supply_low, supply_high, _, _) = aligned_hourly_stats(&total_supply);
    let (requirement_low, requirement_high, _, _) = aligned_hourly_stats(&requirements);
    let tightest = rows
        .iter()
        .filter_map(|row| row.5.map(|excess| (row, excess)))
        .min_by(|(_, left), (_, right)| left.total_cmp(right));
    let peak_demand = rows
        .iter()
        .filter_map(|row| row.3.map(|demand| (row, demand)))
        .max_by(|(_, left), (_, right)| left.total_cmp(right));
    let Some((tightest_row, min_excess_capacity)) = tightest else {
        return vec![];
    };
    let reserve_margin_pct =
        (tightest_row.2 != 0.0).then_some(min_excess_capacity / tightest_row.2 * 100.0);
    let shortfall_hours = rows
        .iter()
        .filter(|row| row.5.is_some_and(|excess| excess < 0.0))
        .count();
    let max_demand_ramp = rows
        .windows(2)
        .filter(|pair| pair[1].0 == pair[0].0 + 1)
        .filter_map(|pair| {
            pair[0]
                .3
                .zip(pair[1].3)
                .map(|(before, after)| after - before)
        })
        .reduce(|a, b| if a.abs() >= b.abs() { a } else { b });
    let adequacy_state = if shortfall_hours > 0 {
        "capacity-shortfall"
    } else if min_excess_capacity < 1500.0 {
        "critical-capacity-cushion"
    } else if min_excess_capacity < 4000.0 {
        "tight-capacity-cushion"
    } else if min_excess_capacity > 8000.0 {
        "ample-capacity-cushion"
    } else {
        "normal-capacity-cushion"
    };
    let timestamp = tightest_row.1;
    let mut system = entity_with_context(
        "ieso-adequacy".to_owned(),
        plugin_id,
        context,
        timestamp,
        "IESO Ontario Supply Adequacy".to_owned(),
    );
    let mut properties = shared_correlation_properties(context);
    properties.insert("newsCategory".into(), json!("power-markets"));
    properties.insert("market".into(), json!("IESO supply adequacy"));
    properties.insert("deliveryDate".into(), json!(delivery_date));
    properties.insert(
        "reportCreatedAt".into(),
        json!(report_created_at.map(|time| time.to_rfc3339())),
    );
    properties.insert("adequacyState".into(), json!(adequacy_state));
    properties.insert("minimumExcessCapacityMw".into(), json!(min_excess_capacity));
    properties.insert("minimumExcessCapacityHour".into(), json!(tightest_row.0));
    properties.insert(
        "minimumExcessCapacityTime".into(),
        json!(timestamp.to_rfc3339()),
    );
    properties.insert("minimumReserveMarginPct".into(), json!(reserve_margin_pct));
    properties.insert("shortfallHours".into(), json!(shortfall_hours));
    properties.insert("minimumExcessEnergyMwh".into(), json!(tightest_row.6));
    properties.insert("tightestHourRequirementMw".into(), json!(tightest_row.2));
    properties.insert("tightestHourForecastDemandMw".into(), json!(tightest_row.3));
    properties.insert("tightestHourSupplyMw".into(), json!(tightest_row.4));
    properties.insert(
        "tightestHourReserveRequirementMw".into(),
        json!(total_reserve.get(&tightest_row.0).copied()),
    );
    properties.insert(
        "tightestHourTenMinuteReserveMw".into(),
        json!(ten_minute_reserve.get(&tightest_row.0).copied()),
    );
    properties.insert(
        "tightestHourSpinningReserveMw".into(),
        json!(spinning_reserve.get(&tightest_row.0).copied()),
    );
    properties.insert(
        "tightestHourLoadForecastUncertaintyMw".into(),
        json!(uncertainty.get(&tightest_row.0).copied()),
    );
    properties.insert("forecastDemandLowMw".into(), json!(demand_low));
    properties.insert("forecastDemandHighMw".into(), json!(demand_high));
    properties.insert("forecastDemandMidpointMw".into(), json!(demand_midpoint));
    properties.insert("forecastDemandAverageMw".into(), json!(demand_average));
    properties.insert(
        "peakDemandMw".into(),
        json!(peak_demand.map(|(_, demand)| demand)),
    );
    properties.insert(
        "peakDemandTime".into(),
        json!(peak_demand.map(|(row, _)| row.1.to_rfc3339())),
    );
    properties.insert("maxDemandRampMw".into(), json!(max_demand_ramp));
    properties.insert("supplyLowMw".into(), json!(supply_low));
    properties.insert("supplyHighMw".into(), json!(supply_high));
    properties.insert("requirementLowMw".into(), json!(requirement_low));
    properties.insert("requirementHighMw".into(), json!(requirement_high));
    properties.insert(
        "installedCapacityLowMw".into(),
        json!(capacity.values().copied().reduce(f64::min)),
    );
    properties.insert(
        "installedCapacityHighMw".into(),
        json!(capacity.values().copied().reduce(f64::max)),
    );
    properties.insert("keyLevels".into(), json!([{"type":"demand-low","label":"Forecast demand low","value":demand_low,"unit":"MW"},{"type":"demand-midpoint","label":"Forecast demand midpoint","value":demand_midpoint,"unit":"MW"},{"type":"minimum-capacity-cushion","label":"Minimum excess capacity","value":min_excess_capacity,"unit":"MW"},{"type":"demand-high","label":"Forecast demand high","value":demand_high,"unit":"MW"}]));
    properties.insert("marketStructureAnalysis".into(), json!({"alias":"MSA","scope":"IESO hourly supply adequacy","trendState":adequacy_state,"supportLevel":demand_low,"resistanceLevel":demand_high,"midpointLevel":demand_midpoint,"capacityCushionMw":min_excess_capacity,"reserveMarginPct":reserve_margin_pct,"interpretation":"Ontario adequacy shows scarcity risk before real-time power prices react. Falling excess capacity, negative cushions, or tight evening ramps can precede power-price volatility, gas burn, and intertie arbitrage."}));
    properties.insert("timestampMeaning".into(), json!("Entity time is the forecast delivery hour with the smallest excess-capacity cushion. IESO adequacy hours use fixed Eastern Standard Time (UTC-5) throughout the year and are converted to UTC."));
    properties.insert("locationType".into(), json!("power-system-adequacy"));
    properties.insert("isEventLocation".into(), json!(false));
    if let Some(keys) = properties
        .get("correlationKeys")
        .and_then(Value::as_array)
        .cloned()
    {
        let mut keys = keys;
        keys.push(json!("energy:ieso-power"));
        keys.push(json!("energy:ieso-renewables"));
        keys.push(json!("market:canada-energy"));
        keys.push(json!("theme:power-scarcity"));
        properties.insert("correlationKeys".into(), json!(keys));
    }
    system.properties = properties;
    let mut entities = vec![system];

    if let Some(resources) = supply.and_then(|node| child_node(node, "InternalResources")) {
        let mut resource_nodes = resources
            .children()
            .filter(|node| node.is_element() && node.tag_name().name() == "InternalResource")
            .collect::<Vec<_>>();
        resource_nodes.sort_by_key(|node| child_text(*node, "FuelType").unwrap_or_default());
        for resource in resource_nodes {
            if entities.len() >= limit {
                break;
            }
            let Some(fuel) = child_text(resource, "FuelType") else {
                continue;
            };
            let capacities = hourly_section_values(
                child_node(resource, "Capacities"),
                "Capacity",
                &["EnergyMW"],
            );
            let outages =
                hourly_section_values(child_node(resource, "Outages"), "Outage", &["EnergyMW"]);
            let offers = hourly_section_values(
                child_node(resource, "Offers"),
                "Offer",
                &["EnergyMW", "EnergyMWhr"],
            );
            let schedules = hourly_section_values(
                child_node(resource, "Schedules"),
                "Schedule",
                &["EnergyMW", "EnergyMWhr"],
            );
            let forecasts = hourly_section_values(
                child_node(resource, "Forecasts"),
                "Forecast",
                &["EnergyMW", "EnergyMWhr"],
            );
            let forecast_energies = hourly_section_values(
                child_node(resource, "ForecastEnergies"),
                "ForecastEnergy",
                &["EnergyMWhr", "EnergyMW"],
            );
            let offer_forecasts = hourly_section_values(
                child_node(resource, "OfferForecasts"),
                "OfferForecast",
                &["EnergyMW", "EnergyMWhr"],
            );
            if capacities.is_empty() && outages.is_empty() {
                continue;
            }
            let (capacity_low, capacity_high, _, _) = aligned_hourly_stats(&capacities);
            let (outage_low, outage_high, _, _) = aligned_hourly_stats(&outages);
            let outage_ratio = capacity_high
                .zip(outage_high)
                .and_then(|(capacity, outage)| (capacity != 0.0).then_some(outage / capacity));
            let worst_hour = outages
                .iter()
                .max_by(|(_, left), (_, right)| left.total_cmp(right))
                .map(|(hour, _)| *hour)
                .unwrap_or(tightest_row.0);
            let available_capacity_low = capacities
                .iter()
                .filter_map(|(hour, capacity)| outages.get(hour).map(|outage| capacity - outage))
                .reduce(f64::min);
            let fuel_state = if outage_ratio.is_some_and(|ratio| ratio >= 0.5) {
                "outage-heavy-resource"
            } else if outage_ratio.is_some_and(|ratio| ratio >= 0.2) {
                "elevated-resource-outages"
            } else if available_capacity_low.is_some_and(|available| available <= 0.0) {
                "fully-unavailable-resource"
            } else {
                "normal-resource-adequacy"
            };
            let timestamp =
                ieso_hour_timestamp(&delivery_date, worst_hour).unwrap_or(tightest_row.1);
            let (location, lat, lon) = ieso_fuel_adequacy_profile(&fuel);
            let mut entity = entity_with_context(
                format!("ieso-adequacy-{}", slug(&fuel)),
                plugin_id,
                context,
                timestamp,
                format!("IESO {fuel} Adequacy"),
            );
            entity.latitude = lat;
            entity.longitude = lon;
            let mut properties = shared_correlation_properties(context);
            properties.insert("newsCategory".into(), json!("power-generation"));
            properties.insert("market".into(), json!("IESO fuel supply adequacy"));
            properties.insert("fuelType".into(), json!(fuel));
            properties.insert("deliveryDate".into(), json!(delivery_date));
            properties.insert("adequacyState".into(), json!(fuel_state));
            properties.insert("capacityLowMw".into(), json!(capacity_low));
            properties.insert("capacityHighMw".into(), json!(capacity_high));
            properties.insert("outageLowMw".into(), json!(outage_low));
            properties.insert("outageHighMw".into(), json!(outage_high));
            properties.insert("outageRatio".into(), json!(outage_ratio));
            properties.insert(
                "availableCapacityLowMw".into(),
                json!(available_capacity_low),
            );
            properties.insert(
                "offeredLowMw".into(),
                json!(offers.values().copied().reduce(f64::min)),
            );
            properties.insert(
                "offeredHighMw".into(),
                json!(offers.values().copied().reduce(f64::max)),
            );
            properties.insert(
                "scheduledLowMw".into(),
                json!(schedules.values().copied().reduce(f64::min)),
            );
            properties.insert(
                "scheduledHighMw".into(),
                json!(schedules.values().copied().reduce(f64::max)),
            );
            properties.insert(
                "forecastLowMw".into(),
                json!(forecasts.values().copied().reduce(f64::min)),
            );
            properties.insert(
                "forecastHighMw".into(),
                json!(forecasts.values().copied().reduce(f64::max)),
            );
            properties.insert(
                "forecastEnergyLowMwh".into(),
                json!(forecast_energies.values().copied().reduce(f64::min)),
            );
            properties.insert(
                "forecastEnergyHighMwh".into(),
                json!(forecast_energies.values().copied().reduce(f64::max)),
            );
            properties.insert(
                "offerForecastLowMw".into(),
                json!(offer_forecasts.values().copied().reduce(f64::min)),
            );
            properties.insert(
                "offerForecastHighMw".into(),
                json!(offer_forecasts.values().copied().reduce(f64::max)),
            );
            properties.insert("locationName".into(), json!(location));
            properties.insert("timestampMeaning".into(), json!("Entity time is the delivery hour with the largest reported fuel outage, or the system-tightest hour when no outage series is available."));
            properties.insert("locationType".into(), json!("power-fuel-adequacy"));
            properties.insert("isEventLocation".into(), json!(false));
            if let Some(keys) = properties
                .get("correlationKeys")
                .and_then(Value::as_array)
                .cloned()
            {
                let mut keys = keys;
                keys.push(json!("energy:ieso-power"));
                keys.push(json!("market:canada-energy"));
                keys.push(json!("theme:power-scarcity"));
                keys.push(json!(format!("fuel:{}", slug(&fuel))));
                properties.insert("correlationKeys".into(), json!(keys));
            }
            entity.properties = properties;
            entities.push(entity);
        }
    }
    entities.truncate(limit);
    entities
}

fn price_shape_state(low: Option<f64>, high: Option<f64>, max_ramp: Option<f64>) -> &'static str {
    if low.is_some_and(|price| price < 0.0) {
        "negative-dayahead-price"
    } else if max_ramp.is_some_and(|ramp| ramp.abs() >= 30.0) {
        "steep-dayahead-ramp"
    } else if high.is_some_and(|price| price >= 100.0) {
        "elevated-dayahead-price"
    } else {
        "normal-dayahead-price"
    }
}

pub fn parse_ieso_da_zonal_price(
    bytes: &[u8],
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
) -> Vec<GeoEntity> {
    if !valid_coordinates(context.latitude, context.longitude) || limit == 0 {
        return vec![];
    }
    let Ok(document) = roxmltree::Document::parse(std::str::from_utf8(bytes).unwrap_or_default())
    else {
        return vec![];
    };
    let Some(delivery_date) = document_text(&document, "DeliveryDate") else {
        return vec![];
    };
    let mut rows = Vec::new();
    for node in document
        .descendants()
        .filter(|node| node.is_element() && node.tag_name().name() == "HourlyPriceComponents")
    {
        let (Some(hour), Some(price)) = (
            child_text(node, "PricingHour").and_then(|value| value.parse::<u32>().ok()),
            parse_number(child_text(node, "ZonalPrice")),
        ) else {
            continue;
        };
        let Some(timestamp) = ieso_hour_timestamp(&delivery_date, hour) else {
            continue;
        };
        rows.push((
            hour,
            timestamp,
            price,
            parse_number(child_text(node, "LossPriceCapped")),
            parse_number(child_text(node, "CongestionPriceCapped")),
        ));
    }
    rows.sort_by_key(|row| row.0);
    rows.dedup_by_key(|row| row.0);
    if rows.is_empty() {
        return vec![];
    }
    let values = rows.iter().map(|row| row.2).collect::<Vec<_>>();
    let (low, high, midpoint, average) = ieso_stats(&values);
    let peak = rows.iter().max_by(|a, b| a.2.total_cmp(&b.2)).copied();
    let trough = rows.iter().min_by(|a, b| a.2.total_cmp(&b.2)).cloned();
    let Some(peak) = peak else { return vec![] };
    let max_hourly_ramp = rows
        .windows(2)
        .filter(|pair| pair[1].0 == pair[0].0 + 1)
        .map(|pair| pair[1].2 - pair[0].2)
        .reduce(|a, b| if a.abs() >= b.abs() { a } else { b });
    let state = price_shape_state(low, high, max_hourly_ramp);
    let mut entity = entity_with_context(
        "ieso-da-zonal-price".to_owned(),
        plugin_id,
        context,
        peak.1,
        "IESO Day-Ahead Ontario Power Price".to_owned(),
    );
    let mut properties = shared_correlation_properties(context);
    properties.insert("newsCategory".into(), json!("power-markets"));
    properties.insert(
        "market".into(),
        json!("IESO day-ahead Ontario zonal energy price"),
    );
    properties.insert("deliveryDate".into(), json!(delivery_date));
    properties.insert("priceState".into(), json!(state));
    properties.insert("dayAheadLowPrice".into(), json!(low));
    properties.insert("dayAheadHighPrice".into(), json!(high));
    properties.insert("dayAheadMidpointPrice".into(), json!(midpoint));
    properties.insert("dayAheadAveragePrice".into(), json!(average));
    properties.insert("peakPrice".into(), json!(peak.2));
    properties.insert("peakPriceHour".into(), json!(peak.0));
    properties.insert("peakPriceTime".into(), json!(peak.1.to_rfc3339()));
    properties.insert(
        "troughPrice".into(),
        json!(trough.as_ref().map(|row| row.2)),
    );
    properties.insert(
        "troughPriceTime".into(),
        json!(trough.as_ref().map(|row| row.1.to_rfc3339())),
    );
    properties.insert("peakLossPrice".into(), json!(peak.3));
    properties.insert("peakCongestionPrice".into(), json!(peak.4));
    properties.insert("maxHourlyPriceRamp".into(), json!(max_hourly_ramp));
    properties.insert("keyLevels".into(), json!([{"type":"day-low","label":"Day-ahead price low","value":low,"unit":"CAD/MWh"},{"type":"day-midpoint","label":"Day-ahead price midpoint","value":midpoint,"unit":"CAD/MWh"},{"type":"peak-price","label":"Day-ahead peak price","value":peak.2,"unit":"CAD/MWh"},{"type":"day-high","label":"Day-ahead price high","value":high,"unit":"CAD/MWh"}]));
    properties.insert("marketStructureAnalysis".into(), json!({"alias":"MSA","scope":"IESO hourly day-ahead Ontario power prices","trendState":state,"supportLevel":low,"resistanceLevel":high,"midpointLevel":midpoint,"peakPriceTime":peak.1.to_rfc3339(),"maxHourlyRamp":max_hourly_ramp,"interpretation":"Day-ahead Ontario power prices expose expected scarcity, congestion, ramping risk, and gas/power dispatch incentives before real-time trading."}));
    properties.insert("timestampMeaning".into(), json!("Entity time is the delivery hour with the highest day-ahead zonal price. IESO report hours use fixed Eastern Standard Time (UTC-5) throughout the year and are converted to UTC."));
    properties.insert("locationType".into(), json!("power-market-price"));
    properties.insert("isEventLocation".into(), json!(false));
    if let Some(keys) = properties
        .get("correlationKeys")
        .and_then(Value::as_array)
        .cloned()
    {
        let mut keys = keys;
        keys.push(json!("energy:ieso-power"));
        keys.push(json!("market:canada-energy"));
        keys.push(json!("theme:power-scarcity"));
        keys.push(json!("fuel:natural-gas"));
        properties.insert("correlationKeys".into(), json!(keys));
    }
    entity.properties = properties;
    vec![entity]
}

pub fn parse_ieso_da_intertie_lmp(
    bytes: &[u8],
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
) -> Vec<GeoEntity> {
    if !valid_coordinates(context.latitude, context.longitude) || limit == 0 {
        return vec![];
    }
    let Ok(document) = roxmltree::Document::parse(std::str::from_utf8(bytes).unwrap_or_default())
    else {
        return vec![];
    };
    let Some(delivery_date) = document_text(&document, "DeliveryDate") else {
        return vec![];
    };
    let mut entities = Vec::new();
    for price_node in document
        .descendants()
        .filter(|node| node.is_element() && node.tag_name().name() == "IntertieLMPrice")
    {
        if entities.len() >= limit {
            break;
        }
        let Some(name) = child_text(price_node, "IntertiePLName") else {
            continue;
        };
        let mut components: HashMap<String, HashMap<u32, (f64, Option<String>)>> = HashMap::new();
        for component in price_node
            .children()
            .filter(|node| node.is_element() && node.tag_name().name() == "Components")
        {
            let Some(kind) = child_text(component, "LMPComponent") else {
                continue;
            };
            for hour_node in component
                .children()
                .filter(|node| node.is_element() && node.tag_name().name() == "HourlyLMP")
            {
                let (Some(hour), Some(value)) = (
                    child_text(hour_node, "DeliveryHour")
                        .and_then(|value| value.parse::<u32>().ok()),
                    parse_number(child_text(hour_node, "LMP")),
                ) else {
                    continue;
                };
                components
                    .entry(kind.clone())
                    .or_default()
                    .insert(hour, (value, child_text(hour_node, "Flag")));
            }
        }
        let Some(lmps) = components.get("Intertie LMP") else {
            continue;
        };
        let mut rows = lmps
            .iter()
            .filter_map(|(hour, (price, flag))| {
                ieso_hour_timestamp(&delivery_date, *hour)
                    .map(|time| (*hour, time, *price, flag.clone()))
            })
            .collect::<Vec<_>>();
        rows.sort_by_key(|row| row.0);
        if rows.is_empty() {
            continue;
        }
        let values = rows.iter().map(|row| row.2).collect::<Vec<_>>();
        let (low, high, midpoint, average) = ieso_stats(&values);
        let Some(peak) = rows.iter().max_by(|a, b| a.2.total_cmp(&b.2)).cloned() else {
            continue;
        };
        let trough = rows.iter().min_by(|a, b| a.2.total_cmp(&b.2)).cloned();
        let max_hourly_ramp = rows
            .windows(2)
            .filter(|pair| pair[1].0 == pair[0].0 + 1)
            .map(|pair| pair[1].2 - pair[0].2)
            .reduce(|a, b| if a.abs() >= b.abs() { a } else { b });
        let empty = HashMap::new();
        let losses = components.get("Energy Loss Price").unwrap_or(&empty);
        let congestions = components.get("Energy Congestion Price").unwrap_or(&empty);
        let external_congestions = components
            .get("External Congestion Price")
            .unwrap_or(&empty);
        let nisl_prices = components
            .get("Net Interchange Scheduling Limit (NISL) Price")
            .unwrap_or(&empty);
        let loss = losses.get(&peak.0).map(|row| row.0);
        let energy_congestion = congestions.get(&peak.0).map(|row| row.0);
        let external_congestion = external_congestions.get(&peak.0).map(|row| row.0);
        let nisl_price = nisl_prices.get(&peak.0).map(|row| row.0);
        let congestion = energy_congestion
            .zip(external_congestion)
            .map(|(left, right)| left + right)
            .or(energy_congestion)
            .or(external_congestion);
        let state = price_shape_state(low, high, max_hourly_ramp);
        let (location, lat, lon) = ieso_intertie_lmp_profile(&name);
        let mut entity = entity_with_context(
            format!("ieso-da-intertie-lmp-{}", slug(&name)),
            plugin_id,
            context,
            peak.1,
            format!("IESO {name} Day-Ahead Intertie LMP"),
        );
        entity.latitude = lat;
        entity.longitude = lon;
        let mut properties = shared_correlation_properties(context);
        properties.insert("newsCategory".into(), json!("power-markets"));
        properties.insert("market".into(), json!("IESO day-ahead intertie energy LMP"));
        properties.insert("pricingLocation".into(), json!(name));
        properties.insert("locationName".into(), json!(location));
        properties.insert("deliveryDate".into(), json!(delivery_date));
        properties.insert("priceState".into(), json!(state));
        properties.insert("dayAheadLowPrice".into(), json!(low));
        properties.insert("dayAheadHighPrice".into(), json!(high));
        properties.insert("dayAheadMidpointPrice".into(), json!(midpoint));
        properties.insert("dayAheadAveragePrice".into(), json!(average));
        properties.insert("peakPrice".into(), json!(peak.2));
        properties.insert("peakPriceHour".into(), json!(peak.0));
        properties.insert("peakPriceTime".into(), json!(peak.1.to_rfc3339()));
        properties.insert("peakPriceFlag".into(), json!(peak.3));
        properties.insert(
            "troughPrice".into(),
            json!(trough.as_ref().map(|row| row.2)),
        );
        properties.insert(
            "troughPriceTime".into(),
            json!(trough.as_ref().map(|row| row.1.to_rfc3339())),
        );
        properties.insert("peakLossPrice".into(), json!(loss));
        properties.insert("peakEnergyCongestionPrice".into(), json!(energy_congestion));
        properties.insert(
            "peakExternalCongestionPrice".into(),
            json!(external_congestion),
        );
        properties.insert("peakNislPrice".into(), json!(nisl_price));
        properties.insert("peakCongestionPrice".into(), json!(congestion));
        properties.insert("maxHourlyPriceRamp".into(), json!(max_hourly_ramp));
        properties.insert("keyLevels".into(), json!([{"type":"day-low","label":"Day-ahead LMP low","value":low,"unit":"CAD/MWh"},{"type":"day-midpoint","label":"Day-ahead LMP midpoint","value":midpoint,"unit":"CAD/MWh"},{"type":"peak-price","label":"Day-ahead peak LMP","value":peak.2,"unit":"CAD/MWh"},{"type":"day-high","label":"Day-ahead LMP high","value":high,"unit":"CAD/MWh"}]));
        properties.insert("marketStructureAnalysis".into(), json!({"alias":"MSA","scope":"IESO hourly day-ahead intertie energy prices","trendState":state,"supportLevel":low,"resistanceLevel":high,"midpointLevel":midpoint,"peakPriceTime":peak.1.to_rfc3339(),"congestionPrice":congestion,"lossPrice":loss,"interpretation":"Day-ahead intertie LMPs expose forward Ontario power-arbitrage value, congestion rents, scarcity expectations, and price convergence or divergence with neighboring markets."}));
        properties.insert("timestampMeaning".into(), json!("Entity time is the delivery hour with the highest day-ahead intertie LMP. IESO report hours use fixed Eastern Standard Time (UTC-5) throughout the year and are converted to UTC."));
        properties.insert("locationType".into(), json!("power-intertie-price"));
        properties.insert("isEventLocation".into(), json!(false));
        if let Some(keys) = properties
            .get("correlationKeys")
            .and_then(Value::as_array)
            .cloned()
        {
            let mut keys = keys;
            keys.push(json!("energy:ieso-power"));
            keys.push(json!("market:canada-energy"));
            keys.push(json!("theme:power-transmission"));
            keys.push(json!(format!("intertie:{}", slug(&name))));
            properties.insert("correlationKeys".into(), json!(keys));
        }
        entity.properties = properties;
        entities.push(entity);
    }
    entities
}

pub fn parse_ieso_rt_intertie_or_lmp(
    bytes: &[u8],
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
) -> Vec<GeoEntity> {
    if !valid_coordinates(context.latitude, context.longitude) || limit == 0 {
        return vec![];
    }
    let Ok(document) = roxmltree::Document::parse(std::str::from_utf8(bytes).unwrap_or_default())
    else {
        return vec![];
    };
    let Some(date) = document_text(&document, "DeliveryDate") else {
        return vec![];
    };
    let Some(hour) =
        document_text(&document, "DeliveryHour").and_then(|value| value.parse::<u32>().ok())
    else {
        return vec![];
    };
    let mut entities = Vec::new();
    for price_node in document
        .descendants()
        .filter(|node| node.is_element() && node.tag_name().name() == "IntertieORPrices")
    {
        let Some(name) = child_text(price_node, "IntertiePLName") else {
            continue;
        };
        for product_node in price_node
            .children()
            .filter(|node| node.is_element() && node.tag_name().name() == "ORProducts")
        {
            if entities.len() >= limit {
                break;
            }
            let Some(product) = child_text(product_node, "Product") else {
                continue;
            };
            let mut components: HashMap<String, HashMap<u32, (f64, Option<String>)>> =
                HashMap::new();
            for component in product_node
                .children()
                .filter(|node| node.is_element() && node.tag_name().name() == "Components")
            {
                let Some(kind) = child_text(component, "LMPComponent") else {
                    continue;
                };
                for interval_node in component
                    .children()
                    .filter(|node| node.is_element() && node.tag_name().name() == "IntervalLMP")
                {
                    let (Some(interval), Some(value)) = (
                        child_text(interval_node, "Interval")
                            .and_then(|value| value.parse::<u32>().ok()),
                        parse_number(child_text(interval_node, "LMP")),
                    ) else {
                        continue;
                    };
                    components
                        .entry(kind.clone())
                        .or_default()
                        .insert(interval, (value, child_text(interval_node, "Flag")));
                }
            }
            let Some(prices) = components.get("Intertie Zone OR LMP") else {
                continue;
            };
            let mut rows = prices
                .iter()
                .filter_map(|(interval, (price, flag))| {
                    ieso_interval_start_timestamp(&date, hour, *interval)
                        .map(|time| (*interval, time, *price, flag.clone()))
                })
                .collect::<Vec<_>>();
            rows.sort_by_key(|row| row.1);
            let Some((latest_interval, latest_time, latest_price, latest_flag)) =
                rows.last().cloned()
            else {
                continue;
            };
            let values = rows.iter().map(|row| row.2).collect::<Vec<_>>();
            let (low, high, midpoint, average) = ieso_stats(&values);
            let empty = HashMap::new();
            let congestions = components.get("OR Congestion Price").unwrap_or(&empty);
            let external_congestions = components
                .get("OR External Congestion Price")
                .unwrap_or(&empty);
            let congestion_price = congestions.get(&latest_interval).map(|row| row.0);
            let external_congestion = external_congestions.get(&latest_interval).map(|row| row.0);
            let total_congestion = congestion_price
                .zip(external_congestion)
                .map(|(left, right)| left + right)
                .or(congestion_price)
                .or(external_congestion);
            let state = if low.is_some_and(|price| price < 0.0) {
                "negative-reserve-price"
            } else if latest_price >= 10.0 || high.is_some_and(|price| price >= 20.0) {
                "reserve-scarcity-pricing"
            } else if latest_price >= 2.0 || high.is_some_and(|price| price >= 5.0) {
                "elevated-reserve-price"
            } else {
                "normal-reserve-price"
            };
            let range_position = low
                .zip(high)
                .and_then(|(l, h)| ((h - l) > 0.0).then_some((latest_price - l) / (h - l)));
            let short_product = product
                .replace(
                    "10 Minute Non-Synchronized Reserve",
                    "10-Minute Non-Sync Reserve",
                )
                .replace("30 Minute Operating Reserve", "30-Minute Operating Reserve");
            let (location, lat, lon) = ieso_intertie_lmp_profile(&name);
            let mut entity = entity_with_context(
                format!("ieso-rt-intertie-or-lmp-{}-{}", slug(&name), slug(&product)),
                plugin_id,
                context,
                latest_time,
                format!("IESO {name} {short_product}"),
            );
            entity.latitude = lat;
            entity.longitude = lon;
            let mut properties = shared_correlation_properties(context);
            properties.insert("newsCategory".into(), json!("power-markets"));
            properties.insert(
                "market".into(),
                json!("IESO real-time intertie operating-reserve LMP"),
            );
            properties.insert("pricingLocation".into(), json!(name));
            properties.insert("reserveProduct".into(), json!(product));
            properties.insert("locationName".into(), json!(location));
            properties.insert("latestReserveLmp".into(), json!(latest_price));
            properties.insert("latestReservePriceFlag".into(), json!(latest_flag));
            properties.insert("latestOrCongestionPrice".into(), json!(congestion_price));
            properties.insert(
                "latestOrExternalCongestionPrice".into(),
                json!(external_congestion),
            );
            properties.insert(
                "latestTotalOrCongestionPrice".into(),
                json!(total_congestion),
            );
            properties.insert("deliveryHour".into(), json!(hour));
            properties.insert("deliveryInterval".into(), json!(latest_interval));
            properties.insert("operatingHourLow".into(), json!(low));
            properties.insert("operatingHourHigh".into(), json!(high));
            properties.insert("operatingHourMidpoint".into(), json!(midpoint));
            properties.insert("operatingHourAverage".into(), json!(average));
            properties.insert("operatingHourRangePosition".into(), json!(range_position));
            properties.insert("priceState".into(), json!(state));
            properties.insert("keyLevels".into(), json!([{"type":"hour-low","label":"Current-hour reserve LMP low","value":low,"unit":"CAD/MWh"},{"type":"hour-midpoint","label":"Current-hour reserve LMP midpoint","value":midpoint,"unit":"CAD/MWh"},{"type":"latest-reserve-lmp","label":"Latest operating-reserve LMP","value":latest_price,"unit":"CAD/MWh"},{"type":"hour-high","label":"Current-hour reserve LMP high","value":high,"unit":"CAD/MWh"}]));
            properties.insert("marketStructureAnalysis".into(), json!({"alias":"MSA","scope":"IESO five-minute real-time intertie operating-reserve prices","trendState":state,"supportLevel":low,"resistanceLevel":high,"midpointLevel":midpoint,"rangePosition":range_position,"congestionPrice":total_congestion,"interpretation":"Operating-reserve prices are an early scarcity signal: sustained elevation or spikes often precede power-price volatility, tighter generation margins, and cross-border arbitrage opportunities."}));
            properties.insert("timestampMeaning".into(), json!("Entity time is the start of the latest populated five-minute delivery interval. IESO report hours use fixed Eastern Standard Time (UTC-5) throughout the year and are converted to UTC."));
            properties.insert(
                "locationType".into(),
                json!("power-operating-reserve-price"),
            );
            properties.insert("isEventLocation".into(), json!(false));
            if let Some(keys) = properties
                .get("correlationKeys")
                .and_then(Value::as_array)
                .cloned()
            {
                let mut keys = keys;
                keys.push(json!("energy:ieso-power"));
                keys.push(json!("market:canada-energy"));
                keys.push(json!("theme:power-scarcity"));
                keys.push(json!("theme:power-transmission"));
                keys.push(json!(format!("intertie:{}", slug(&name))));
                properties.insert("correlationKeys".into(), json!(keys));
            }
            entity.properties = properties;
            entities.push(entity);
        }
    }
    entities.truncate(limit);
    entities
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx() -> SourceContext {
        SourceContext {
            latitude: 43.653,
            longitude: -79.383,
            anchor_label: "Toronto".into(),
            theme: "power-markets".into(),
            asset_class: "energy".into(),
            keywords: vec![],
            related_layers: vec![],
        }
    }

    #[test]
    fn parses_ieso_fuel_mix_levels_quality_and_shares() {
        let xml = br#"<Document><DocBody><DailyData><Day>2026-11-27</Day><HourlyData><Hour>1</Hour><FuelTotal><Fuel>GAS</Fuel><EnergyValue><OutputQuality>-1</OutputQuality><Output>1000</Output></EnergyValue></FuelTotal><FuelTotal><Fuel>WIND</Fuel><EnergyValue><OutputQuality>0</OutputQuality><Output>500</Output></EnergyValue></FuelTotal></HourlyData><HourlyData><Hour>2</Hour><FuelTotal><Fuel>GAS</Fuel><EnergyValue><OutputQuality>-1</OutputQuality><Output>1200</Output></EnergyValue></FuelTotal><FuelTotal><Fuel>WIND</Fuel><EnergyValue><OutputQuality>0</OutputQuality><Output>400</Output></EnergyValue></FuelTotal></HourlyData></DailyData></DocBody></Document>"#;
        let entities = parse_ieso_fuel_mix(xml, "test", &ctx(), 10);
        assert_eq!(entities.len(), 2);
        let gas = entities
            .iter()
            .find(|entity| {
                entity
                    .label
                    .as_deref()
                    .is_some_and(|label| label.contains("GAS"))
            })
            .unwrap();
        assert_eq!(gas.properties["latestOutputMw"], json!(1200.0));
        assert_eq!(gas.properties["outputQuality"], json!(-1));
        assert_eq!(gas.properties["operatingDayLowMw"], json!(1000.0));
        assert_eq!(gas.properties["operatingDayHighMw"], json!(1200.0));
        assert_eq!(gas.properties["positiveOutputShare"], json!(0.75));
    }

    #[test]
    fn ieso_fuel_mix_uses_latest_delivery_day_and_keeps_hour_24() {
        let xml = br#"<Document><DocBody><DailyData><Day>2026-11-26</Day><HourlyData><Hour>1</Hour><FuelTotal><Fuel>CONTROL ACTIONS</Fuel><EnergyValue><OutputQuality>0</OutputQuality><Output>9999</Output></EnergyValue></FuelTotal></HourlyData></DailyData><DailyData><Day>2026-11-27</Day><HourlyData><Hour>24</Hour><FuelTotal><Fuel>WIND</Fuel><EnergyValue><OutputQuality>0</OutputQuality><Output>500</Output></EnergyValue></FuelTotal></HourlyData></DailyData></DocBody></Document>"#;
        let entities = parse_ieso_fuel_mix(xml, "test", &ctx(), 1);
        assert_eq!(entities.len(), 1);
        assert_eq!(entities[0].label.as_deref(), Some("IESO WIND Output"));
        assert_eq!(
            entities[0].timestamp.to_rfc3339(),
            "2026-11-28T05:00:00+00:00"
        );
        assert_eq!(entities[0].properties["latestOutputMw"], json!(500.0));
    }

    #[test]
    fn parses_ieso_intertie_flows_schedules_levels_and_reversals() {
        let xml = br#"<Document><DocHeader><Date>2026-11-28</Date></DocHeader><DocBody><IntertieZone><IntertieZoneName>NEW-YORK</IntertieZoneName><Schedules><Schedule><Hour>1</Hour><Import>100</Import><Export>20</Export></Schedule></Schedules><Actuals><Actual><Hour>1</Hour><Interval>1</Interval><Flow>10</Flow></Actual><Actual><Hour>1</Hour><Interval>2</Interval><Flow>0</Flow></Actual><Actual><Hour>1</Hour><Interval>3</Interval><Flow>-20</Flow></Actual></Actuals></IntertieZone></DocBody></Document>"#;
        let entities = parse_ieso_intertie_flows(xml, "test", &ctx(), 10);
        assert_eq!(entities.len(), 1);
        let entity = &entities[0];
        assert_eq!(entity.label.as_deref(), Some("IESO NEW-YORK Intertie Flow"));
        assert_eq!(entity.properties["latestFlowMw"], json!(-20.0));
        assert_eq!(entity.properties["flowReversalCount"], json!(1));
        assert_eq!(entity.properties["scheduledImportMw"], json!(100.0));
        assert_eq!(entity.properties["scheduledExportMw"], json!(20.0));
    }

    #[test]
    fn parses_variable_generation_forecast_levels_ramps_and_fixed_est() {
        let xml = br#"<Document><DocBody><ForecastTimeStamp>2026-11-28T18:33:25</ForecastTimeStamp><OrganizationData><OrganizationType>MARKET PARTICIPANT</OrganizationType><FuelData><FuelType>Wind</FuelType><ResourceData><ZoneName>TORONTO</ZoneName><EnergyForecast><ForecastDate>2026-11-28</ForecastDate><ForecastInterval><ForecastHour>20</ForecastHour><MWOutput>100</MWOutput></ForecastInterval><ForecastInterval><ForecastHour>21</ForecastHour><MWOutput>250</MWOutput></ForecastInterval></EnergyForecast><EnergyForecast><ForecastDate>2026-11-29</ForecastDate><ForecastInterval><ForecastHour>1</ForecastHour><MWOutput>50</MWOutput></ForecastInterval></EnergyForecast></ResourceData></FuelData></OrganizationData></DocBody></Document>"#;
        let entities = parse_ieso_variable_generation_forecast(xml, "test", &ctx(), 10);
        assert_eq!(entities.len(), 1);
        let entity = &entities[0];
        assert_eq!(entity.label.as_deref(), Some("IESO TORONTO Wind Forecast"));
        assert_eq!(entity.timestamp.to_rfc3339(), "2026-11-29T02:00:00+00:00");
        assert_eq!(entity.properties["forecastLowMw"], json!(50.0));
        assert_eq!(entity.properties["forecastHighMw"], json!(250.0));
        assert_eq!(entity.properties["maxHourlyRampMw"], json!(150.0));
        assert_eq!(
            entity.properties["forecastState"],
            json!("steep-renewable-ramp")
        );
    }

    #[test]
    fn parses_adequacy_system_cushion_fuel_outages_and_fixed_est() {
        let xml = br#"<Document><DocBody><DeliveryDate>2026-12-01</DeliveryDate><ForecastSupply><Capacities><Capacity><DeliveryHour>1</DeliveryHour><EnergyMW>30000</EnergyMW></Capacity></Capacities><InternalResources><InternalResource><FuelType>Nuclear</FuelType><Capacities><Capacity><DeliveryHour>1</DeliveryHour><EnergyMW>10000</EnergyMW></Capacity></Capacities><Outages><Outage><DeliveryHour>1</DeliveryHour><EnergyMW>5000</EnergyMW></Outage></Outages></InternalResource></InternalResources><TotalSupplies><Supply><DeliveryHour>1</DeliveryHour><EnergyMW>25000</EnergyMW></Supply><Supply><DeliveryHour>2</DeliveryHour><EnergyMW>24000</EnergyMW></Supply></TotalSupplies></ForecastSupply><ForecastDemand><OntarioDemand><ForecastOntDemand><Demand><DeliveryHour>1</DeliveryHour><EnergyMW>18000</EnergyMW></Demand><Demand><DeliveryHour>2</DeliveryHour><EnergyMW>19000</EnergyMW></Demand></ForecastOntDemand></OntarioDemand><GenerationReserveHoldback><TotalORReserve><ORReserve><DeliveryHour>2</DeliveryHour><EnergyMW>1400</EnergyMW></ORReserve></TotalORReserve></GenerationReserveHoldback><TotalRequirements><Requirement><DeliveryHour>1</DeliveryHour><EnergyMW>20000</EnergyMW></Requirement><Requirement><DeliveryHour>2</DeliveryHour><EnergyMW>22000</EnergyMW></Requirement></TotalRequirements><ExcessCapacities><Capacity><DeliveryHour>1</DeliveryHour><EnergyMW>5000</EnergyMW></Capacity><Capacity><DeliveryHour>2</DeliveryHour><EnergyMW>2000</EnergyMW></Capacity></ExcessCapacities></ForecastDemand></DocBody></Document>"#;
        let entities = parse_ieso_adequacy(xml, "test", &ctx(), 10);
        assert_eq!(entities.len(), 2);
        let system = &entities[0];
        assert_eq!(
            system.label.as_deref(),
            Some("IESO Ontario Supply Adequacy")
        );
        assert_eq!(system.timestamp.to_rfc3339(), "2026-12-01T07:00:00+00:00");
        assert_eq!(system.properties["minimumExcessCapacityMw"], json!(2000.0));
        assert_eq!(
            system.properties["adequacyState"],
            json!("tight-capacity-cushion")
        );
        assert_eq!(
            system.properties["tightestHourReserveRequirementMw"],
            json!(1400.0)
        );
        let nuclear = entities
            .iter()
            .find(|entity| entity.properties.get("fuelType") == Some(&json!("Nuclear")))
            .unwrap();
        assert_eq!(nuclear.properties["outageHighMw"], json!(5000.0));
        assert_eq!(
            nuclear.properties["adequacyState"],
            json!("outage-heavy-resource")
        );
    }

    #[test]
    fn parses_dayahead_zonal_price_shape_and_peak_timestamp() {
        let xml = br#"<Document><DocBody><DeliveryDate>2026-11-29</DeliveryDate><HourlyPriceComponents><PricingHour>1</PricingHour><ZonalPrice>30</ZonalPrice><LossPriceCapped>0.1</LossPriceCapped><CongestionPriceCapped>0</CongestionPriceCapped></HourlyPriceComponents><HourlyPriceComponents><PricingHour>2</PricingHour><ZonalPrice>90</ZonalPrice><LossPriceCapped>0.2</LossPriceCapped><CongestionPriceCapped>2</CongestionPriceCapped></HourlyPriceComponents><HourlyPriceComponents><PricingHour>3</PricingHour><ZonalPrice>60</ZonalPrice></HourlyPriceComponents></DocBody></Document>"#;
        let entities = parse_ieso_da_zonal_price(xml, "test", &ctx(), 10);
        assert_eq!(entities.len(), 1);
        let entity = &entities[0];
        assert_eq!(entity.timestamp.to_rfc3339(), "2026-11-29T07:00:00+00:00");
        assert_eq!(entity.properties["peakPrice"], json!(90.0));
        assert_eq!(entity.properties["dayAheadLowPrice"], json!(30.0));
        assert_eq!(
            entity.properties["priceState"],
            json!("steep-dayahead-ramp")
        );
    }

    #[test]
    fn parses_dayahead_intertie_lmp_components_and_key_levels() {
        let xml = br#"<Document><DocBody><DeliveryDate>2026-11-29</DeliveryDate><IntertieLMPrice><IntertiePLName>NY.ROSETON_NYSI:LMP</IntertiePLName><Components><LMPComponent>Intertie LMP</LMPComponent><HourlyLMP><DeliveryHour>1</DeliveryHour><LMP>40</LMP><Flag>DSO-RD</Flag></HourlyLMP><HourlyLMP><DeliveryHour>2</DeliveryHour><LMP>75</LMP><Flag>DSO-RD</Flag></HourlyLMP></Components><Components><LMPComponent>Energy Congestion Price</LMPComponent><HourlyLMP><DeliveryHour>2</DeliveryHour><LMP>3</LMP></HourlyLMP></Components><Components><LMPComponent>External Congestion Price</LMPComponent><HourlyLMP><DeliveryHour>2</DeliveryHour><LMP>4</LMP></HourlyLMP></Components></IntertieLMPrice></DocBody></Document>"#;
        let entities = parse_ieso_da_intertie_lmp(xml, "test", &ctx(), 10);
        assert_eq!(entities.len(), 1);
        let entity = &entities[0];
        assert_eq!(
            entity.label.as_deref(),
            Some("IESO NY.ROSETON_NYSI:LMP Day-Ahead Intertie LMP")
        );
        assert_eq!(entity.timestamp.to_rfc3339(), "2026-11-29T07:00:00+00:00");
        assert_eq!(entity.properties["peakPrice"], json!(75.0));
        assert_eq!(entity.properties["peakCongestionPrice"], json!(7.0));
        assert_eq!(entity.properties["dayAheadLowPrice"], json!(40.0));
    }

    #[test]
    fn parses_rt_intertie_or_lmp_scarcity_and_congestion() {
        let xml = br#"<Document><DocBody><DeliveryDate>2026-11-28</DeliveryDate><DeliveryHour>20</DeliveryHour><IntertieORPrices><IntertiePLName>NY.ROSETON_NYSI:LMP</IntertiePLName><ORProducts><Product>10 Minute Non-Synchronized Reserve</Product><Components><LMPComponent>Intertie Zone OR LMP</LMPComponent><IntervalLMP><Interval>1</Interval><LMP>0</LMP><Flag>DSO-RD</Flag></IntervalLMP><IntervalLMP><Interval>2</Interval><LMP>12</LMP><Flag>DSO-RD</Flag></IntervalLMP></Components><Components><LMPComponent>OR Congestion Price</LMPComponent><IntervalLMP><Interval>2</Interval><LMP>3</LMP></IntervalLMP></Components><Components><LMPComponent>OR External Congestion Price</LMPComponent><IntervalLMP><Interval>2</Interval><LMP>4</LMP></IntervalLMP></Components></ORProducts></IntertieORPrices></DocBody></Document>"#;
        let entities = parse_ieso_rt_intertie_or_lmp(xml, "test", &ctx(), 10);
        assert_eq!(entities.len(), 1);
        let entity = &entities[0];
        assert_eq!(
            entity.label.as_deref(),
            Some("IESO NY.ROSETON_NYSI:LMP 10-Minute Non-Sync Reserve")
        );
        assert_eq!(entity.timestamp.to_rfc3339(), "2026-11-29T00:05:00+00:00");
        assert_eq!(entity.properties["latestReserveLmp"], json!(12.0));
        assert_eq!(
            entity.properties["latestTotalOrCongestionPrice"],
            json!(7.0)
        );
        assert_eq!(
            entity.properties["priceState"],
            json!("reserve-scarcity-pricing")
        );
    }

    #[test]
    fn parses_zonal_levels_spreads_and_toronto_timestamps() {
        let data = br#"<?xml version="1.0"?><Document xmlns="http://www.ieso.ca/schema"><DocBody><DELIVERYDATE>2026-11-28</DELIVERYDATE><DELIVERYHOUR>14</DELIVERYHOUR><ZonalPrices>
            <TransactionZone><ZoneName>EAST:HUB</ZoneName>
                <IntervalPrice><Interval>1</Interval><ZonalPrice>50.0</ZonalPrice><EnergyLossPrice>1.0</EnergyLossPrice><EnergyCongPrice>1.0</EnergyCongPrice><FlagNo>0</FlagNo></IntervalPrice>
                <IntervalPrice><Interval>2</Interval><ZonalPrice>52.0</ZonalPrice><EnergyLossPrice>1.0</EnergyLossPrice><EnergyCongPrice>2.0</EnergyCongPrice><FlagNo>0</FlagNo></IntervalPrice>
            </TransactionZone>
            <TransactionZone><ZoneName>TORONTO:HUB</ZoneName>
                <IntervalPrice><Interval>1</Interval><ZonalPrice>48.0</ZonalPrice><EnergyLossPrice>0.5</EnergyLossPrice><EnergyCongPrice>0.0</EnergyCongPrice><FlagNo>0</FlagNo></IntervalPrice>
                <IntervalPrice><Interval>2</Interval><ZonalPrice>49.0</ZonalPrice><EnergyLossPrice>0.5</EnergyLossPrice><EnergyCongPrice>0.0</EnergyCongPrice><FlagNo>0</FlagNo></IntervalPrice>
            </TransactionZone>
        </ZonalPrices></DocBody></Document>"#;
        let entities = parse_ieso_zonal_prices(data, "test", &ctx(), 10);
        assert_eq!(entities.len(), 2);
        let east = entities
            .iter()
            .find(|entity| entity.properties["zoneName"] == json!("EAST:HUB"))
            .unwrap();
        assert_eq!(east.properties["currentZonalPrice"], json!(52.0));
        assert_eq!(east.properties["impliedReferencePrice"], json!(49.0));
        assert_eq!(east.properties["crossZonePriceSpread"], json!(3.0));
        assert_eq!(
            east.properties["unweightedVirtualZoneAveragePrice"],
            json!(50.5)
        );
        assert_eq!(
            east.properties["premiumToUnweightedVirtualZoneAverage"],
            json!(1.5)
        );
        assert_eq!(east.timestamp.to_rfc3339(), "2026-11-28T18:05:00+00:00");
        assert!(east.properties["correlationKeys"]
            .as_array()
            .unwrap()
            .contains(&json!("energy:ontario-power")));
    }

    #[test]
    fn fixed_est_timestamp_does_not_follow_daylight_time() {
        let winter = interval_timestamp("2026-11-28", 14, 2).unwrap();
        let summer = interval_timestamp("2026-07-01", 14, 2).unwrap();
        assert_eq!(winter.to_rfc3339(), "2026-11-28T18:05:00+00:00");
        assert_eq!(summer.to_rfc3339(), "2026-07-01T18:05:00+00:00");
    }
}
