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

fn parse_eastern_naive(value: &str) -> Option<NaiveDateTime> {
    let value = value.trim();
    NaiveDateTime::parse_from_str(value, "%Y-%m-%d %H:%M:%S")
        .or_else(|_| NaiveDateTime::parse_from_str(value, "%m/%d/%Y %H:%M:%S"))
        .ok()
}

fn parse_eastern_time(value: &str) -> Option<DateTime<Utc>> {
    let naive = parse_eastern_naive(value)?;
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

fn parse_eastern_time_fold(value: &str, repeated_hour: bool) -> Option<DateTime<Utc>> {
    let naive = parse_eastern_naive(value)?;
    match New_York.from_local_datetime(&naive) {
        chrono::LocalResult::Single(timestamp) => Some(timestamp.with_timezone(&Utc)),
        chrono::LocalResult::Ambiguous(first, second) => {
            let first = first.with_timezone(&Utc);
            let second = second.with_timezone(&Utc);
            Some(if repeated_hour {
                first.max(second)
            } else {
                first.min(second)
            })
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
                .filter(|row| {
                    let age = latest.timestamp - chrono::Duration::minutes(30) - row.timestamp;
                    age >= chrono::Duration::zero() && age <= chrono::Duration::minutes(5)
                })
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

struct TransferCapabilityProfile {
    column_prefix: &'static str,
    slug: &'static str,
    label: &'static str,
    latitude: f64,
    longitude: f64,
}

const TRANSFER_CAPABILITY_INTERFACES: &[TransferCapabilityProfile] = &[
    TransferCapabilityProfile {
        column_prefix: "New York North",
        slug: "new-york-north",
        label: "ISO-NE New York North Transfer Capability",
        latitude: 42.650,
        longitude: -73.750,
    },
    TransferCapabilityProfile {
        column_prefix: "New York Northport",
        slug: "new-york-northport",
        label: "ISO-NE New York Northport Transfer Capability",
        latitude: 40.900,
        longitude: -73.350,
    },
    TransferCapabilityProfile {
        column_prefix: "New York Cross Sound Cable",
        slug: "new-york-cross-sound-cable",
        label: "ISO-NE Cross Sound Cable Transfer Capability",
        latitude: 41.100,
        longitude: -72.850,
    },
    TransferCapabilityProfile {
        column_prefix: "New Brunswick",
        slug: "new-brunswick",
        label: "ISO-NE New Brunswick Transfer Capability",
        latitude: 46.500,
        longitude: -67.300,
    },
    TransferCapabilityProfile {
        column_prefix: "HydroQuebec Highgate",
        slug: "hydroquebec-highgate",
        label: "ISO-NE Hydro-Quebec Highgate Transfer Capability",
        latitude: 44.980,
        longitude: -72.800,
    },
    TransferCapabilityProfile {
        column_prefix: "HydroQuebec Phase II",
        slug: "hydroquebec-phase-ii",
        label: "ISO-NE Hydro-Quebec Phase II Transfer Capability",
        latitude: 45.000,
        longitude: -73.000,
    },
    TransferCapabilityProfile {
        column_prefix: "HydroQuebec New England Clean Energy Connect",
        slug: "hydroquebec-necec",
        label: "ISO-NE Hydro-Quebec NECEC Transfer Capability",
        latitude: 45.250,
        longitude: -70.300,
    },
];

#[derive(Clone, Copy)]
struct TransferCapabilityRow {
    timestamp: DateTime<Utc>,
    import_limit: Option<f64>,
    export_limit: Option<f64>,
}

fn parse_isone_report_date(value: &str) -> Option<chrono::NaiveDate> {
    let value = value.trim();
    chrono::NaiveDate::parse_from_str(value, "%m/%d/%Y")
        .or_else(|_| chrono::NaiveDate::parse_from_str(value, "%Y-%m-%d"))
        .ok()
}

fn parse_transfer_capability_time(date: &str, hour_ending: &str) -> Option<DateTime<Utc>> {
    let date = parse_isone_report_date(date)?;
    let repeated_hour = hour_ending.trim().ends_with('X');
    let hour = hour_ending
        .trim()
        .trim_end_matches('X')
        .parse::<u32>()
        .ok()?;
    if !(1..=24).contains(&hour) {
        return None;
    }
    let naive = date.and_hms_opt(0, 0, 0)? + chrono::Duration::hours(i64::from(hour));
    let fall_back_day = matches!(
        New_York.from_local_datetime(&date.and_hms_opt(1, 30, 0)?),
        chrono::LocalResult::Ambiguous(_, _)
    );
    if fall_back_day && hour == 2 {
        let standard_time = match New_York.from_local_datetime(&naive) {
            chrono::LocalResult::Single(timestamp) => timestamp.with_timezone(&Utc),
            chrono::LocalResult::Ambiguous(first, second) => {
                first.with_timezone(&Utc).max(second.with_timezone(&Utc))
            }
            chrono::LocalResult::None => return None,
        };
        return Some(if repeated_hour {
            standard_time
        } else {
            standard_time - chrono::Duration::hours(1)
        });
    }
    match New_York.from_local_datetime(&naive) {
        chrono::LocalResult::Single(timestamp) => Some(timestamp.with_timezone(&Utc)),
        chrono::LocalResult::Ambiguous(first, second) => {
            let first = first.with_timezone(&Utc);
            let second = second.with_timezone(&Utc);
            Some(if repeated_hour {
                first.max(second)
            } else {
                first.min(second)
            })
        }
        chrono::LocalResult::None => (1..=120).find_map(|minutes| {
            match New_York.from_local_datetime(&(naive + chrono::Duration::minutes(minutes))) {
                chrono::LocalResult::Single(timestamp) => Some(timestamp.with_timezone(&Utc)),
                _ => None,
            }
        }),
    }
}

fn transfer_capability_state(import_limit: Option<f64>, export_limit: Option<f64>) -> &'static str {
    match (import_limit, export_limit) {
        (Some(import), Some(export)) if import <= 0.0 && export <= 0.0 => "no-transfer-capability",
        (Some(import), _) if import <= 100.0 => "limited-import-capability",
        (_, Some(export)) if export <= 100.0 => "limited-export-capability",
        (Some(_), Some(_)) => "transfer-capability-available",
        _ => "transfer-capability-incomplete",
    }
}

pub fn parse_isone_transfer_capability(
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
    let mut lines = text.lines();
    let Some(header) = lines.find(|line| line.starts_with("\"H\",") || line.starts_with("H,"))
    else {
        return vec![];
    };
    let headers = header
        .split(',')
        .map(|value| value.trim().trim_matches('"').trim())
        .collect::<Vec<_>>();
    let mut interface_rows = HashMap::<String, Vec<TransferCapabilityRow>>::new();
    for line in lines {
        if !line.starts_with("D,") && !line.starts_with("\"D\",") {
            continue;
        }
        let fields = line
            .split(',')
            .map(|value| value.trim().trim_matches('"'))
            .collect::<Vec<_>>();
        if fields.len() < 4 {
            continue;
        }
        for profile in TRANSFER_CAPABILITY_INTERFACES {
            let import_header = format!("{} Import Limit MW", profile.column_prefix);
            let export_header = format!("{} Export Limit MW", profile.column_prefix);
            let Some(import_index) = headers.iter().position(|value| *value == import_header)
            else {
                continue;
            };
            let Some(export_index) = headers.iter().position(|value| *value == export_header)
            else {
                continue;
            };
            let Some(timestamp) = parse_transfer_capability_time(fields[1], fields[2]) else {
                continue;
            };
            interface_rows
                .entry(profile.slug.to_owned())
                .or_default()
                .push(TransferCapabilityRow {
                    timestamp,
                    import_limit: number(fields.get(import_index).copied()),
                    export_limit: number(fields.get(export_index).copied()),
                });
        }
    }
    let now = Utc::now();
    let mut entities = Vec::new();
    for profile in TRANSFER_CAPABILITY_INTERFACES {
        let Some(series) = interface_rows.get(profile.slug) else {
            continue;
        };
        let Some(latest) = series
            .iter()
            .copied()
            .filter(|row| row.timestamp > now)
            .min_by_key(|row| row.timestamp)
            .or_else(|| series.iter().copied().last())
        else {
            continue;
        };
        let import_values = series
            .iter()
            .filter_map(|row| row.import_limit)
            .collect::<Vec<_>>();
        let export_values = series
            .iter()
            .filter_map(|row| row.export_limit)
            .collect::<Vec<_>>();
        let import_low = import_values.iter().copied().reduce(f64::min);
        let import_high = import_values.iter().copied().reduce(f64::max);
        let export_low = export_values.iter().copied().reduce(f64::min);
        let export_high = export_values.iter().copied().reduce(f64::max);
        let import_midpoint = import_low
            .zip(import_high)
            .map(|(low, high)| (low + high) / 2.0);
        let export_midpoint = export_low
            .zip(export_high)
            .map(|(low, high)| (low + high) / 2.0);
        let import_range_position = import_low.zip(import_high).and_then(|(low, high)| {
            latest.import_limit.and_then(|value| {
                let range = high - low;
                (range > 0.0).then_some((value - low) / range)
            })
        });
        let export_range_position = export_low.zip(export_high).and_then(|(low, high)| {
            latest.export_limit.and_then(|value| {
                let range = high - low;
                (range > 0.0).then_some((value - low) / range)
            })
        });
        let state = transfer_capability_state(latest.import_limit, latest.export_limit);
        let mut entity = entity_with_context(
            format!("isone-ttc-{}", profile.slug),
            plugin_id,
            context,
            latest.timestamp,
            profile.label.to_owned(),
        );
        entity.latitude = profile.latitude;
        entity.longitude = profile.longitude;
        let mut properties = shared_correlation_properties(context);
        properties.insert("newsCategory".into(), json!("power-transmission"));
        properties.insert("market".into(), json!("ISO-NE transfer capability"));
        properties.insert("interfaceName".into(), json!(profile.column_prefix));
        properties.insert("interfaceLabel".into(), json!(profile.label));
        properties.insert("hourEndingImportLimitMw".into(), json!(latest.import_limit));
        properties.insert("hourEndingExportLimitMw".into(), json!(latest.export_limit));
        properties.insert("operatingDayImportLowMw".into(), json!(import_low));
        properties.insert("operatingDayImportHighMw".into(), json!(import_high));
        properties.insert(
            "operatingDayImportMidpointMw".into(),
            json!(import_midpoint),
        );
        properties.insert("operatingDayExportLowMw".into(), json!(export_low));
        properties.insert("operatingDayExportHighMw".into(), json!(export_high));
        properties.insert(
            "operatingDayExportMidpointMw".into(),
            json!(export_midpoint),
        );
        properties.insert("importRangePosition".into(), json!(import_range_position));
        properties.insert("exportRangePosition".into(), json!(export_range_position));
        properties.insert("transferCapabilityState".into(), json!(state));
        properties.insert(
            "keyLevels".into(),
            json!([
                {"type":"zero-capability","label":"No transfer capability","value":0.0,"unit":"MW"},
                {"type":"limited-capability-reference","label":"Limited capability analytical threshold","value":100.0,"unit":"MW"},
                {"type":"import-day-low","label":"Operating-day import capability low","value":import_low,"unit":"MW"},
                {"type":"import-day-high","label":"Operating-day import capability high","value":import_high,"unit":"MW"},
                {"type":"export-day-low","label":"Operating-day export capability low","value":export_low,"unit":"MW"},
                {"type":"export-day-high","label":"Operating-day export capability high","value":export_high,"unit":"MW"}
            ]),
        );
        properties.insert(
            "marketStructureAnalysis".into(),
            json!({
                "alias":"MSA",
                "scope":"ISO-NE operating-day hourly total transfer capability",
                "trendState":state,
                "supportLevel":import_low,
                "resistanceLevel":import_high,
                "midpointLevel":import_midpoint,
                "rangePosition":import_range_position,
                "exportSupportLevel":export_low,
                "exportResistanceLevel":export_high,
                "interpretation":"Transfer capability defines the maximum interchange envelope across each external seam; low or zero capability can amplify price separation and power-spread volatility. These are capability limits rather than measured flows or utilization."
            }),
        );
        properties.insert(
            "capabilitySemantics".into(),
            json!("ISO-NE labels directional columns as import/export limits. This source exposes them source-natively and does not infer real-time flow or utilization because the report contains capability limits only."),
        );
        properties.insert(
            "timestampMeaning".into(),
            json!("ISO-NE hourly capability rows are keyed by America/New_York hour-ending and converted to UTC; the entity uses the current or next hour-ending row in the operating-day report."),
        );
        properties.insert("locationName".into(), json!(profile.label));
        properties.insert("isEventLocation".into(), json!(false));
        properties.insert(
            "geographicMeaning".into(),
            json!("Coordinates are approximate external-interface reference points because total transfer capability is an electrical seam aggregate rather than a point asset."),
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
        if entities.len() >= limit {
            break;
        }
    }
    entities
}

#[derive(Clone, Copy)]
struct SystemLoadRow {
    timestamp: DateTime<Utc>,
    total_load: f64,
    native_load: Option<f64>,
    asset_related_load: Option<f64>,
    total_load_with_estimated_solar: Option<f64>,
    native_load_with_estimated_solar: Option<f64>,
}

pub fn parse_isone_fiveminute_system_load(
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
    let mut rows = Vec::new();
    let mut ambiguous_load_rows = HashMap::new();
    for line in text.lines() {
        if !line.starts_with("D,") && !line.starts_with("\"D\",") {
            continue;
        }
        let fields = line
            .split(',')
            .map(|value| value.trim().trim_matches('"').trim())
            .collect::<Vec<_>>();
        if fields.len() < 3 {
            continue;
        }
        let Some(naive) = parse_eastern_naive(fields[1]) else {
            continue;
        };
        let occurrence = ambiguous_load_rows.entry(naive).or_insert(0);
        let repeated_hour = *occurrence > 0;
        *occurrence += 1;
        let Some(timestamp) = parse_eastern_time_fold(fields[1], repeated_hour) else {
            continue;
        };
        let Some(total_load) = number(fields.get(2).copied()) else {
            continue;
        };
        rows.push(SystemLoadRow {
            timestamp,
            total_load,
            native_load: number(fields.get(3).copied()),
            asset_related_load: number(fields.get(4).copied()),
            total_load_with_estimated_solar: number(fields.get(5).copied()),
            native_load_with_estimated_solar: number(fields.get(6).copied()),
        });
    }
    rows.sort_by_key(|row| row.timestamp);
    let Some(latest) = rows.last().copied() else {
        return vec![];
    };
    let rolling_rows = rows.clone();
    let latest_market_date = latest.timestamp.with_timezone(&New_York).date_naive();
    rows.retain(|row| {
        row.timestamp.with_timezone(&New_York).date_naive() == latest_market_date
            && row.timestamp <= latest.timestamp
    });
    let values = rows.iter().map(|row| row.total_load).collect::<Vec<_>>();
    let low = values.iter().copied().reduce(f64::min);
    let high = values.iter().copied().reduce(f64::max);
    let midpoint = low.zip(high).map(|(low, high)| (low + high) / 2.0);
    let average = (!values.is_empty()).then_some(values.iter().sum::<f64>() / values.len() as f64);
    let first = rows.first().map(|row| row.total_load);
    let change = first.map(|first| latest.total_load - first);
    let change_pct =
        first.and_then(|first| (first != 0.0).then_some((latest.total_load - first) / first.abs()));
    let change_30m = rolling_rows
        .iter()
        .filter(|row| row.timestamp <= latest.timestamp - chrono::Duration::minutes(30))
        .last()
        .map(|row| latest.total_load - row.total_load);
    let change_60m = rolling_rows
        .iter()
        .filter(|row| row.timestamp <= latest.timestamp - chrono::Duration::hours(1))
        .last()
        .map(|row| latest.total_load - row.total_load);
    let range_position = low.zip(high).and_then(|(low, high)| {
        let range = high - low;
        (range > 0.0).then_some((latest.total_load - low) / range)
    });
    let trend = match change_60m.or(change) {
        Some(change) if change >= 500.0 => "load-rising-strongly",
        Some(change) if change >= 100.0 => "load-rising",
        Some(change) if change <= -500.0 => "load-falling-strongly",
        Some(change) if change <= -100.0 => "load-falling",
        Some(_) => "load-range-bound",
        None => "insufficient-load-history",
    };
    let mut entity = entity_with_context(
        "isone-system-load".to_owned(),
        plugin_id,
        context,
        latest.timestamp,
        "ISO-NE Real-Time System Load".to_owned(),
    );
    let mut properties = shared_correlation_properties(context);
    properties.insert("newsCategory".into(), json!("power-demand"));
    properties.insert(
        "market".into(),
        json!("ISO-NE real-time electricity demand"),
    );
    properties.insert("latestTotalLoadMw".into(), json!(latest.total_load));
    properties.insert("nativeLoadMw".into(), json!(latest.native_load));
    properties.insert(
        "assetRelatedLoadMw".into(),
        json!(latest.asset_related_load),
    );
    properties.insert(
        "totalLoadWithEstimatedSolarMw".into(),
        json!(latest.total_load_with_estimated_solar),
    );
    properties.insert(
        "nativeLoadWithEstimatedSolarMw".into(),
        json!(latest.native_load_with_estimated_solar),
    );
    properties.insert("operatingDayLowMw".into(), json!(low));
    properties.insert("operatingDayHighMw".into(), json!(high));
    properties.insert("operatingDayMidpointMw".into(), json!(midpoint));
    properties.insert("operatingDayAverageMw".into(), json!(average));
    properties.insert("operatingDayChangeMw".into(), json!(change));
    properties.insert("operatingDayChangePct".into(), json!(change_pct));
    properties.insert("loadChange30mMw".into(), json!(change_30m));
    properties.insert("loadChange60mMw".into(), json!(change_60m));
    properties.insert("operatingDayRangePosition".into(), json!(range_position));
    properties.insert("loadTrendState".into(), json!(trend));
    properties.insert("observationCount".into(), json!(rows.len()));
    properties.insert(
        "keyLevels".into(),
        json!([
            {"type":"operating-day-low","label":"Operating-day total load low","value":low,"unit":"MW"},
            {"type":"operating-day-midpoint","label":"Operating-day total load midpoint","value":midpoint,"unit":"MW"},
            {"type":"operating-day-high","label":"Operating-day total load high","value":high,"unit":"MW"},
            {"type":"latest-load","label":"Latest five-minute total load","value":latest.total_load,"unit":"MW"}
        ]),
    );
    properties.insert(
        "marketStructureAnalysis".into(),
        json!({
            "alias":"MSA",
            "scope":"ISO-NE current operating-day five-minute total system load",
            "trendState":trend,
            "supportLevel":low,
            "resistanceLevel":high,
            "midpointLevel":midpoint,
            "rangePosition":range_position,
            "momentum30mMw":change_30m,
            "momentum60mMw":change_60m,
            "interpretation":"Rising load toward the operating-day high increases scarcity and power-price upside risk, while rapid load declines can soften real-time prices and ancillary-service stress."
        }),
    );
    properties.insert(
        "loadDefinitions".into(),
        json!("ISO-NE reports total, native, asset-related, and estimated-solar-inclusive load columns source-natively. Estimated behind-the-meter solar is not itself metered system demand and should not be subtracted from the source-native total without explicit modeling."),
    );
    properties.insert(
        "timestampMeaning".into(),
        json!("ISO-NE Date/Time values are America/New_York market-local five-minute interval starts, converted to UTC."),
    );
    properties.insert("locationName".into(), json!(context.anchor_label));
    properties.insert("locationType".into(), json!("power-system-demand-monitor"));
    properties.insert("isEventLocation".into(), json!(false));
    properties.insert(
        "geographicMeaning".into(),
        json!("Entity is anchored to the ISO-NE market operations area because system load is an electrical-market aggregate rather than a physical point asset."),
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
        keys.push(json!("theme:grid-stress"));
        properties.insert("correlationKeys".into(), json!(keys));
    }
    entity.properties = properties;
    vec![entity]
}

#[derive(Clone, Copy)]
struct ZonalLoadRow {
    timestamp: DateTime<Utc>,
    native_load: f64,
    behind_meter_solar: Option<f64>,
}

pub fn parse_isone_zonal_load(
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
    let mut rows = HashMap::<u32, Vec<ZonalLoadRow>>::new();
    let mut ambiguous_rows = HashMap::new();
    for line in text.lines() {
        if !line.starts_with("D,") && !line.starts_with("\"D\",") {
            continue;
        }
        let fields = line
            .split(',')
            .map(|value| value.trim().trim_matches('"').trim())
            .collect::<Vec<_>>();
        if fields.len() < 5 {
            continue;
        }
        let Some(naive) = parse_eastern_naive(fields[1]) else {
            continue;
        };
        let Some(zone_id) = fields[2].parse::<u32>().ok() else {
            continue;
        };
        let occurrence = ambiguous_rows.entry((naive, zone_id)).or_insert(0);
        let repeated_hour = *occurrence > 0;
        *occurrence += 1;
        let Some(timestamp) = parse_eastern_time_fold(fields[1], repeated_hour) else {
            continue;
        };
        let Some(native_load) = number(fields.get(4).copied()) else {
            continue;
        };
        rows.entry(zone_id).or_default().push(ZonalLoadRow {
            timestamp,
            native_load,
            behind_meter_solar: number(fields.get(5).copied()),
        });
    }
    let Some(latest_timestamp) = rows.values().flatten().map(|row| row.timestamp).max() else {
        return vec![];
    };
    let latest_market_date = latest_timestamp.with_timezone(&New_York).date_naive();
    let mut selected = Vec::new();
    for profile in LOCATIONS
        .iter()
        .filter(|profile| profile.location_type == "load-zone")
    {
        let Some(series) = rows.get_mut(&profile.location_id) else {
            continue;
        };
        series.sort_by_key(|row| row.timestamp);
        let rolling_rows = series.clone();
        series.retain(|row| {
            row.timestamp.with_timezone(&New_York).date_naive() == latest_market_date
                && row.timestamp <= latest_timestamp
        });
        let Some(latest) = series
            .iter()
            .copied()
            .filter(|row| row.timestamp == latest_timestamp)
            .last()
        else {
            continue;
        };
        selected.push((profile, latest, series.clone(), rolling_rows));
    }
    let latest_values = selected
        .iter()
        .map(|(_, row, _, _)| row.native_load)
        .collect::<Vec<_>>();
    let cross_low = latest_values.iter().copied().reduce(f64::min);
    let cross_high = latest_values.iter().copied().reduce(f64::max);
    let cross_midpoint = cross_low
        .zip(cross_high)
        .map(|(low, high)| (low + high) / 2.0);
    let total_load = (!latest_values.is_empty()).then_some(latest_values.iter().sum::<f64>());
    let mut entities = Vec::new();
    for (profile, latest, series, rolling_rows) in selected.into_iter().take(limit) {
        let values = series.iter().map(|row| row.native_load).collect::<Vec<_>>();
        let low = values.iter().copied().reduce(f64::min);
        let high = values.iter().copied().reduce(f64::max);
        let midpoint = low.zip(high).map(|(low, high)| (low + high) / 2.0);
        let average =
            (!values.is_empty()).then_some(values.iter().sum::<f64>() / values.len() as f64);
        let change_30m = rolling_rows
            .iter()
            .filter(|row| row.timestamp <= latest.timestamp - chrono::Duration::minutes(30))
            .last()
            .map(|row| latest.native_load - row.native_load);
        let change_60m = rolling_rows
            .iter()
            .filter(|row| {
                let age = latest.timestamp - chrono::Duration::hours(1) - row.timestamp;
                age >= chrono::Duration::zero() && age <= chrono::Duration::minutes(5)
            })
            .last()
            .map(|row| latest.native_load - row.native_load);
        let range_position = low.zip(high).and_then(|(low, high)| {
            let range = high - low;
            (range > 0.0).then_some((latest.native_load - low) / range)
        });
        let share = total_load.map(|total| latest.native_load / total);
        let trend = match change_60m {
            Some(change) if change >= 100.0 => "zonal-load-rising-strongly",
            Some(change) if change >= 25.0 => "zonal-load-rising",
            Some(change) if change <= -100.0 => "zonal-load-falling-strongly",
            Some(change) if change <= -25.0 => "zonal-load-falling",
            Some(_) => "zonal-load-range-bound",
            None => "insufficient-zonal-load-history",
        };
        let mut entity = entity_with_context(
            format!("isone-zonal-load-{}", profile.slug),
            plugin_id,
            context,
            latest.timestamp,
            format!("{} Estimated Load", profile.label),
        );
        entity.latitude = profile.latitude;
        entity.longitude = profile.longitude;
        let mut properties = shared_correlation_properties(context);
        properties.insert("newsCategory".into(), json!("power-demand"));
        properties.insert(
            "market".into(),
            json!("ISO-NE estimated zonal electricity demand"),
        );
        properties.insert("locationId".into(), json!(profile.location_id));
        properties.insert("locationLabel".into(), json!(profile.label));
        properties.insert("estimatedNativeLoadMw".into(), json!(latest.native_load));
        properties.insert(
            "estimatedBehindMeterSolarMw".into(),
            json!(latest.behind_meter_solar),
        );
        properties.insert("operatingDayLowMw".into(), json!(low));
        properties.insert("operatingDayHighMw".into(), json!(high));
        properties.insert("operatingDayMidpointMw".into(), json!(midpoint));
        properties.insert("operatingDayAverageMw".into(), json!(average));
        properties.insert("loadChange30mMw".into(), json!(change_30m));
        properties.insert("loadChange60mMw".into(), json!(change_60m));
        properties.insert("operatingDayRangePosition".into(), json!(range_position));
        properties.insert("systemLoadShare".into(), json!(share));
        properties.insert("crossZoneLowMw".into(), json!(cross_low));
        properties.insert("crossZoneHighMw".into(), json!(cross_high));
        properties.insert("crossZoneMidpointMw".into(), json!(cross_midpoint));
        properties.insert("loadTrendState".into(), json!(trend));
        properties.insert("keyLevels".into(), json!([
            {"type":"operating-day-low","label":"Operating-day zonal load low","value":low,"unit":"MW"},
            {"type":"operating-day-midpoint","label":"Operating-day zonal load midpoint","value":midpoint,"unit":"MW"},
            {"type":"operating-day-high","label":"Operating-day zonal load high","value":high,"unit":"MW"},
            {"type":"cross-zone-high","label":"Highest current zonal load","value":cross_high,"unit":"MW"}
        ]));
        properties.insert("marketStructureAnalysis".into(), json!({
            "alias":"MSA","scope":"ISO-NE current operating-day estimated zonal load","trendState":trend,
            "supportLevel":low,"resistanceLevel":high,"midpointLevel":midpoint,"rangePosition":range_position,
            "momentum30mMw":change_30m,"momentum60mMw":change_60m,"systemLoadShare":share,
            "interpretation":"Zonal load concentration and momentum help explain locational power-price separation, congestion risk, and regional natural-gas/power demand. Values are ISO-NE estimates rather than final metered settlement load."
        }));
        properties.insert("estimateMeaning".into(), json!("ISO-NE estimated native load and behind-the-meter solar are real-time estimates, not final metered settlement quantities."));
        properties.insert("timestampMeaning".into(), json!("ISO-NE Date/Time values are America/New_York five-minute interval starts converted to UTC, with repeated fall-back rows ordered by report occurrence."));
        properties.insert("locationName".into(), json!(profile.label));
        properties.insert("isEventLocation".into(), json!(false));
        properties.insert("geographicMeaning".into(), json!("Coordinates are approximate load-zone reference points because zonal demand is an electrical-market aggregate rather than a point asset."));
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

#[derive(Clone)]
struct HourlyDemandRow {
    timestamp: DateTime<Utc>,
    operating_date: chrono::NaiveDate,
    hour_ending: String,
    demand_mwh: f64,
}

pub fn parse_isone_dayahead_demand(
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
    let mut rows = Vec::new();
    for line in text.lines() {
        if !line.starts_with("D,") && !line.starts_with("\"D\",") {
            continue;
        }
        let fields = line
            .split(',')
            .map(|value| value.trim().trim_matches('"').trim())
            .collect::<Vec<_>>();
        if fields.len() < 4 {
            continue;
        }
        let Some(timestamp) = parse_transfer_capability_time(fields[1], fields[2]) else {
            continue;
        };
        let Some(demand_mwh) = number(fields.get(3).copied()) else {
            continue;
        };
        let Some(operating_date) = parse_isone_report_date(fields[1]) else {
            continue;
        };
        rows.push(HourlyDemandRow {
            timestamp,
            operating_date,
            hour_ending: fields[2].to_owned(),
            demand_mwh,
        });
    }
    let Some(target_operating_date) = rows.iter().map(|row| row.operating_date).max() else {
        return vec![];
    };
    rows.retain(|row| row.operating_date == target_operating_date);
    rows.sort_by_key(|row| row.timestamp);
    let Some(latest) = rows.last().cloned() else {
        return vec![];
    };
    let values = rows.iter().map(|row| row.demand_mwh).collect::<Vec<_>>();
    let low = values.iter().copied().reduce(f64::min);
    let high = values.iter().copied().reduce(f64::max);
    let midpoint = low.zip(high).map(|(low, high)| (low + high) / 2.0);
    let average = (!values.is_empty()).then_some(values.iter().sum::<f64>() / values.len() as f64);
    let peak_row = rows
        .iter()
        .max_by(|a, b| a.demand_mwh.total_cmp(&b.demand_mwh));
    let trough_row = rows
        .iter()
        .min_by(|a, b| a.demand_mwh.total_cmp(&b.demand_mwh));
    let hourly_changes = rows
        .windows(2)
        .map(|pair| pair[1].demand_mwh - pair[0].demand_mwh)
        .collect::<Vec<_>>();
    let morning_ramp = hourly_changes
        .iter()
        .copied()
        .filter(|change| *change > 0.0)
        .reduce(f64::max);
    let evening_drop = hourly_changes
        .iter()
        .copied()
        .filter(|change| *change < 0.0)
        .reduce(f64::min);
    let range_position = low.zip(high).and_then(|(low, high)| {
        let range = high - low;
        (range > 0.0).then_some((latest.demand_mwh - low) / range)
    });
    let peak_to_trough = low.zip(high).map(|(low, high)| high - low);
    let mut entity = entity_with_context(
        "isone-dayahead-demand".to_owned(),
        plugin_id,
        context,
        latest.timestamp,
        "ISO-NE Day-Ahead Cleared Demand".to_owned(),
    );
    let mut properties = shared_correlation_properties(context);
    properties.insert("newsCategory".into(), json!("power-demand"));
    properties.insert(
        "market".into(),
        json!("ISO-NE day-ahead electricity demand"),
    );
    properties.insert("finalHourEndingDemandMwh".into(), json!(latest.demand_mwh));
    properties.insert("operatingDayLowMwh".into(), json!(low));
    properties.insert("operatingDayHighMwh".into(), json!(high));
    properties.insert("operatingDayMidpointMwh".into(), json!(midpoint));
    properties.insert("operatingDayAverageMwh".into(), json!(average));
    properties.insert("peakToTroughMwh".into(), json!(peak_to_trough));
    properties.insert(
        "operatingDate".into(),
        json!(target_operating_date.to_string()),
    );
    properties.insert("finalHourEnding".into(), json!(latest.hour_ending));
    properties.insert(
        "peakHourEnding".into(),
        json!(peak_row.map(|row| row.hour_ending.clone())),
    );
    properties.insert(
        "troughHourEnding".into(),
        json!(trough_row.map(|row| row.hour_ending.clone())),
    );
    properties.insert("maxHourlyRampMwh".into(), json!(morning_ramp));
    properties.insert("maxHourlyDropMwh".into(), json!(evening_drop.map(f64::abs)));
    properties.insert("operatingDayRangePosition".into(), json!(range_position));
    properties.insert("keyLevels".into(), json!([
        {"type":"operating-day-low","label":"Day-ahead cleared demand low","value":low,"unit":"MWh"},
        {"type":"operating-day-midpoint","label":"Day-ahead cleared demand midpoint","value":midpoint,"unit":"MWh"},
        {"type":"operating-day-high","label":"Day-ahead cleared demand peak","value":high,"unit":"MWh"}
    ]));
    properties.insert("marketStructureAnalysis".into(), json!({
        "alias":"MSA","scope":"ISO-NE day-ahead operating-day cleared demand curve","trendState":"forward-demand-curve",
        "supportLevel":low,"resistanceLevel":high,"midpointLevel":midpoint,"rangePosition":range_position,
        "peakToTroughMwh":peak_to_trough,"maxHourlyRampMwh":morning_ramp,"maxHourlyDropMwh":evening_drop.map(f64::abs),
        "interpretation":"Day-ahead cleared demand is a forward demand curve rather than real-time load. Peak timing, peak-to-trough spread, and hourly ramps frame expected power-price and ancillary-service stress."
    }));
    properties.insert("demandMeaning".into(), json!("Day-ahead cleared demand is an hourly forward-market quantity in MWh and is not a real-time measurement; compare it with real-time system load rather than treating it as actual demand."));
    properties.insert("timestampMeaning".into(), json!("ISO-NE hour-ending values are America/New_York market-local hour-ending timestamps converted to UTC, including HE02X fall-back handling."));
    properties.insert("locationName".into(), json!(context.anchor_label));
    properties.insert("locationType".into(), json!("power-forward-demand-curve"));
    properties.insert("isEventLocation".into(), json!(false));
    properties.insert("geographicMeaning".into(), json!("Entity is anchored to the ISO-NE market operations area because system demand is a market-level operational aggregate."));
    if let Some(keys) = properties
        .get("correlationKeys")
        .and_then(Value::as_array)
        .cloned()
    {
        let mut keys = keys;
        keys.push(json!("energy:isone-power"));
        keys.push(json!("market:us-energy"));
        keys.push(json!("commodity:natural-gas"));
        keys.push(json!("theme:power-demand-forecast"));
        properties.insert("correlationKeys".into(), json!(keys));
    }
    entity.properties = properties;
    vec![entity]
}

pub fn parse_isone_dayahead_lmp(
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
        if !line.starts_with("D,") && !line.starts_with("\"D\",") {
            continue;
        }
        let fields = line
            .split(',')
            .map(|value| value.trim().trim_matches('"').trim())
            .collect::<Vec<_>>();
        if fields.len() < 8 {
            continue;
        }
        let Some(timestamp) = parse_transfer_capability_time(fields[1], fields[2]) else {
            continue;
        };
        let Some(location_id) = fields[3].parse::<u32>().ok() else {
            continue;
        };
        let Some(lmp) = number(fields.get(7).copied()) else {
            continue;
        };
        latest_timestamp = latest_timestamp.max(Some(timestamp));
        rows.insert(
            location_id,
            LmpRow {
                timestamp,
                energy: number(fields.get(4).copied()),
                congestion: number(fields.get(5).copied()),
                loss: number(fields.get(6).copied()),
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
    let prices = selected.iter().map(|(_, row)| row.lmp).collect::<Vec<_>>();
    let low = prices.iter().copied().reduce(f64::min);
    let high = prices.iter().copied().reduce(f64::max);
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
            format!("isone-dayahead-lmp-{}", profile.slug),
            plugin_id,
            context,
            row.timestamp,
            format!("{} Day-Ahead LMP", profile.label),
        );
        entity.latitude = profile.latitude;
        entity.longitude = profile.longitude;
        let mut properties = shared_correlation_properties(context);
        properties.insert("newsCategory".into(), json!("power-prices"));
        properties.insert("market".into(), json!("ISO-NE day-ahead electricity"));
        properties.insert("locationId".into(), json!(profile.location_id));
        properties.insert("locationLabel".into(), json!(profile.label));
        properties.insert("locationType".into(), json!(profile.location_type));
        properties.insert("dayAheadLmpUsdMwh".into(), json!(row.lmp));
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
        properties.insert("final".into(), json!(true));
        properties.insert(
            "keyLevels".into(),
            json!([
                {"type":"cross-location-low","label":"Cross-location day-ahead LMP low","value":low,"unit":"USD/MWh"},
                {"type":"cross-location-midpoint","label":"Cross-location day-ahead LMP midpoint","value":midpoint,"unit":"USD/MWh"},
                {"type":"internal-hub","label":"ISO-NE Internal Hub day-ahead LMP","value":hub_price,"unit":"USD/MWh"},
                {"type":"location-lmp","label":"Location day-ahead LMP","value":row.lmp,"unit":"USD/MWh"},
                {"type":"cross-location-high","label":"Cross-location day-ahead LMP high","value":high,"unit":"USD/MWh"}
            ]),
        );
        properties.insert(
            "marketStructureAnalysis".into(),
            json!({
                "alias":"MSA",
                "scope":"ISO-NE current final day-ahead hourly LMPs across hub, load zones, and external interfaces",
                "trendState":congestion_state,
                "supportLevel":low,
                "resistanceLevel":high,
                "midpointLevel":midpoint,
                "rangePosition":range_position,
                "crossLocationSpreadUsdMwh":spread,
                "basisToInternalHubUsdMwh":basis_to_hub,
                "interpretation":"Day-ahead price separation and hub basis frame expected congestion, power-spread value, and real-time price risk. Values are final day-ahead market outcomes for the current hour rather than real-time settlement prices."
            }),
        );
        properties.insert(
            "timestampMeaning".into(),
            json!("ISO-NE hourly Local Date/Local Time values are America/New_York market-local hour-ending values converted to UTC, including HE02X fall-back handling."),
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

pub fn parse_isone_hourly_system_demand(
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
    let mut rows = Vec::new();
    for line in text.lines() {
        if !line.starts_with("D,") && !line.starts_with("\"D\",") {
            continue;
        }
        let fields = line
            .split(',')
            .map(|value| value.trim().trim_matches('"').trim())
            .collect::<Vec<_>>();
        if fields.len() < 4 {
            continue;
        }
        let Some(timestamp) = parse_transfer_capability_time(fields[1], fields[2]) else {
            continue;
        };
        let Some(demand_mwh) = number(fields.get(3).copied()) else {
            continue;
        };
        let Some(operating_date) = parse_isone_report_date(fields[1]) else {
            continue;
        };
        rows.push(HourlyDemandRow {
            timestamp,
            operating_date,
            hour_ending: fields[2].to_owned(),
            demand_mwh,
        });
    }
    let Some(target_operating_date) = rows.iter().map(|row| row.operating_date).max() else {
        return vec![];
    };
    rows.retain(|row| row.operating_date == target_operating_date);
    rows.sort_by_key(|row| row.timestamp);
    let Some(latest) = rows.last().cloned() else {
        return vec![];
    };
    let values = rows.iter().map(|row| row.demand_mwh).collect::<Vec<_>>();
    let low = values.iter().copied().reduce(f64::min);
    let high = values.iter().copied().reduce(f64::max);
    let midpoint = low.zip(high).map(|(low, high)| (low + high) / 2.0);
    let average = (!values.is_empty()).then_some(values.iter().sum::<f64>() / values.len() as f64);
    let peak_row = rows
        .iter()
        .max_by(|a, b| a.demand_mwh.total_cmp(&b.demand_mwh));
    let trough_row = rows
        .iter()
        .min_by(|a, b| a.demand_mwh.total_cmp(&b.demand_mwh));
    let hourly_changes = rows
        .windows(2)
        .map(|pair| pair[1].demand_mwh - pair[0].demand_mwh)
        .collect::<Vec<_>>();
    let morning_ramp = hourly_changes
        .iter()
        .copied()
        .filter(|change| *change > 0.0)
        .reduce(f64::max);
    let evening_drop = hourly_changes
        .iter()
        .copied()
        .filter(|change| *change < 0.0)
        .reduce(f64::min);
    let range_position = low.zip(high).and_then(|(low, high)| {
        let range = high - low;
        (range > 0.0).then_some((latest.demand_mwh - low) / range)
    });
    let peak_to_trough = low.zip(high).map(|(low, high)| high - low);
    let mut entity = entity_with_context(
        "isone-hourly-system-demand".to_owned(),
        plugin_id,
        context,
        latest.timestamp,
        "ISO-NE Real-Time Hourly System Demand".to_owned(),
    );
    let mut properties = shared_correlation_properties(context);
    properties.insert("newsCategory".into(), json!("power-demand"));
    properties.insert(
        "market".into(),
        json!("ISO-NE real-time electricity demand"),
    );
    properties.insert("latestHourEndingDemandMwh".into(), json!(latest.demand_mwh));
    properties.insert("operatingDayLowMwh".into(), json!(low));
    properties.insert("operatingDayHighMwh".into(), json!(high));
    properties.insert("operatingDayMidpointMwh".into(), json!(midpoint));
    properties.insert("operatingDayAverageMwh".into(), json!(average));
    properties.insert("peakToTroughMwh".into(), json!(peak_to_trough));
    properties.insert(
        "operatingDate".into(),
        json!(target_operating_date.to_string()),
    );
    properties.insert("finalHourEnding".into(), json!(latest.hour_ending));
    properties.insert(
        "peakHourEnding".into(),
        json!(peak_row.map(|row| row.hour_ending.clone())),
    );
    properties.insert(
        "troughHourEnding".into(),
        json!(trough_row.map(|row| row.hour_ending.clone())),
    );
    properties.insert("maxHourlyRampMwh".into(), json!(morning_ramp));
    properties.insert("maxHourlyDropMwh".into(), json!(evening_drop.map(f64::abs)));
    properties.insert("operatingDayRangePosition".into(), json!(range_position));
    properties.insert("keyLevels".into(), json!([
        {"type":"operating-day-low","label":"Real-time hourly system demand low","value":low,"unit":"MWh"},
        {"type":"operating-day-midpoint","label":"Real-time hourly system demand midpoint","value":midpoint,"unit":"MWh"},
        {"type":"operating-day-high","label":"Real-time hourly system demand peak","value":high,"unit":"MWh"}
    ]));
    properties.insert("marketStructureAnalysis".into(), json!({
        "alias":"MSA","scope":"ISO-NE real-time operating-day hourly demand curve","trendState":"real-time-demand-curve",
        "supportLevel":low,"resistanceLevel":high,"midpointLevel":midpoint,"rangePosition":range_position,
        "peakToTroughMwh":peak_to_trough,"maxHourlyRampMwh":morning_ramp,"maxHourlyDropMwh":evening_drop.map(f64::abs),
        "interpretation":"Real-time hourly system demand is measured operational load. Peak timing, peak-to-trough spread, and hourly ramps frame realized power-price and ancillary-service stress; compare it with day-ahead cleared demand for forward-versus-realized imbalances."
    }));
    properties.insert("demandMeaning".into(), json!("Real-time hourly system demand is an operational hourly aggregate in MWh; compare it with five-minute system load and day-ahead cleared demand for real-time versus forward demand imbalances."));
    properties.insert("timestampMeaning".into(), json!("ISO-NE hour-ending values are America/New_York market-local hour-ending timestamps converted to UTC, including HE02X fall-back handling."));
    properties.insert("locationName".into(), json!(context.anchor_label));
    properties.insert("locationType".into(), json!("power-real-time-demand-curve"));
    properties.insert("isEventLocation".into(), json!(false));
    properties.insert("geographicMeaning".into(), json!("Entity is anchored to the ISO-NE market operations area because cleared demand is a system-level market aggregate."));
    if let Some(keys) = properties
        .get("correlationKeys")
        .and_then(Value::as_array)
        .cloned()
    {
        let mut keys = keys;
        keys.push(json!("energy:isone-power"));
        keys.push(json!("market:us-energy"));
        keys.push(json!("commodity:natural-gas"));
        keys.push(json!("theme:power-demand-forecast"));
        properties.insert("correlationKeys".into(), json!(keys));
    }
    entity.properties = properties;
    vec![entity]
}

#[derive(Clone, Copy)]
struct DartLmpRow {
    timestamp: DateTime<Utc>,
    dayahead_lmp: f64,
    realtime_lmp: f64,
    dayahead_congestion: Option<f64>,
    realtime_congestion: Option<f64>,
}

pub fn parse_isone_dart_lmp(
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
        if !line.starts_with("D,") && !line.starts_with("\"D\",") {
            continue;
        }
        let fields = line
            .split(',')
            .map(|v| v.trim().trim_matches('"').trim())
            .collect::<Vec<_>>();
        if fields.len() < 14 {
            continue;
        }
        let Some(timestamp) = parse_transfer_capability_time(fields[1], fields[2]) else {
            continue;
        };
        let Some(location_id) = fields[3].parse::<u32>().ok() else {
            continue;
        };
        let (Some(da), Some(rt)) = (
            number(fields.get(6).copied()),
            number(fields.get(10).copied()),
        ) else {
            continue;
        };
        latest_timestamp = latest_timestamp.max(Some(timestamp));
        rows.insert(
            location_id,
            DartLmpRow {
                timestamp,
                dayahead_lmp: da,
                realtime_lmp: rt,
                dayahead_congestion: number(fields.get(8).copied()),
                realtime_congestion: number(fields.get(12).copied()),
            },
        );
    }
    let Some(latest_timestamp) = latest_timestamp else {
        return vec![];
    };
    let mut selected = Vec::new();
    for profile in LOCATIONS {
        if let Some(row) = rows
            .get(&profile.location_id)
            .copied()
            .filter(|row| row.timestamp == latest_timestamp)
        {
            selected.push((profile, row))
        }
    }
    let spreads = selected
        .iter()
        .map(|(_, r)| r.realtime_lmp - r.dayahead_lmp)
        .collect::<Vec<_>>();
    let low = spreads.iter().copied().reduce(f64::min);
    let high = spreads.iter().copied().reduce(f64::max);
    let midpoint = low.zip(high).map(|(l, h)| (l + h) / 2.0);
    let width = low.zip(high).map(|(l, h)| h - l);
    let hub_spread = selected
        .iter()
        .find(|(p, _)| p.location_id == 4000)
        .map(|(_, r)| r.realtime_lmp - r.dayahead_lmp);
    let mut entities = Vec::new();
    for (profile, row) in selected.into_iter().take(limit) {
        let spread = row.realtime_lmp - row.dayahead_lmp;
        let abs = spread.abs();
        let state = if abs >= 10.0 {
            "extreme-dart-spread"
        } else if abs >= 3.0 {
            "wide-dart-spread"
        } else if spread > 0.0 {
            "realtime-premium"
        } else if spread < 0.0 {
            "dayahead-premium"
        } else {
            "flat-dart-spread"
        };
        let range_position = low.zip(high).and_then(|(l, h)| {
            let w = h - l;
            (w > 0.0).then_some((spread - l) / w)
        });
        let mut entity = entity_with_context(
            format!("isone-dart-lmp-{}", profile.slug),
            plugin_id,
            context,
            row.timestamp,
            format!("{} DA/RT Spread", profile.label),
        );
        entity.latitude = profile.latitude;
        entity.longitude = profile.longitude;
        let mut properties = shared_correlation_properties(context);
        properties.insert("newsCategory".into(), json!("power-spreads"));
        properties.insert(
            "market".into(),
            json!("ISO-NE day-ahead versus real-time electricity"),
        );
        properties.insert("locationId".into(), json!(profile.location_id));
        properties.insert("locationLabel".into(), json!(profile.label));
        properties.insert("locationType".into(), json!(profile.location_type));
        properties.insert("dayaheadLmpUsdMwh".into(), json!(row.dayahead_lmp));
        properties.insert("realtimeLmpUsdMwh".into(), json!(row.realtime_lmp));
        properties.insert("dartSpreadUsdMwh".into(), json!(spread));
        properties.insert("absoluteDartSpreadUsdMwh".into(), json!(abs));
        properties.insert(
            "dayaheadCongestionUsdMwh".into(),
            json!(row.dayahead_congestion),
        );
        properties.insert(
            "realtimeCongestionUsdMwh".into(),
            json!(row.realtime_congestion),
        );
        properties.insert(
            "basisToHubSpreadUsdMwh".into(),
            json!(hub_spread.map(|hub| spread - hub)),
        );
        properties.insert("crossLocationSpreadLowUsdMwh".into(), json!(low));
        properties.insert("crossLocationSpreadHighUsdMwh".into(), json!(high));
        properties.insert("crossLocationSpreadMidpointUsdMwh".into(), json!(midpoint));
        properties.insert("crossLocationSpreadWidthUsdMwh".into(), json!(width));
        properties.insert(
            "crossLocationSpreadRangePosition".into(),
            json!(range_position),
        );
        properties.insert("spreadState".into(), json!(state));
        properties.insert("keyLevels".into(),json!([
          {"type":"cross-location-spread-low","label":"Cross-location DA/RT spread low","value":low,"unit":"USD/MWh"},
          {"type":"cross-location-spread-midpoint","label":"Cross-location DA/RT spread midpoint","value":midpoint,"unit":"USD/MWh"},
          {"type":"hub-spread","label":"Internal Hub DA/RT spread","value":hub_spread,"unit":"USD/MWh"},
          {"type":"location-spread","label":"Location DA/RT spread","value":spread,"unit":"USD/MWh"},
          {"type":"cross-location-spread-high","label":"Cross-location DA/RT spread high","value":high,"unit":"USD/MWh"}
        ]));
        properties.insert("marketStructureAnalysis".into(),json!({"alias":"MSA","scope":"ISO-NE current-hour day-ahead versus preliminary real-time LMP spread","trendState":state,"supportLevel":low,"resistanceLevel":high,"midpointLevel":midpoint,"rangePosition":range_position,"crossLocationSpreadWidthUsdMwh":width,"interpretation":"DA/RT spreads frame congestion forecast error, real-time scarcity premiums, virtual trading opportunities, and power-market risk. Real-time rows are preliminary and spread values are USD/MWh real-time minus day-ahead."}));
        properties.insert("timestampMeaning".into(),json!("ISO-NE Date/Hour Ending values are America/New_York market-local hour-ending values converted to UTC, including HE02X fall-back handling."));
        properties.insert("locationName".into(), json!(profile.label));
        properties.insert("isEventLocation".into(), json!(false));
        properties.insert("geographicMeaning".into(),json!("Coordinates are approximate load-zone, hub, or interface reference points because ISO-NE zonal prices are electrical market aggregates rather than point assets."));
        if let Some(keys) = properties
            .get("correlationKeys")
            .and_then(Value::as_array)
            .cloned()
        {
            let mut keys = keys;
            keys.push(json!("energy:isone-power"));
            keys.push(json!("market:us-energy"));
            keys.push(json!("commodity:natural-gas"));
            keys.push(json!("theme:power-spreads"));
            properties.insert("correlationKeys".into(), json!(keys));
        }
        entity.properties = properties;
        entities.push(entity);
    }
    entities
}

fn split_isone_csv_line(line: &str) -> Vec<&str> {
    let mut fields = Vec::new();
    let mut start = 0;
    let mut in_quotes = false;
    for (index, character) in line.char_indices() {
        match character {
            '"' => in_quotes = !in_quotes,
            ',' if !in_quotes => {
                fields.push(line[start..index].trim().trim_matches('"').trim());
                start = index + 1;
            }
            _ => {}
        }
    }
    fields.push(line[start..].trim().trim_matches('"').trim());
    fields
}

pub fn parse_isone_transmission_outages(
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
    #[derive(Clone)]
    struct OutageRow {
        timestamp: DateTime<Utc>,
        equipment: String,
        voltage: Option<f64>,
        status: String,
        request_type: String,
        economic: bool,
        overrun: bool,
        active: bool,
    }
    let mut rows = Vec::new();
    let mut latest_timestamp = None;
    for line in text.lines() {
        if !line.starts_with("D,") && !line.starts_with("\"D\",") {
            continue;
        }
        let f = split_isone_csv_line(line);
        if f.len() < 18 {
            continue;
        }
        let Some(timestamp) = parse_eastern_time_fold(f[1], false) else {
            continue;
        };
        latest_timestamp = latest_timestamp.max(Some(timestamp));
        rows.push(OutageRow {
            timestamp,
            equipment: f[7].to_owned(),
            voltage: number(Some(f[9])),
            status: f[14].to_owned(),
            request_type: f[15].to_owned(),
            economic: f[16].eq_ignore_ascii_case("y"),
            overrun: f[17].eq_ignore_ascii_case("y"),
            active: !f[12].is_empty() && f[13].is_empty(),
        })
    }
    let Some(latest_timestamp) = latest_timestamp else {
        return vec![];
    };
    let mut groups: HashMap<String, Vec<OutageRow>> = HashMap::new();
    for row in rows
        .into_iter()
        .filter(|row| row.timestamp == latest_timestamp)
    {
        groups.entry(row.equipment.clone()).or_default().push(row)
    }
    let total = groups.values().map(Vec::len).sum::<usize>() as f64;
    let outage_class = if plugin_id.contains("long-term") {
        "long-term"
    } else {
        "short-term"
    };
    let mut names = groups.keys().cloned().collect::<Vec<_>>();
    names.sort();
    let mut entities = Vec::new();
    for equipment in names.into_iter().take(limit) {
        let Some(items) = groups.get(&equipment) else {
            continue;
        };
        let count = items.len();
        let active = items.iter().filter(|row| row.active).count();
        let emergency = items
            .iter()
            .filter(|row| row.request_type.eq_ignore_ascii_case("emergency"))
            .count();
        let economic = items.iter().filter(|row| row.economic).count();
        let overrun = items.iter().filter(|row| row.overrun).count();
        let high_voltage = items
            .iter()
            .filter(|row| row.voltage.is_some_and(|v| v >= 230.0))
            .count();
        let share = (total > 0.0).then_some(count as f64 / total);
        let stress = if emergency >= 5 || high_voltage >= 10 {
            "elevated-outage-stress"
        } else if count >= 25 {
            "high-outage-count"
        } else if count > 0 {
            "normal-outage-activity"
        } else {
            "no-outages"
        };
        let mut entity = entity_with_context(
            format!(
                "isone-{outage_class}-outages-{}",
                equipment.to_ascii_lowercase()
            ),
            plugin_id,
            context,
            latest_timestamp,
            format!("ISO-NE {} {} Outages", equipment, outage_class),
        );
        let mut properties = shared_correlation_properties(context);
        properties.insert("newsCategory".into(), json!("power-grid-outages"));
        properties.insert("market".into(), json!("ISO-NE transmission outages"));
        properties.insert("outageClass".into(), json!(outage_class));
        properties.insert("equipmentType".into(), json!(equipment));
        properties.insert("outageCount".into(), json!(count));
        properties.insert("activeOutageCount".into(), json!(active));
        properties.insert("emergencyOutageCount".into(), json!(emergency));
        properties.insert("economicOutageCount".into(), json!(economic));
        properties.insert("overrunOutageCount".into(), json!(overrun));
        properties.insert("highVoltageOutageCount".into(), json!(high_voltage));
        properties.insert("equipmentShare".into(), json!(share));
        properties.insert("outageStressState".into(), json!(stress));
        properties.insert("keyLevels".into(),json!([{"type":"watch-threshold","label":"Elevated outage watch threshold","value":10,"unit":"outages"},{"type":"equipment-count","label":"Equipment outage count","value":count,"unit":"outages"},{"type":"stress-threshold","label":"High outage stress threshold","value":25,"unit":"outages"}]));
        properties.insert("marketStructureAnalysis".into(),json!({"alias":"MSA","scope":"ISO-NE transmission outage report by equipment type","trendState":stress,"supportLevel":10,"resistanceLevel":25,"midpointLevel":17.5,"outageCount":count,"highVoltageOutageCount":high_voltage,"emergencyOutageCount":emergency,"interpretation":"Transmission outage concentration, especially high-voltage and emergency outages, frames congestion risk, DA/RT spread volatility, and power-market reliability stress. Counts are report rows by equipment type, not a measure of lost megawatts."}));
        properties.insert("timestampMeaning".into(),json!("Local Date is the ISO-NE report snapshot time in America/New_York converted to UTC."));
        properties.insert("locationName".into(), json!(context.anchor_label));
        properties.insert("locationType".into(), json!("power-transmission-outages"));
        properties.insert("isEventLocation".into(), json!(false));
        properties.insert("geographicMeaning".into(),json!("Entity is anchored to the ISO-NE operating area because station-level outage coordinates are not published in this report."));
        if let Some(keys) = properties
            .get("correlationKeys")
            .and_then(Value::as_array)
            .cloned()
        {
            let mut keys = keys;
            keys.push(json!("energy:isone-power"));
            keys.push(json!("market:us-energy"));
            keys.push(json!("theme:grid-outages"));
            properties.insert("correlationKeys".into(), json!(keys));
        }
        entity.properties = properties;
        entities.push(entity);
    }
    entities
}

#[derive(Clone)]
struct FuelMixRow {
    timestamp: DateTime<Utc>,
    category: String,
    rollup: String,
    generation_mw: f64,
    marginal: bool,
}

pub fn parse_isone_dispatch_fuel_mix(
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
    let mut rows = Vec::new();
    let mut ambiguous_rows: HashMap<(NaiveDateTime, String), usize> = HashMap::new();
    for line in text.lines() {
        if !line.starts_with("D,") && !line.starts_with("\"D\",") {
            continue;
        }
        let fields = line
            .split(',')
            .map(|value| value.trim().trim_matches('"').trim())
            .collect::<Vec<_>>();
        if fields.len() < 7 {
            continue;
        }
        let local_time = format!("{} {}", fields[1], fields[2]);
        let Some(naive) = parse_eastern_naive(&local_time) else {
            continue;
        };
        let occurrence = ambiguous_rows
            .entry((naive, fields[3].to_owned()))
            .or_insert(0);
        let repeated_hour = *occurrence > 0;
        *occurrence += 1;
        let Some(timestamp) = parse_eastern_time_fold(&local_time, repeated_hour) else {
            continue;
        };
        let Some(generation_mw) = number(fields.get(5).copied()) else {
            continue;
        };
        rows.push(FuelMixRow {
            timestamp,
            category: fields[3].to_owned(),
            rollup: fields[4].to_owned(),
            generation_mw,
            marginal: fields[6].eq_ignore_ascii_case("yes"),
        });
    }
    let Some(latest_timestamp) = rows.iter().map(|row| row.timestamp).max() else {
        return vec![];
    };
    let mut by_category: HashMap<String, Vec<FuelMixRow>> = HashMap::new();
    for row in rows {
        by_category
            .entry(row.category.clone())
            .or_default()
            .push(row);
    }
    let latest_total_mw = by_category
        .values()
        .filter_map(|series| {
            series
                .iter()
                .find(|row| row.timestamp == latest_timestamp)
                .map(|row| row.generation_mw)
        })
        .sum::<f64>();
    let marginal_categories = by_category
        .values()
        .filter_map(|series| {
            series
                .iter()
                .find(|row| row.timestamp == latest_timestamp)
                .filter(|row| row.marginal)
                .map(|row| row.category.clone())
        })
        .collect::<Vec<_>>();
    let mut categories = by_category.keys().cloned().collect::<Vec<_>>();
    categories.sort();
    let mut entities = Vec::new();
    for category in categories.into_iter().take(limit) {
        let Some(series) = by_category.get_mut(&category) else {
            continue;
        };
        series.sort_by_key(|row| row.timestamp);
        let Some(latest) = series
            .iter()
            .find(|row| row.timestamp == latest_timestamp)
            .cloned()
        else {
            continue;
        };
        let values = series
            .iter()
            .map(|row| row.generation_mw)
            .collect::<Vec<_>>();
        let low = values.iter().copied().reduce(f64::min);
        let high = values.iter().copied().reduce(f64::max);
        let midpoint = low.zip(high).map(|(low, high)| (low + high) / 2.0);
        let average =
            (!values.is_empty()).then_some(values.iter().sum::<f64>() / values.len() as f64);
        let share = (latest_total_mw > 0.0).then_some(latest.generation_mw / latest_total_mw);
        let deviation_from_average = average.map(|average| latest.generation_mw - average);
        let range_position = low.zip(high).and_then(|(low, high)| {
            let range = high - low;
            (range > 0.0).then_some((latest.generation_mw - low) / range)
        });
        let hour_change = series
            .iter()
            .rev()
            .find(|row| {
                let age = latest.timestamp - row.timestamp;
                age >= chrono::Duration::minutes(55) && age <= chrono::Duration::minutes(65)
            })
            .map(|row| latest.generation_mw - row.generation_mw);
        let trend_state = if latest.marginal {
            "marginal-setting-fuel"
        } else if hour_change.is_none() {
            "output-change-unavailable"
        } else if hour_change.is_some_and(|change| change >= 250.0) {
            "rising-output"
        } else if hour_change.is_some_and(|change| change <= -250.0) {
            "falling-output"
        } else {
            "stable-output"
        };
        let mut entity = entity_with_context(
            format!(
                "isone-dispatch-fuel-mix-{}",
                category.to_ascii_lowercase().replace(' ', "-")
            ),
            plugin_id,
            context,
            latest.timestamp,
            format!("ISO-NE {} Dispatch Fuel Mix", category),
        );
        let mut properties = shared_correlation_properties(context);
        properties.insert("newsCategory".into(), json!("power-generation"));
        properties.insert("market".into(), json!("ISO-NE generation fuel mix"));
        properties.insert("fuelCategory".into(), json!(category));
        properties.insert("fuelCategoryRollup".into(), json!(latest.rollup));
        properties.insert("latestGenerationMw".into(), json!(latest.generation_mw));
        properties.insert("latestTotalGenerationMw".into(), json!(latest_total_mw));
        properties.insert("latestGenerationShare".into(), json!(share));
        properties.insert("operatingDayLowMw".into(), json!(low));
        properties.insert("operatingDayHighMw".into(), json!(high));
        properties.insert("operatingDayMidpointMw".into(), json!(midpoint));
        properties.insert("operatingDayAverageMw".into(), json!(average));
        properties.insert(
            "deviationFromOperatingDayAverageMw".into(),
            json!(deviation_from_average),
        );
        properties.insert("operatingDayRangePosition".into(), json!(range_position));
        properties.insert("oneHourGenerationChangeMw".into(), json!(hour_change));
        properties.insert("marginal".into(), json!(latest.marginal));
        properties.insert("marginalCategories".into(), json!(marginal_categories));
        properties.insert("trendState".into(), json!(trend_state));
        properties.insert("keyLevels".into(), json!([
            {"type":"operating-day-low","label":"Operating-day output low","value":low,"unit":"MW"},
            {"type":"operating-day-midpoint","label":"Operating-day output midpoint","value":midpoint,"unit":"MW"},
            {"type":"operating-day-average","label":"Operating-day output average","value":average,"unit":"MW"},
            {"type":"latest-output","label":"Latest dispatch output","value":latest.generation_mw,"unit":"MW"},
            {"type":"operating-day-high","label":"Operating-day output high","value":high,"unit":"MW"}
        ]));
        properties.insert("marketStructureAnalysis".into(), json!({
            "alias":"MSA","scope":"ISO-NE dispatch fuel mix by fuel category","trendState":trend_state,
            "supportLevel":low,"resistanceLevel":high,"midpointLevel":midpoint,"rangePosition":range_position,
            "latestGenerationShare":share,"oneHourGenerationChangeMw":hour_change,"marginal":latest.marginal,
            "interpretation":"Fuel-level dispatch share, marginal status, and operating-day positioning frame power-price formation, natural-gas demand, renewable curtailment risk, and grid stress. Dispatch fuel mix is operational telemetry rather than metered settlement output."
        }));
        properties.insert("timestampMeaning".into(), json!("ISO-NE dispatch fuel-mix local timestamps are America/New_York operational timestamps converted to UTC."));
        properties.insert("locationName".into(), json!(context.anchor_label));
        properties.insert("locationType".into(), json!("power-generation-fuel-mix"));
        properties.insert("isEventLocation".into(), json!(false));
        properties.insert("geographicMeaning".into(), json!("Entity is anchored to the ISO-NE market operations area because dispatch fuel mix is a system-level aggregate."));
        if let Some(keys) = properties
            .get("correlationKeys")
            .and_then(Value::as_array)
            .cloned()
        {
            let mut keys = keys;
            keys.push(json!("energy:isone-power"));
            keys.push(json!("market:us-energy"));
            keys.push(json!(format!(
                "fuel:{}",
                category.to_ascii_lowercase().replace(' ', "-")
            )));
            if category.eq_ignore_ascii_case("natural gas") {
                keys.push(json!("commodity:natural-gas"));
            }
            if latest.rollup.eq_ignore_ascii_case("renewables") {
                keys.push(json!("theme:renewable-generation"));
            }
            properties.insert("correlationKeys".into(), json!(keys));
        }
        entity.properties = properties;
        entities.push(entity);
    }
    entities
}

#[derive(Clone)]
struct ReliabilityForecastRow {
    timestamp: DateTime<Utc>,
    forecast_date: String,
    hour_ending: String,
    region: String,
    demand_mw: f64,
    share_percent: Option<f64>,
    published: Option<DateTime<Utc>>,
}

fn reliability_region_profile(region: &str, context: &SourceContext) -> (String, f64, f64) {
    match region.trim_start_matches(".Z.") {
        "CONNECTICUT" => ("Connecticut reliability region".into(), 41.60, -72.70),
        "MAINE" => ("Maine reliability region".into(), 44.70, -69.80),
        "NEMASSBOST" => (
            "Northeast Massachusetts/Boston reliability region".into(),
            42.36,
            -71.06,
        ),
        "NEWHAMPSHIRE" => ("New Hampshire reliability region".into(), 43.20, -71.50),
        "RHODEISLAND" => ("Rhode Island reliability region".into(), 41.70, -71.50),
        "SEMASS" => (
            "Southeast Massachusetts reliability region".into(),
            41.70,
            -70.90,
        ),
        "VERMONT" => ("Vermont reliability region".into(), 44.00, -72.70),
        "WCMASS" => (
            "Western/Central Massachusetts reliability region".into(),
            42.30,
            -72.60,
        ),
        other => (
            format!("{other} reliability region"),
            context.latitude,
            context.longitude,
        ),
    }
}

pub fn parse_isone_reliability_load_forecast(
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
    let mut latest_rows: HashMap<(String, DateTime<Utc>), ReliabilityForecastRow> = HashMap::new();
    for line in text.lines() {
        if !line.starts_with("D,") && !line.starts_with("\"D\",") {
            continue;
        }
        let fields = line
            .split(',')
            .map(|value| value.trim().trim_matches('"').trim())
            .collect::<Vec<_>>();
        if fields.len() < 7 {
            continue;
        }
        let Some(timestamp) = parse_transfer_capability_time(fields[1], fields[2]) else {
            continue;
        };
        let Some(demand_mw) = number(fields.get(4).copied()) else {
            continue;
        };
        let row = ReliabilityForecastRow {
            timestamp,
            forecast_date: fields[1].to_owned(),
            hour_ending: fields[2].to_owned(),
            region: fields[3].to_owned(),
            demand_mw,
            share_percent: number(fields.get(5).copied()),
            published: parse_eastern_time_fold(fields[6], false),
        };
        let key = (row.region.clone(), row.timestamp);
        if latest_rows
            .get(&key)
            .and_then(|existing| existing.published)
            .zip(row.published)
            .is_none_or(|(existing, new)| new >= existing)
        {
            latest_rows.insert(key, row);
        }
    }
    let mut by_region: HashMap<String, Vec<ReliabilityForecastRow>> = HashMap::new();
    for row in latest_rows.into_values() {
        by_region.entry(row.region.clone()).or_default().push(row);
    }
    let mut regions = by_region.keys().cloned().collect::<Vec<_>>();
    regions.sort();
    let mut entities = Vec::new();
    for region in regions.into_iter().take(limit) {
        let Some(series) = by_region.get_mut(&region) else {
            continue;
        };
        series.sort_by_key(|row| row.timestamp);
        let Some(first) = series.first().cloned() else {
            continue;
        };
        let values = series.iter().map(|row| row.demand_mw).collect::<Vec<_>>();
        let low = values.iter().copied().reduce(f64::min);
        let high = values.iter().copied().reduce(f64::max);
        let midpoint = low.zip(high).map(|(low, high)| (low + high) / 2.0);
        let average =
            (!values.is_empty()).then_some(values.iter().sum::<f64>() / values.len() as f64);
        let peak = series
            .iter()
            .max_by(|a, b| a.demand_mw.total_cmp(&b.demand_mw));
        let trough = series
            .iter()
            .min_by(|a, b| a.demand_mw.total_cmp(&b.demand_mw));
        let max_ramp = series
            .windows(2)
            .map(|pair| pair[1].demand_mw - pair[0].demand_mw)
            .reduce(f64::max);
        let max_drop = series
            .windows(2)
            .map(|pair| pair[1].demand_mw - pair[0].demand_mw)
            .reduce(f64::min);
        let peak_to_trough = low.zip(high).map(|(low, high)| high - low);
        let range_position = low.zip(high).and_then(|(low, high)| {
            let range = high - low;
            (range > 0.0).then_some((first.demand_mw - low) / range)
        });
        let latest_published = series.iter().filter_map(|row| row.published).max();
        let (label, latitude, longitude) = reliability_region_profile(&region, context);
        let mut entity = entity_with_context(
            format!(
                "isone-reliability-load-forecast-{}",
                region.trim_start_matches(".Z.").to_ascii_lowercase()
            ),
            plugin_id,
            context,
            first.timestamp,
            format!("ISO-NE {} Load Forecast", label),
        );
        entity.latitude = latitude;
        entity.longitude = longitude;
        let mut properties = shared_correlation_properties(context);
        properties.insert("newsCategory".into(), json!("power-demand-forecast"));
        properties.insert(
            "market".into(),
            json!("ISO-NE three-day reliability-region demand forecast"),
        );
        properties.insert("reliabilityRegion".into(), json!(region));
        properties.insert("forecastHorizonHours".into(), json!(series.len()));
        properties.insert("firstForecastDemandMw".into(), json!(first.demand_mw));
        properties.insert("firstHourEnding".into(), json!(first.hour_ending));
        properties.insert("firstSystemSharePercent".into(), json!(first.share_percent));
        properties.insert("horizonLowMw".into(), json!(low));
        properties.insert("horizonHighMw".into(), json!(high));
        properties.insert("horizonMidpointMw".into(), json!(midpoint));
        properties.insert("horizonAverageMw".into(), json!(average));
        properties.insert("peakToTroughMw".into(), json!(peak_to_trough));
        properties.insert("horizonRangePosition".into(), json!(range_position));
        properties.insert(
            "peakHourEnding".into(),
            json!(peak.map(|row| row.hour_ending.clone())),
        );
        properties.insert(
            "troughHourEnding".into(),
            json!(trough.map(|row| row.hour_ending.clone())),
        );
        properties.insert(
            "peakForecastDate".into(),
            json!(peak.map(|row| row.forecast_date.clone())),
        );
        properties.insert(
            "troughForecastDate".into(),
            json!(trough.map(|row| row.forecast_date.clone())),
        );
        properties.insert(
            "peakAt".into(),
            json!(peak.map(|row| row.timestamp.to_rfc3339())),
        );
        properties.insert(
            "troughAt".into(),
            json!(trough.map(|row| row.timestamp.to_rfc3339())),
        );
        properties.insert("maxHourlyRampMw".into(), json!(max_ramp));
        properties.insert("maxHourlyDropMw".into(), json!(max_drop.map(f64::abs)));
        properties.insert(
            "latestPublishedAt".into(),
            json!(latest_published.map(|value| value.to_rfc3339())),
        );
        properties.insert("keyLevels".into(),json!([
          {"type":"horizon-low","label":"Forecast horizon demand low","value":low,"unit":"MW"},
          {"type":"horizon-midpoint","label":"Forecast horizon demand midpoint","value":midpoint,"unit":"MW"},
          {"type":"horizon-average","label":"Forecast horizon demand average","value":average,"unit":"MW"},
          {"type":"horizon-high","label":"Forecast horizon demand peak","value":high,"unit":"MW"}
        ]));
        properties.insert("marketStructureAnalysis".into(),json!({
          "alias":"MSA","scope":"ISO-NE three-day reliability-region demand forecast","trendState":"forward-demand-horizon",
          "supportLevel":low,"resistanceLevel":high,"midpointLevel":midpoint,"rangePosition":range_position,
          "peakToTroughMw":peak_to_trough,"maxHourlyRampMw":max_ramp,"maxHourlyDropMw":max_drop.map(f64::abs),
          "interpretation":"Three-day zonal demand forecasts frame forward power-price risk, natural-gas demand, capacity stress, and regional weather-driven trading scenarios. Values are latest published forecast rows rather than real-time measurements."
        }));
        properties.insert("timestampMeaning".into(),json!("Forecast Date/Hour Ending values are America/New_York hour-ending values converted to UTC; latestPublishedAt is the ISO-NE forecast publication time."));
        properties.insert("locationName".into(), json!(label));
        properties.insert("locationType".into(), json!("power-demand-forecast-region"));
        properties.insert("isEventLocation".into(), json!(false));
        properties.insert("geographicMeaning".into(),json!("Coordinates are approximate reliability-region reference points because zonal forecasts are electrical market aggregates."));
        if let Some(keys) = properties
            .get("correlationKeys")
            .and_then(Value::as_array)
            .cloned()
        {
            let mut keys = keys;
            keys.push(json!("energy:isone-power"));
            keys.push(json!("market:us-energy"));
            keys.push(json!("commodity:natural-gas"));
            keys.push(json!("theme:power-demand-forecast"));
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

    #[test]
    fn dayahead_demand_selects_latest_operating_day_and_preserves_hour_labels() {
        let payload = br#""C","Day-Ahead Energy Market Hourly Demand Report"
"H","Date","Hour Ending","Day-Ahead Cleared Demand"
"D","11/28/2026","24",12000.0
"D","11/29/2026","01",9000.0
"D","11/29/2026","24",13000.0
"#;
        let entities = parse_isone_dayahead_demand(payload, "test", &ctx(), 1);
        assert_eq!(entities.len(), 1);
        let entity = &entities[0];
        assert_eq!(entity.properties["operatingDate"], json!("2026-11-29"));
        assert_eq!(entity.properties["peakHourEnding"], json!("24"));
        assert_eq!(entity.properties["troughHourEnding"], json!("01"));
        assert_eq!(entity.properties["operatingDayHighMwh"], json!(13000.0));
        assert_eq!(entity.properties["operatingDayLowMwh"], json!(9000.0));
    }

    #[test]
    fn dayahead_demand_preserves_repeated_fallback_hour_labels() {
        let payload = br#""C","Day-Ahead Energy Market Hourly Demand Report"
"H","Date","Hour Ending","Day-Ahead Cleared Demand"
"D","11/01/2026","02",9000.0
"D","11/01/2026","02X",9500.0
"D","11/01/2026","03",8000.0
"#;
        let entities = parse_isone_dayahead_demand(payload, "test", &ctx(), 1);
        assert_eq!(entities.len(), 1);
        assert_eq!(entities[0].properties["peakHourEnding"], json!("02X"));
        assert_eq!(entities[0].properties["troughHourEnding"], json!("03"));
        assert_eq!(
            entities[0].timestamp.to_rfc3339(),
            "2026-11-01T08:00:00+00:00"
        );
    }

    #[test]
    fn parses_latest_dispatch_fuel_mix_by_category() {
        let payload = br#""C","Dispatch Fuel Mix Report"
"H","Date","Time","Fuel Category","Fuel Category Rollup","Gen Mw","Marginal Flag"
"D","11/28/2026","16:44:30","Natural Gas","Natural Gas",3848,"Yes"
"D","11/28/2026","16:44:30","Wind","Renewables",1709,"No"
"D","11/28/2026","16:39:30","Natural Gas","Natural Gas",3800,"Yes"
"D","11/28/2026","16:39:30","Wind","Renewables",1600,"No"
"#;
        let entities = parse_isone_dispatch_fuel_mix(payload, "test", &ctx(), 10);
        assert_eq!(entities.len(), 2);
        let gas = entities
            .iter()
            .find(|entity| entity.properties["fuelCategory"] == json!("Natural Gas"))
            .unwrap();
        assert_eq!(gas.properties["latestGenerationMw"], json!(3848.0));
        assert_eq!(gas.properties["marginal"], json!(true));
        assert_eq!(gas.properties["operatingDayLowMw"], json!(3800.0));
        assert_eq!(gas.timestamp.to_rfc3339(), "2026-11-28T21:44:30+00:00");
    }

    #[test]
    fn dispatch_fuel_mix_preserves_repeated_fallback_snapshots() {
        let payload = br#""C","Dispatch Fuel Mix Report"
"H","Date","Time","Fuel Category","Fuel Category Rollup","Gen Mw","Marginal Flag"
"D","11/01/2026","01:30:00","Natural Gas","Natural Gas",3000,"Yes"
"D","11/01/2026","01:30:00","Natural Gas","Natural Gas",3100,"Yes"
"#;
        let entities = parse_isone_dispatch_fuel_mix(payload, "test", &ctx(), 10);
        assert_eq!(entities.len(), 1);
        assert_eq!(entities[0].properties["latestGenerationMw"], json!(3100.0));
        assert_eq!(
            entities[0].timestamp.to_rfc3339(),
            "2026-11-01T06:30:00+00:00"
        );
    }

    #[test]
    fn dispatch_fuel_mix_omits_multi_hour_change_from_one_hour_field() {
        let payload = br#""C","Dispatch Fuel Mix Report"
"H","Date","Time","Fuel Category","Fuel Category Rollup","Gen Mw","Marginal Flag"
"D","11/28/2026","14:00:00","Natural Gas","Natural Gas",3000,"No"
"D","11/28/2026","16:44:30","Natural Gas","Natural Gas",3848,"No"
"#;
        let entities = parse_isone_dispatch_fuel_mix(payload, "test", &ctx(), 10);
        assert_eq!(entities.len(), 1);
        assert_eq!(
            entities[0].properties["oneHourGenerationChangeMw"],
            json!(null)
        );
        assert_eq!(
            entities[0].properties["trendState"],
            json!("output-change-unavailable")
        );
    }

    #[test]
    fn reliability_forecast_uses_latest_publication_per_region_hour() {
        let payload =
            br#""C","ISO New England Inc. Three Day Reliability Region Demand Forecast Report"
"H","Forecast Date","Hour","Reliability Region","MW","%","Published Date"
"D","11/28/2026","01",".Z.CONNECTICUT",2480.0,22.9,"11/27/2026 12:00:00"
"D","11/28/2026","01",".Z.CONNECTICUT",2490.0,23.0,"11/27/2026 16:00:00"
"D","11/28/2026","02",".Z.CONNECTICUT",2400.0,23.0,"11/27/2026 16:00:00"
"#;
        let entities = parse_isone_reliability_load_forecast(payload, "test", &ctx(), 8);
        assert_eq!(entities.len(), 1);
        assert_eq!(
            entities[0].properties["firstForecastDemandMw"],
            json!(2490.0)
        );
        assert_eq!(entities[0].properties["horizonHighMw"], json!(2490.0));
        assert_eq!(entities[0].properties["horizonLowMw"], json!(2400.0));
        assert_eq!(
            entities[0].properties["peakForecastDate"],
            json!("11/28/2026")
        );
        assert_eq!(
            entities[0].properties["troughForecastDate"],
            json!("11/28/2026")
        );
    }

    #[test]
    fn parses_transfer_capability_interfaces() {
        let payload = br#""C","Total Transfer Capability Report"
"H","Day","Hour Ending","New York North Import Limit MW","New York North Export Limit MW","New Brunswick Import Limit MW","New Brunswick Export Limit MW"
"D","11/28/2026",01,1600,1200,1000,200
"D","11/28/2026",02,1500,1100,900,150
"#;
        let entities = parse_isone_transfer_capability(payload, "test", &ctx(), 10);
        assert_eq!(entities.len(), 2);
        let ny = entities
            .iter()
            .find(|entity| entity.properties["interfaceName"] == json!("New York North"))
            .unwrap();
        assert_eq!(ny.properties["operatingDayImportLowMw"], json!(1500.0));
        assert_eq!(ny.properties["operatingDayExportHighMw"], json!(1200.0));
    }

    #[test]
    fn transfer_capability_preserves_dst_transition_hours() {
        assert_eq!(
            parse_transfer_capability_time("03/08/2026", "02")
                .unwrap()
                .to_rfc3339(),
            "2026-03-08T07:00:00+00:00"
        );
        assert_eq!(
            parse_transfer_capability_time("11/01/2026", "02")
                .unwrap()
                .to_rfc3339(),
            "2026-11-01T06:00:00+00:00"
        );
        assert_eq!(
            parse_transfer_capability_time("11/01/2026", "02X")
                .unwrap()
                .to_rfc3339(),
            "2026-11-01T07:00:00+00:00"
        );
    }

    #[test]
    fn parses_fiveminute_system_load() {
        let payload = br#""C","Real-Time Five-Minute System Load Report"
"H","Date/Time","Total Load","Native Load","Asset Related Load","Total Load With Estimated Solar","Native Load With Estimated Solar"
"D","11/28/2026 15:00:00",12000.0,11900.0,100.0,12100.0,12000.0
"D","11/28/2026 15:05:00",12600.0,12480.0,120.0,12710.0,12590.0
"#;
        let entities = parse_isone_fiveminute_system_load(payload, "test", &ctx(), 1);
        assert_eq!(entities.len(), 1);
        assert_eq!(entities[0].properties["latestTotalLoadMw"], json!(12600.0));
        assert_eq!(entities[0].properties["operatingDayLowMw"], json!(12000.0));
        assert_eq!(
            entities[0].properties["loadTrendState"],
            json!("load-rising-strongly")
        );
    }
}
