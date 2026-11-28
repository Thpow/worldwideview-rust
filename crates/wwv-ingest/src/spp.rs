use crate::support::valid_coordinates;
use crate::yahoo::{entity_with_context, shared_correlation_properties, SourceContext};
use chrono::{DateTime, NaiveDateTime, Utc};
use serde_json::{json, Value};
use std::collections::HashMap;
use wwv_core::GeoEntity;

struct LocationProfile {
    settlement_location: &'static str,
    slug: &'static str,
    label: &'static str,
    location_type: &'static str,
    latitude: f64,
    longitude: f64,
}

const LOCATIONS: &[LocationProfile] = &[
    LocationProfile {
        settlement_location: "SPPNORTH_HUB",
        slug: "north-hub",
        label: "SPP North Hub",
        location_type: "trading-hub",
        latitude: 42.800,
        longitude: -97.500,
    },
    LocationProfile {
        settlement_location: "SPPSOUTH_HUB",
        slug: "south-hub",
        label: "SPP South Hub",
        location_type: "trading-hub",
        latitude: 35.500,
        longitude: -97.500,
    },
    LocationProfile {
        settlement_location: "ERCOTN",
        slug: "ercot-north-interface",
        label: "ERCOT North Interface",
        location_type: "seam-interface",
        latitude: 32.800,
        longitude: -97.000,
    },
    LocationProfile {
        settlement_location: "ERCOTE",
        slug: "ercot-east-interface",
        label: "ERCOT East Interface",
        location_type: "seam-interface",
        latitude: 31.500,
        longitude: -94.000,
    },
    LocationProfile {
        settlement_location: "MISO",
        slug: "miso-interface",
        label: "MISO Interface",
        location_type: "seam-interface",
        latitude: 38.600,
        longitude: -90.200,
    },
];

fn parse_number(value: Option<&str>) -> Option<f64> {
    value?
        .trim()
        .parse::<f64>()
        .ok()
        .filter(|number| number.is_finite())
}

fn parse_gmt_interval(value: &str) -> Option<DateTime<Utc>> {
    NaiveDateTime::parse_from_str(value.trim(), "%m/%d/%Y %H:%M:%S")
        .ok()
        .map(|naive| DateTime::from_naive_utc_and_offset(naive, Utc))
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

pub fn parse_spp_realtime_prices(
    bytes: &[u8],
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
) -> Vec<GeoEntity> {
    if !valid_coordinates(context.latitude, context.longitude) {
        return vec![];
    }
    let mut reader = csv::Reader::from_reader(bytes);
    let Ok(headers) = reader.headers().map(|headers| headers.clone()) else {
        return vec![];
    };
    let index = |name: &str| headers.iter().position(|header| header == name);
    let Some(interval_index) = index("Interval") else {
        return vec![];
    };
    let Some(gmt_index) = index("GMTIntervalEnd") else {
        return vec![];
    };
    let Some(location_index) = index("Settlement Location") else {
        return vec![];
    };
    let Some(pnode_index) = index("Pnode") else {
        return vec![];
    };
    let Some(lmp_index) = index("LMP") else {
        return vec![];
    };
    let Some(mlc_index) = index("MLC") else {
        return vec![];
    };
    let Some(mcc_index) = index("MCC") else {
        return vec![];
    };
    let Some(mec_index) = index("MEC") else {
        return vec![];
    };

    let mut rows = HashMap::new();
    let mut latest_timestamp = None;
    for record in reader.records().flatten() {
        let get = |index: usize| record.get(index).unwrap_or_default();
        let location = get(location_index).to_owned();
        let Some(timestamp) = parse_gmt_interval(get(gmt_index)) else {
            continue;
        };
        latest_timestamp = latest_timestamp.max(Some(timestamp));
        rows.insert(
            location,
            (
                timestamp,
                get(interval_index).to_owned(),
                get(pnode_index).to_owned(),
                parse_number(Some(get(lmp_index))),
                parse_number(Some(get(mlc_index))),
                parse_number(Some(get(mcc_index))),
                parse_number(Some(get(mec_index))),
            ),
        );
    }
    let Some(latest_timestamp) = latest_timestamp else {
        return vec![];
    };
    let mut locations = Vec::new();
    for profile in LOCATIONS {
        let Some((timestamp, interval, pnode, Some(lmp), loss, congestion, energy)) =
            rows.get(profile.settlement_location)
        else {
            continue;
        };
        if *timestamp == latest_timestamp {
            locations.push((
                profile,
                interval.clone(),
                pnode.clone(),
                *lmp,
                *loss,
                *congestion,
                *energy,
            ));
        }
    }
    let prices = locations
        .iter()
        .map(|(profile, _, _, price, _, _, _)| (profile.label, *price))
        .collect::<Vec<_>>();
    let unweighted_average = (!prices.is_empty())
        .then_some(prices.iter().map(|(_, price)| *price).sum::<f64>() / prices.len() as f64);
    let highest = prices
        .iter()
        .max_by(|(_, left), (_, right)| left.total_cmp(right))
        .copied();
    let lowest = prices
        .iter()
        .min_by(|(_, left), (_, right)| left.total_cmp(right))
        .copied();
    let cross_location_spread = highest.zip(lowest).map(|((_, high), (_, low))| high - low);
    let cross_location_midpoint = highest
        .zip(lowest)
        .map(|((_, high), (_, low))| (high + low) / 2.0);
    let north_price = rows
        .get("SPPNORTH_HUB")
        .and_then(|(_, _, _, price, _, _, _)| *price);
    let south_price = rows
        .get("SPPSOUTH_HUB")
        .and_then(|(_, _, _, price, _, _, _)| *price);
    let north_south_spread = north_price
        .zip(south_price)
        .map(|(north, south)| north - south);

    let mut entities = Vec::new();
    for (profile, interval, pnode, lmp, loss, congestion, energy) in locations {
        let premium_to_average = unweighted_average.map(|average| lmp - average);
        let congestion_state = match congestion {
            Some(component) if component > 10.0 => "high-positive-congestion",
            Some(component) if component < -10.0 => "high-negative-congestion",
            Some(component) if component.abs() > 3.0 => "moderate-congestion",
            Some(_) => "low-congestion",
            None => "unknown-congestion",
        };
        let mut location_context = context.clone();
        location_context.latitude = profile.latitude;
        location_context.longitude = profile.longitude;
        location_context.anchor_label = format!("SPP {}", profile.label);
        let mut entity = entity_with_context(
            profile.slug.to_owned(),
            plugin_id,
            &location_context,
            latest_timestamp,
            format!("SPP {} Real-Time Power Price", profile.label),
        );
        let mut properties = shared_correlation_properties(&location_context);
        properties.insert("newsCategory".into(), json!("power-market-price"));
        properties.insert(
            "market".into(),
            json!("Southwest Power Pool electricity market"),
        );
        properties.insert(
            "settlementLocation".into(),
            json!(profile.settlement_location),
        );
        properties.insert("pnode".into(), json!(pnode));
        properties.insert("locationName".into(), json!(profile.label));
        properties.insert("locationType".into(), json!(profile.location_type));
        properties.insert("currentLmp".into(), json!(lmp));
        properties.insert("energyComponent".into(), json!(energy));
        properties.insert("lossComponent".into(), json!(loss));
        properties.insert("congestionComponent".into(), json!(congestion));
        properties.insert("priceUnit".into(), json!("USD/MWh"));
        properties.insert("interval".into(), json!(interval));
        properties.insert(
            "unweightedSelectedLocationAverage".into(),
            json!(unweighted_average),
        );
        properties.insert(
            "premiumToUnweightedSelectedLocationAverage".into(),
            json!(premium_to_average),
        );
        properties.insert(
            "highestPricedLocation".into(),
            json!(highest.map(|(location, _)| location)),
        );
        properties.insert(
            "lowestPricedLocation".into(),
            json!(lowest.map(|(location, _)| location)),
        );
        properties.insert(
            "crossLocationPriceSpread".into(),
            json!(cross_location_spread),
        );
        properties.insert("northSouthHubSpread".into(), json!(north_south_spread));
        properties.insert("congestionState".into(), json!(congestion_state));
        properties.insert(
            "keyLevels".into(),
            json!([
                {"type":"cross-location-low","label":"Lowest selected SPP price","value":lowest.map(|(_, price)| price),"unit":"USD/MWh"},
                {"type":"cross-location-average","label":"Unweighted selected SPP average","value":unweighted_average,"unit":"USD/MWh"},
                {"type":"latest-location-price","label":"Latest location price","value":lmp,"unit":"USD/MWh"},
                {"type":"cross-location-high","label":"Highest selected SPP price","value":highest.map(|(_, price)| price),"unit":"USD/MWh"}
            ]),
        );
        properties.insert(
            "marketStructureAnalysis".into(),
            json!({
                "alias":"MSA",
                "scope":"SPP current five-minute real-time hub and seam-interface price snapshot",
                "trendState":"single-interval-spatial-structure",
                "supportLevel":lowest.map(|(_, price)| price),
                "resistanceLevel":highest.map(|(_, price)| price),
                "midpointLevel":cross_location_midpoint,
                "crossLocationSpread":cross_location_spread,
                "northSouthHubSpread":north_south_spread,
                "congestionState":congestion_state,
                "interpretation":"SPP real-time hub and seam-interface prices expose Plains power scarcity, wind congestion, natural-gas generation demand, and ERCOT/MISO seam price divergence. Support/resistance levels are spatial cross-location levels rather than time-series highs."
            }),
        );
        properties.insert(
            "timestampMeaning".into(),
            json!("End time of the SPP five-minute real-time market interval, using the payload's GMTIntervalEnd field converted directly to UTC."),
        );
        properties.insert("isEventLocation".into(), json!(false));
        properties.insert(
            "geographicMeaning".into(),
            json!("Coordinates are approximate representative centroids for the named SPP trading hub or seam interface, not physical power plants or substations."),
        );
        if let Some(keys) = properties
            .get("correlationKeys")
            .and_then(Value::as_array)
            .cloned()
        {
            let mut keys = keys;
            keys.push(json!("energy:spp-power"));
            keys.push(json!(format!(
                "power-location:{}",
                slug(profile.settlement_location)
            )));
            keys.push(json!("market:us-energy"));
            keys.push(json!("commodity:natural-gas"));
            if profile.settlement_location.starts_with("ERCOT") {
                keys.push(json!("energy:ercot-power"));
            }
            if profile.settlement_location == "MISO" {
                keys.push(json!("energy:miso-power"));
            }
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
            latitude: 35.5,
            longitude: -97.5,
            anchor_label: "SPP".into(),
            theme: "power-markets".into(),
            asset_class: "energy".into(),
            keywords: vec![],
            related_layers: vec![],
        }
    }

    #[test]
    fn parses_hub_and_interface_components_spreads_and_utc() {
        let data = b"Interval,GMTIntervalEnd,Settlement Location,Pnode,LMP,MLC,MCC,MEC,BAA\n11/28/2026 13:15:00,11/28/2026 19:15:00,SPPNORTH_HUB,SPPNORTH_H,55.2598,1.9229,26.1997,27.1372,SPP\n11/28/2026 13:15:00,11/28/2026 19:15:00,SPPSOUTH_HUB,SPPSOUTH_H,22.8424,-0.9768,-3.3180,27.1372,SPP\n11/28/2026 13:15:00,11/28/2026 19:15:00,ERCOTN,ERCOTN,-21.5845,-2.1586,-46.5631,27.1372,SPP\n";
        let entities = parse_spp_realtime_prices(data, "test", &ctx(), 10);
        assert_eq!(entities.len(), 3);
        let north = entities
            .iter()
            .find(|entity| entity.properties["settlementLocation"] == json!("SPPNORTH_HUB"))
            .unwrap();
        assert_eq!(north.properties["currentLmp"], json!(55.2598));
        assert_eq!(north.properties["northSouthHubSpread"], json!(32.4174));
        assert_eq!(
            north.properties["congestionState"],
            json!("high-positive-congestion")
        );
        assert_eq!(
            north.properties["marketStructureAnalysis"]["midpointLevel"],
            json!(16.83765)
        );
        assert_eq!(north.timestamp.to_rfc3339(), "2026-11-28T19:15:00+00:00");
        assert!(north.properties["correlationKeys"]
            .as_array()
            .unwrap()
            .contains(&json!("energy:spp-power")));
    }
}
