use crate::support::valid_coordinates;
use crate::yahoo::{entity_with_context, shared_correlation_properties, SourceContext};
use chrono::{DateTime, FixedOffset, NaiveDate, TimeZone, Utc};
use serde_json::{json, Value};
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
