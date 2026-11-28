use crate::support::valid_coordinates;
use crate::yahoo::{entity_with_context, shared_correlation_properties, SourceContext};
use chrono::{DateTime, NaiveDateTime, TimeZone, Utc};
use chrono_tz::America::New_York;
use serde_json::{json, Value};
use std::collections::HashMap;
use wwv_core::GeoEntity;

struct LocationProfile {
    location_id: u32,
    slug: &'static str,
    label: &'static str,
    location_type: &'static str,
    latitude: f64,
    longitude: f64,
}

const LOCATIONS: &[LocationProfile] = &[
    LocationProfile {
        location_id: 4000,
        slug: "internal-hub",
        label: "ISO-NE Internal Hub",
        location_type: "trading-hub",
        latitude: 42.260,
        longitude: -71.800,
    },
    LocationProfile {
        location_id: 4001,
        slug: "maine-load-zone",
        label: "ISO-NE Maine Load Zone",
        location_type: "load-zone",
        latitude: 44.600,
        longitude: -69.800,
    },
    LocationProfile {
        location_id: 4002,
        slug: "new-hampshire-load-zone",
        label: "ISO-NE New Hampshire Load Zone",
        location_type: "load-zone",
        latitude: 43.200,
        longitude: -71.500,
    },
    LocationProfile {
        location_id: 4003,
        slug: "vermont-load-zone",
        label: "ISO-NE Vermont Load Zone",
        location_type: "load-zone",
        latitude: 44.260,
        longitude: -72.580,
    },
    LocationProfile {
        location_id: 4004,
        slug: "connecticut-load-zone",
        label: "ISO-NE Connecticut Load Zone",
        location_type: "load-zone",
        latitude: 41.770,
        longitude: -72.680,
    },
    LocationProfile {
        location_id: 4005,
        slug: "rhode-island-load-zone",
        label: "ISO-NE Rhode Island Load Zone",
        location_type: "load-zone",
        latitude: 41.820,
        longitude: -71.410,
    },
    LocationProfile {
        location_id: 4006,
        slug: "semass-load-zone",
        label: "ISO-NE Southeastern Massachusetts Load Zone",
        location_type: "load-zone",
        latitude: 41.640,
        longitude: -70.930,
    },
    LocationProfile {
        location_id: 4007,
        slug: "wcmass-load-zone",
        label: "ISO-NE Western Central Massachusetts Load Zone",
        location_type: "load-zone",
        latitude: 42.100,
        longitude: -72.600,
    },
    LocationProfile {
        location_id: 4008,
        slug: "nemassbost-load-zone",
        label: "ISO-NE Northeastern Massachusetts Boston Load Zone",
        location_type: "load-zone",
        latitude: 42.360,
        longitude: -71.060,
    },
    LocationProfile {
        location_id: 4010,
        slug: "new-brunswick-interface",
        label: "ISO-NE New Brunswick Interface",
        location_type: "external-interface",
        latitude: 46.500,
        longitude: -67.300,
    },
    LocationProfile {
        location_id: 4011,
        slug: "roseton-interface",
        label: "ISO-NE Roseton New York Interface",
        location_type: "external-interface",
        latitude: 41.550,
        longitude: -74.050,
    },
    LocationProfile {
        location_id: 4012,
        slug: "hq-phase-interface",
        label: "ISO-NE Hydro-Quebec Phase Interface",
        location_type: "external-interface",
        latitude: 45.000,
        longitude: -73.000,
    },
    LocationProfile {
        location_id: 4013,
        slug: "highgate-interface",
        label: "ISO-NE Highgate Interface",
        location_type: "external-interface",
        latitude: 44.980,
        longitude: -72.800,
    },
    LocationProfile {
        location_id: 4014,
        slug: "shoreham-interface",
        label: "ISO-NE Shoreham Interface",
        location_type: "external-interface",
        latitude: 40.950,
        longitude: -72.900,
    },
    LocationProfile {
        location_id: 4017,
        slug: "northport-interface",
        label: "ISO-NE Northport Interface",
        location_type: "external-interface",
        latitude: 40.900,
        longitude: -73.350,
    },
];

#[derive(Clone, Copy)]
struct LmpRow {
    timestamp: DateTime<Utc>,
    energy: Option<f64>,
    congestion: Option<f64>,
    loss: Option<f64>,
    lmp: f64,
}

fn number(value: Option<&str>) -> Option<f64> {
    value?
        .trim()
        .parse::<f64>()
        .ok()
        .filter(|number| number.is_finite())
}

fn parse_eastern_time(value: &str) -> Option<DateTime<Utc>> {
    let value = value.trim();
    let naive = NaiveDateTime::parse_from_str(value, "%Y-%m-%d %H:%M:%S")
        .or_else(|_| NaiveDateTime::parse_from_str(value, "%m/%d/%Y %H:%M:%S"))
        .ok()?;
    match New_York.from_local_datetime(&naive) {
        chrono::LocalResult::Single(timestamp) => Some(timestamp.with_timezone(&Utc)),
        chrono::LocalResult::Ambiguous(first, second) => {
            let now = Utc::now();
            let first = first.with_timezone(&Utc);
            let second = second.with_timezone(&Utc);
            Some(
                if (first - now).num_seconds().abs() <= (second - now).num_seconds().abs() {
                    first
                } else {
                    second
                },
            )
        }
        chrono::LocalResult::None => None,
    }
}

pub fn parse_isone_fiveminute_lmp(
    bytes: &[u8],
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
) -> Vec<GeoEntity> {
    if !valid_coordinates(context.latitude, context.longitude) || limit == 0 {
        return vec![];
    }
    let Ok(text) = std::str::from_utf8(bytes) else {
        return vec![];
    };
    let mut rows = HashMap::new();
    let mut latest_timestamp = None;
    for line in text.lines() {
        if !line.starts_with("D,") {
            continue;
        }
        let fields = line.split(',').collect::<Vec<_>>();
        if fields.len() < 7 {
            continue;
        }
        let Some(location_id) = fields[1].trim().parse::<u32>().ok() else {
            continue;
        };
        let Some(timestamp) = parse_eastern_time(fields[2]) else {
            continue;
        };
        let Some(lmp) = number(fields.get(6).copied()) else {
            continue;
        };
        latest_timestamp = latest_timestamp.max(Some(timestamp));
        rows.insert(
            location_id,
            LmpRow {
                timestamp,
                energy: number(fields.get(3).copied()),
                congestion: number(fields.get(4).copied()),
                loss: number(fields.get(5).copied()),
                lmp,
            },
        );
    }
    let Some(latest_timestamp) = latest_timestamp else {
        return vec![];
    };
    let mut selected = Vec::new();
    for profile in LOCATIONS {
        let Some(row) = rows.get(&profile.location_id).copied() else {
            continue;
        };
        if row.timestamp == latest_timestamp {
            selected.push((profile, row));
        }
    }
    let prices = selected
        .iter()
        .map(|(profile, row)| (profile.label, row.lmp))
        .collect::<Vec<_>>();
    let low = prices.iter().map(|(_, price)| *price).reduce(f64::min);
    let high = prices.iter().map(|(_, price)| *price).reduce(f64::max);
    let midpoint = low.zip(high).map(|(low, high)| (low + high) / 2.0);
    let spread = low.zip(high).map(|(low, high)| high - low);
    let hub_price = selected
        .iter()
        .find(|(profile, _)| profile.location_id == 4000)
        .map(|(_, row)| row.lmp);
    let mut entities = Vec::new();
    for (profile, row) in selected.into_iter().take(limit) {
        let basis_to_hub = hub_price.map(|hub| row.lmp - hub);
        let range_position = low.zip(high).and_then(|(low, high)| {
            let range = high - low;
            (range > 0.0).then_some((row.lmp - low) / range)
        });
        let congestion_state = match row.congestion {
            Some(congestion) if congestion.abs() >= 10.0 => "large-congestion-component",
            Some(congestion) if congestion.abs() >= 2.0 => "elevated-congestion-component",
            Some(_) => "low-congestion-component",
            None => "congestion-component-unavailable",
        };
        let mut entity = entity_with_context(
            format!("isone-lmp-{}", profile.slug),
            plugin_id,
            context,
            row.timestamp,
            profile.label.to_owned(),
        );
        entity.latitude = profile.latitude;
        entity.longitude = profile.longitude;
        let mut properties = shared_correlation_properties(context);
        properties.insert("newsCategory".into(), json!("power-prices"));
        properties.insert("market".into(), json!("ISO-NE real-time electricity"));
        properties.insert("locationId".into(), json!(profile.location_id));
        properties.insert("locationLabel".into(), json!(profile.label));
        properties.insert("locationType".into(), json!(profile.location_type));
        properties.insert("lmpUsdMwh".into(), json!(row.lmp));
        properties.insert("energyComponentUsdMwh".into(), json!(row.energy));
        properties.insert("congestionComponentUsdMwh".into(), json!(row.congestion));
        properties.insert("lossComponentUsdMwh".into(), json!(row.loss));
        properties.insert("basisToInternalHubUsdMwh".into(), json!(basis_to_hub));
        properties.insert("crossLocationLowUsdMwh".into(), json!(low));
        properties.insert("crossLocationHighUsdMwh".into(), json!(high));
        properties.insert("crossLocationMidpointUsdMwh".into(), json!(midpoint));
        properties.insert("crossLocationSpreadUsdMwh".into(), json!(spread));
        properties.insert("crossLocationRangePosition".into(), json!(range_position));
        properties.insert("congestionState".into(), json!(congestion_state));
        properties.insert("preliminary".into(), json!(true));
        properties.insert(
            "keyLevels".into(),
            json!([
                {"type":"cross-location-low","label":"Cross-location real-time LMP low","value":low,"unit":"USD/MWh"},
                {"type":"cross-location-midpoint","label":"Cross-location real-time LMP midpoint","value":midpoint,"unit":"USD/MWh"},
                {"type":"internal-hub","label":"ISO-NE Internal Hub LMP","value":hub_price,"unit":"USD/MWh"},
                {"type":"location-lmp","label":"Location real-time LMP","value":row.lmp,"unit":"USD/MWh"},
                {"type":"cross-location-high","label":"Cross-location real-time LMP high","value":high,"unit":"USD/MWh"}
            ]),
        );
        properties.insert(
            "marketStructureAnalysis".into(),
            json!({
                "alias":"MSA",
                "scope":"ISO-NE current preliminary five-minute LMPs across hub, load zones, and external interfaces",
                "trendState":congestion_state,
                "supportLevel":low,
                "resistanceLevel":high,
                "midpointLevel":midpoint,
                "rangePosition":range_position,
                "crossLocationSpreadUsdMwh":spread,
                "basisToInternalHubUsdMwh":basis_to_hub,
                "interpretation":"Cross-location spread and basis to the Internal Hub reveal spatial congestion and power-spread value. Values are preliminary five-minute prices rather than final settlement prices."
            }),
        );
        properties.insert(
            "timestampMeaning".into(),
            json!("ISO-NE Local Time values are America/New_York market-local timestamps with daylight-saving transitions, converted to UTC. During the repeated fall-back hour, the occurrence closest to ingestion time is used because the current-interval CSV does not carry a fold indicator."),
        );
        properties.insert("locationName".into(), json!(profile.label));
        properties.insert("isEventLocation".into(), json!(false));
        properties.insert(
            "geographicMeaning".into(),
            json!("Coordinates are approximate load-zone, hub, or interface reference points because ISO-NE zonal prices are electrical market aggregates rather than point assets."),
        );
        if let Some(keys) = properties
            .get("correlationKeys")
            .and_then(Value::as_array)
            .cloned()
        {
            let mut keys = keys;
            keys.push(json!("energy:isone-power"));
            keys.push(json!("market:us-energy"));
            keys.push(json!("commodity:natural-gas"));
            keys.push(json!(format!("power-zone:isone-{}", profile.slug)));
            properties.insert("correlationKeys".into(), json!(keys));
        }
        entity.properties = properties;
        entities.push(entity);
    }
    entities
}

struct ContingencyInterfaceProfile {
    interface_name: &'static str,
    slug: &'static str,
    label: &'static str,
    latitude: f64,
    longitude: f64,
}

const CONTINGENCY_INTERFACES: &[ContingencyInterfaceProfile] = &[
    ContingencyInterfaceProfile {
        interface_name: "Millstone 3",
        slug: "millstone-3",
        label: "Millstone 3 Single-Source Contingency Interface",
        latitude: 41.310,
        longitude: -72.168,
    },
    ContingencyInterfaceProfile {
        interface_name: "NY Central-East",
        slug: "ny-central-east",
        label: "New York Central-East Contingency Interface",
        latitude: 42.500,
        longitude: -73.700,
    },
    ContingencyInterfaceProfile {
        interface_name: "NY Oakdale 230KV",
        slug: "ny-oakdale-230kv",
        label: "New York Oakdale 230 kV Contingency Interface",
        latitude: 41.000,
        longitude: -73.050,
    },
    ContingencyInterfaceProfile {
        interface_name: "NY Oakdale 345KV",
        slug: "ny-oakdale-345kv",
        label: "New York Oakdale 345 kV Contingency Interface",
        latitude: 41.000,
        longitude: -73.050,
    },
    ContingencyInterfaceProfile {
        interface_name: "NY Rochester 345KV",
        slug: "ny-rochester-345kv",
        label: "New York Rochester 345 kV Contingency Interface",
        latitude: 43.150,
        longitude: -77.600,
    },
    ContingencyInterfaceProfile {
        interface_name: "PJM 5004/5005",
        slug: "pjm-5004-5005",
        label: "PJM 5004/5005 Contingency Interface",
        latitude: 41.000,
        longitude: -74.500,
    },
    ContingencyInterfaceProfile {
        interface_name: "PJM Central",
        slug: "pjm-central",
        label: "PJM Central Contingency Interface",
        latitude: 40.300,
        longitude: -74.800,
    },
    ContingencyInterfaceProfile {
        interface_name: "PJM East",
        slug: "pjm-east",
        label: "PJM East Contingency Interface",
        latitude: 40.700,
        longitude: -74.200,
    },
    ContingencyInterfaceProfile {
        interface_name: "PJM West",
        slug: "pjm-west",
        label: "PJM West Contingency Interface",
        latitude: 40.500,
        longitude: -75.500,
    },
    ContingencyInterfaceProfile {
        interface_name: "Seabrook",
        slug: "seabrook",
        label: "Seabrook Single-Source Contingency Interface",
        latitude: 42.898,
        longitude: -70.851,
    },
];

#[derive(Clone, Copy)]
struct ContingencyRow {
    timestamp: DateTime<Utc>,
    actual_margin: Option<f64>,
    authorized_margin: Option<f64>,
    base_limit: Option<f64>,
    single_source_contingency: Option<f64>,
    lowest_limit: Option<f64>,
    phase_ii_rt_flow: Option<f64>,
}

fn contingency_margin_state(actual_margin: Option<f64>) -> &'static str {
    match actual_margin {
        Some(margin) if margin <= 0.0 => "contingency-margin-exhausted",
        Some(margin) if margin <= 100.0 => "critical-contingency-margin",
        Some(margin) if margin <= 500.0 => "tight-contingency-margin",
        Some(_) => "adequate-contingency-margin",
        None => "contingency-margin-unavailable",
    }
}

pub fn parse_isone_single_source_contingency(
    bytes: &[u8],
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
) -> Vec<GeoEntity> {
    if !valid_coordinates(context.latitude, context.longitude) || limit == 0 {
        return vec![];
    }
    let Ok(text) = std::str::from_utf8(bytes) else {
        return vec![];
    };
    let mut rows = HashMap::<String, Vec<ContingencyRow>>::new();
    for line in text.lines() {
        if !line.starts_with("D,") && !line.starts_with("\"D\",") {
            continue;
        }
        let fields = line.split(',').collect::<Vec<_>>();
        if fields.len() < 8 {
            continue;
        }
        let fields = fields
            .iter()
            .map(|value| value.trim().trim_matches('"'))
            .collect::<Vec<_>>();
        let interface_name = fields[1].to_owned();
        let Some(timestamp) = parse_eastern_time(fields[2]) else {
            continue;
        };
        rows.entry(interface_name)
            .or_default()
            .push(ContingencyRow {
                timestamp,
                actual_margin: number(fields.get(3).copied()),
                authorized_margin: number(fields.get(4).copied()),
                base_limit: number(fields.get(5).copied()),
                single_source_contingency: number(fields.get(6).copied()),
                lowest_limit: number(fields.get(7).copied()),
                phase_ii_rt_flow: number(fields.get(8).copied()),
            });
    }
    let latest_timestamp = rows.values().flatten().map(|row| row.timestamp).max();
    let Some(latest_timestamp) = latest_timestamp else {
        return vec![];
    };
    let latest_market_date = latest_timestamp.with_timezone(&New_York).date_naive();
    let mut selected = Vec::new();
    for profile in CONTINGENCY_INTERFACES {
        let Some(series) = rows.get(profile.interface_name) else {
            continue;
        };
        let Some(latest) = series
            .iter()
            .copied()
            .filter(|row| row.timestamp == latest_timestamp)
            .last()
        else {
            continue;
        };
        let operating_series = series
            .iter()
            .copied()
            .filter(|row| {
                row.timestamp.with_timezone(&New_York).date_naive() == latest_market_date
                    && row.timestamp <= latest_timestamp
            })
            .collect::<Vec<_>>();
        selected.push((profile, latest, operating_series));
    }
    let actual_margins = selected
        .iter()
        .filter_map(|(_, row, _)| row.actual_margin)
        .collect::<Vec<_>>();
    let cross_low = actual_margins.iter().copied().reduce(f64::min);
    let cross_high = actual_margins.iter().copied().reduce(f64::max);
    let cross_midpoint = cross_low
        .zip(cross_high)
        .map(|(low, high)| (low + high) / 2.0);
    let mut entities = Vec::new();
    for (profile, latest, series) in selected.into_iter().take(limit) {
        let margins = series
            .iter()
            .filter_map(|row| row.actual_margin)
            .collect::<Vec<_>>();
        let operating_low = margins.iter().copied().reduce(f64::min);
        let operating_high = margins.iter().copied().reduce(f64::max);
        let operating_midpoint = operating_low
            .zip(operating_high)
            .map(|(low, high)| (low + high) / 2.0);
        let margin_change_30m = latest.actual_margin.and_then(|latest_margin| {
            series
                .iter()
                .filter(|row| row.timestamp <= latest.timestamp - chrono::Duration::minutes(30))
                .filter_map(|row| row.actual_margin)
                .last()
                .map(|prior| latest_margin - prior)
        });
        let range_position = operating_low.zip(operating_high).and_then(|(low, high)| {
            latest.actual_margin.and_then(|margin| {
                let range = high - low;
                (range > 0.0).then_some((margin - low) / range)
            })
        });
        let stress_state = contingency_margin_state(latest.actual_margin);
        let authorized_ratio =
            latest
                .actual_margin
                .zip(latest.authorized_margin)
                .and_then(|(actual, authorized)| {
                    (authorized.abs() > 0.0).then_some(actual / authorized)
                });
        let mut entity = entity_with_context(
            format!("isone-ssc-{}", profile.slug),
            plugin_id,
            context,
            latest.timestamp,
            profile.label.to_owned(),
        );
        entity.latitude = profile.latitude;
        entity.longitude = profile.longitude;
        let mut properties = shared_correlation_properties(context);
        properties.insert("newsCategory".into(), json!("power-grid-stress"));
        properties.insert(
            "market".into(),
            json!("ISO-NE transmission contingency monitoring"),
        );
        properties.insert("interfaceName".into(), json!(profile.interface_name));
        properties.insert("interfaceLabel".into(), json!(profile.label));
        properties.insert("actualMarginMw".into(), json!(latest.actual_margin));
        properties.insert("authorizedMarginMw".into(), json!(latest.authorized_margin));
        properties.insert("baseLimitMw".into(), json!(latest.base_limit));
        properties.insert(
            "singleSourceContingencyMw".into(),
            json!(latest.single_source_contingency),
        );
        properties.insert("lowestLimitMw".into(), json!(latest.lowest_limit));
        properties.insert(
            "phaseIiRealTimeFlowMw".into(),
            json!(latest.phase_ii_rt_flow),
        );
        properties.insert(
            "actualToAuthorizedMarginRatio".into(),
            json!(authorized_ratio),
        );
        properties.insert("marginChange30mMw".into(), json!(margin_change_30m));
        properties.insert("operatingDayLowMw".into(), json!(operating_low));
        properties.insert("operatingDayHighMw".into(), json!(operating_high));
        properties.insert("operatingDayMidpointMw".into(), json!(operating_midpoint));
        properties.insert("operatingDayRangePosition".into(), json!(range_position));
        properties.insert("crossInterfaceMarginLowMw".into(), json!(cross_low));
        properties.insert("crossInterfaceMarginHighMw".into(), json!(cross_high));
        properties.insert(
            "crossInterfaceMarginMidpointMw".into(),
            json!(cross_midpoint),
        );
        properties.insert("contingencyStressState".into(), json!(stress_state));
        properties.insert(
            "keyLevels".into(),
            json!([
                {"type":"margin-exhaustion","label":"Zero actual contingency margin","value":0.0,"unit":"MW"},
                {"type":"critical-margin","label":"Critical contingency margin threshold","value":100.0,"unit":"MW"},
                {"type":"tight-margin","label":"Tight contingency margin threshold","value":500.0,"unit":"MW"},
                {"type":"operating-day-low","label":"Operating-day actual margin low","value":operating_low,"unit":"MW"},
                {"type":"operating-day-midpoint","label":"Operating-day actual margin midpoint","value":operating_midpoint,"unit":"MW"},
                {"type":"operating-day-high","label":"Operating-day actual margin high","value":operating_high,"unit":"MW"}
            ]),
        );
        properties.insert(
            "marketStructureAnalysis".into(),
            json!({
                "alias":"MSA",
                "scope":"ISO-NE current operating-day single-source contingency margins",
                "trendState":stress_state,
                "supportLevel":operating_low,
                "resistanceLevel":operating_high,
                "midpointLevel":operating_midpoint,
                "rangePosition":range_position,
                "momentum30mMw":margin_change_30m,
                "crossInterfaceMarginLowMw":cross_low,
                "crossInterfaceMarginHighMw":cross_high,
                "interpretation":"Lower actual contingency margin indicates less room before a monitored interface reaches its contingency limit; the 0, 100, and 500 MW levels are analytical stress references rather than ISO-NE violation thresholds."
            }),
        );
        properties.insert(
            "marginSemantics".into(),
            json!("Actual, authorized, base, contingency, lowest-limit, and Phase II flow values are exposed in ISO-NE source-native orientation. Exact enforcement semantics can vary by interface, so derived stress states are analytical aids rather than operator reliability determinations."),
        );
        properties.insert(
            "timestampMeaning".into(),
            json!("ISO-NE Local Time values are America/New_York market-local timestamps with daylight-saving transitions, converted to UTC."),
        );
        properties.insert("locationName".into(), json!(profile.label));
        properties.insert("isEventLocation".into(), json!(false));
        properties.insert(
            "geographicMeaning".into(),
            json!("Coordinates are approximate interface, substation, or plant reference points because ISO-NE contingency interfaces are electrical constraints rather than point assets."),
        );
        if let Some(keys) = properties
            .get("correlationKeys")
            .and_then(Value::as_array)
            .cloned()
        {
            let mut keys = keys;
            keys.push(json!("energy:isone-power"));
            keys.push(json!("market:us-energy"));
            keys.push(json!("commodity:natural-gas"));
            keys.push(json!(format!("power-interface:isone-{}", profile.slug)));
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
            latitude: 42.36,
            longitude: -71.06,
            anchor_label: "New England power market".into(),
            theme: "power-markets".into(),
            asset_class: "energy".into(),
            keywords: vec![],
            related_layers: vec![],
        }
    }

    #[test]
    fn parses_selected_hub_zone_and_interface_lmps() {
        let payload = br#"C,Five-Minute prelim Locational Marginal Prices
H,Location ID,Local Time,Energy Component,Congestion Component,Loss Component,LMP
H,Label,Time,$/MWh,$/MWh,$/MWh,$/MWh
D,321,2026-11-28 15:20:00,53.71,0.0,-1.04,52.67
D,4000,2026-11-28 15:20:00,53.71,0.0,0.17,53.88
D,4008,2026-11-28 15:20:00,53.71,0.0,0.9,54.61
D,4011,2026-11-28 15:20:00,53.71,0.0,-1.94,51.77
T,5 lines
"#;
        let entities = parse_isone_fiveminute_lmp(payload, "test", &ctx(), 15);
        assert_eq!(entities.len(), 3);
        let hub = entities
            .iter()
            .find(|entity| entity.properties["locationId"] == json!(4000))
            .unwrap();
        assert_eq!(hub.properties["lmpUsdMwh"], json!(53.88));
        let spread = hub.properties["crossLocationSpreadUsdMwh"]
            .as_f64()
            .unwrap();
        assert!((spread - 2.84).abs() < 1e-9);
        assert_eq!(hub.timestamp.to_rfc3339(), "2026-11-28T20:20:00+00:00");
        let roseton = entities
            .iter()
            .find(|entity| entity.properties["locationId"] == json!(4011))
            .unwrap();
        let basis = roseton.properties["basisToInternalHubUsdMwh"]
            .as_f64()
            .unwrap();
        assert!((basis + 2.11).abs() < 1e-9);
    }
    #[test]
    fn parses_latest_single_source_contingency_interfaces() {
        let payload = br#"C,Single-Source Contingency Report
H,Interface Name,Local Time,Actual Margin,Authorized Margin,Base Limit,Single-Source Contingency,Lowest Limit,Phase II RT Flow
H,Label,Time,MW,MW,MW,MW,MW,MW
"D","Millstone 3","11/28/2026 15:20:30","25.0","100.0","0.0","868.0","-2000.0","423.0"
"D",NY Central-East,11/28/2026 15:20:30,650.0,9999.0,0.0,-5874.0,-2000.0,423.0
"D",PJM Central,11/28/2026 15:20:30,1200.0,600.0,1400.0,-2000.0,-2000.0,423.0
T,5 lines
"#;
        let entities = parse_isone_single_source_contingency(payload, "test", &ctx(), 10);
        assert_eq!(entities.len(), 3);
        let millstone = entities
            .iter()
            .find(|entity| entity.properties["interfaceName"] == json!("Millstone 3"))
            .unwrap();
        assert_eq!(millstone.properties["actualMarginMw"], json!(25.0));
        assert_eq!(
            millstone.properties["contingencyStressState"],
            json!("critical-contingency-margin")
        );
        assert_eq!(
            millstone.timestamp.to_rfc3339(),
            "2026-11-28T20:20:30+00:00"
        );
    }
}
