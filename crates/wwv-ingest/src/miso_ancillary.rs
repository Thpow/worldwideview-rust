use crate::support::valid_coordinates;
use crate::yahoo::{entity_with_context, shared_correlation_properties, SourceContext};
use chrono::{DateTime, FixedOffset, NaiveDate, NaiveTime, TimeZone, Utc};
use serde_json::{json, Value};
use wwv_core::GeoEntity;

struct ZoneProfile {
    number: &'static str,
    slug: &'static str,
    label: &'static str,
    latitude: f64,
    longitude: f64,
}

const ZONES: &[ZoneProfile] = &[
    ZoneProfile {
        number: "1",
        slug: "reserve-zone-1",
        label: "Reserve Zone 1",
        latitude: 45.5,
        longitude: -94.0,
    },
    ZoneProfile {
        number: "2",
        slug: "reserve-zone-2",
        label: "Reserve Zone 2",
        latitude: 44.5,
        longitude: -88.5,
    },
    ZoneProfile {
        number: "3",
        slug: "reserve-zone-3",
        label: "Reserve Zone 3",
        latitude: 43.3,
        longitude: -84.5,
    },
    ZoneProfile {
        number: "4",
        slug: "reserve-zone-4",
        label: "Reserve Zone 4",
        latitude: 39.8,
        longitude: -89.4,
    },
    ZoneProfile {
        number: "5",
        slug: "reserve-zone-5",
        label: "Reserve Zone 5",
        latitude: 38.6,
        longitude: -92.6,
    },
    ZoneProfile {
        number: "6",
        slug: "reserve-zone-6",
        label: "Reserve Zone 6",
        latitude: 38.2,
        longitude: -86.2,
    },
    ZoneProfile {
        number: "7",
        slug: "reserve-zone-7",
        label: "Reserve Zone 7",
        latitude: 30.1,
        longitude: -94.1,
    },
    ZoneProfile {
        number: "8",
        slug: "reserve-zone-8",
        label: "Reserve Zone 8",
        latitude: 32.3,
        longitude: -91.5,
    },
];

fn number(value: Option<&Value>) -> Option<f64> {
    match value? {
        Value::String(raw) => raw.parse::<f64>().ok(),
        Value::Number(number) => number.as_f64(),
        _ => None,
    }
    .filter(|number| number.is_finite())
}

fn parse_reference_timestamp(ref_id: &str) -> Option<DateTime<Utc>> {
    let (date_raw, interval_raw) = ref_id.split_once(" - Interval ")?;
    let time_raw = interval_raw.split_whitespace().next()?;
    let date = NaiveDate::parse_from_str(date_raw, "%d-%b-%Y").ok()?;
    let time = NaiveTime::parse_from_str(time_raw, "%H:%M").ok()?;
    let eastern_standard = FixedOffset::west_opt(5 * 60 * 60)?;
    eastern_standard
        .from_local_datetime(&date.and_time(time))
        .single()
        .map(|timestamp| timestamp.with_timezone(&Utc))
}

pub fn parse_miso_ancillary_prices(
    bytes: &[u8],
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
) -> Vec<GeoEntity> {
    if !valid_coordinates(context.latitude, context.longitude) {
        return vec![];
    }
    let Ok(payload) = serde_json::from_slice::<Value>(bytes) else {
        return vec![];
    };
    let Some(mcp_data) = payload.get("MCPData") else {
        return vec![];
    };
    let Some(ref_id) = mcp_data.get("RefId").and_then(Value::as_str) else {
        return vec![];
    };
    let Some(timestamp) = parse_reference_timestamp(ref_id) else {
        return vec![];
    };
    let rows = mcp_data
        .get("RealTimeMCP")
        .and_then(|realtime| realtime.get("Zone"))
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut zones = Vec::new();
    for profile in ZONES {
        let Some(row) = rows
            .iter()
            .find(|row| row.get("number").and_then(Value::as_str) == Some(profile.number))
        else {
            continue;
        };
        let Some(regulation) = number(row.get("GenRegMCP")) else {
            continue;
        };
        zones.push((profile, row.clone(), regulation));
    }
    let regulation_prices = zones
        .iter()
        .map(|(profile, _, price)| (profile.label, *price))
        .collect::<Vec<_>>();
    let unweighted_average = (!regulation_prices.is_empty()).then_some(
        regulation_prices
            .iter()
            .map(|(_, price)| price)
            .sum::<f64>()
            / regulation_prices.len() as f64,
    );
    let highest = regulation_prices
        .iter()
        .max_by(|(_, left), (_, right)| left.total_cmp(right))
        .copied();
    let lowest = regulation_prices
        .iter()
        .min_by(|(_, left), (_, right)| left.total_cmp(right))
        .copied();
    let spread = highest.zip(lowest).map(|((_, high), (_, low))| high - low);
    let midpoint = highest
        .zip(lowest)
        .map(|((_, high), (_, low))| (high + low) / 2.0);

    let mut entities = Vec::new();
    for (profile, row, regulation) in zones {
        let spin = number(row.get("GenSpinMCP"));
        let supplemental = number(row.get("GenSuppMCP"));
        let short_term = number(row.get("StrMcp"));
        let ramp_up = number(row.get("RcpUpMcp"));
        let ramp_down = number(row.get("RcpDownMcp"));
        let demand_regulation = number(row.get("DemandRegMcp"));
        let demand_spin = number(row.get("DemandSpinMcp"));
        let demand_supplemental = number(row.get("DemandSuppMcp"));
        let regulation_scarcity_state = if regulation > 50.0 {
            "acute-regulation-scarcity"
        } else if regulation > 20.0 {
            "elevated-regulation-scarcity"
        } else if regulation > 5.0 {
            "moderate-regulation-value"
        } else {
            "low-regulation-value"
        };
        let mut zone_context = context.clone();
        zone_context.latitude = profile.latitude;
        zone_context.longitude = profile.longitude;
        zone_context.anchor_label = format!("MISO {}", profile.label);
        let mut entity = entity_with_context(
            profile.slug.to_owned(),
            plugin_id,
            &zone_context,
            timestamp,
            format!("MISO {} Ancillary Prices", profile.label),
        );
        let mut properties = shared_correlation_properties(&zone_context);
        properties.insert("newsCategory".into(), json!("power-ancillary-market"));
        properties.insert("market".into(), json!("MISO ancillary services market"));
        properties.insert("reserveZone".into(), json!(profile.number));
        properties.insert("zoneName".into(), json!(profile.label));
        properties.insert("generationRegulationMcp".into(), json!(regulation));
        properties.insert("generationSpinningMcp".into(), json!(spin));
        properties.insert("generationSupplementalMcp".into(), json!(supplemental));
        properties.insert("shortTermReserveMcp".into(), json!(short_term));
        properties.insert("rampUpMcp".into(), json!(ramp_up));
        properties.insert("rampDownMcp".into(), json!(ramp_down));
        properties.insert("demandRegulationMcp".into(), json!(demand_regulation));
        properties.insert("demandSpinningMcp".into(), json!(demand_spin));
        properties.insert("demandSupplementalMcp".into(), json!(demand_supplemental));
        properties.insert("priceUnit".into(), json!("USD/MW"));
        properties.insert(
            "unweightedZoneRegulationAverage".into(),
            json!(unweighted_average),
        );
        properties.insert("crossZoneRegulationSpread".into(), json!(spread));
        properties.insert(
            "regulationScarcityState".into(),
            json!(regulation_scarcity_state),
        );
        properties.insert(
            "keyLevels".into(),
            json!([
                {"type":"cross-zone-low","label":"Lowest zonal regulation MCP","value":lowest.map(|(_, price)| price),"unit":"USD/MW"},
                {"type":"cross-zone-midpoint","label":"Cross-zone regulation midpoint","value":midpoint,"unit":"USD/MW"},
                {"type":"latest-zone-regulation","label":"Latest zone regulation MCP","value":regulation,"unit":"USD/MW"},
                {"type":"cross-zone-high","label":"Highest zonal regulation MCP","value":highest.map(|(_, price)| price),"unit":"USD/MW"}
            ]),
        );
        properties.insert(
            "marketStructureAnalysis".into(),
            json!({
                "alias":"MSA",
                "scope":"MISO current five-minute zonal ancillary-service price snapshot",
                "trendState":"single-interval-spatial-structure",
                "supportLevel":lowest.map(|(_, price)| price),
                "resistanceLevel":highest.map(|(_, price)| price),
                "midpointLevel":midpoint,
                "crossZoneRegulationSpread":spread,
                "regulationScarcityState":regulation_scarcity_state,
                "interpretation":"Zonal regulation and reserve MCPs expose real-time flexibility scarcity, ramping stress, and generator opportunity cost across MISO. Elevated regulation prices often coincide with renewable volatility, congestion, and tight natural-gas generation margins."
            }),
        );
        properties.insert(
            "timestampMeaning".into(),
            json!("End time of the MISO five-minute real-time ancillary-services interval in fixed Eastern Standard Time (EST year-round), converted to UTC."),
        );
        properties.insert("isEventLocation".into(), json!(false));
        properties.insert(
            "geographicMeaning".into(),
            json!("Coordinates are approximate market-zone reference points because this API publishes zone numbers without boundary geometry. Zone labels remain numeric rather than state claims; reserve zones are market aggregation regions rather than point assets."),
        );
        if let Some(keys) = properties
            .get("correlationKeys")
            .and_then(Value::as_array)
            .cloned()
        {
            let mut keys = keys;
            keys.push(json!("energy:miso-power"));
            keys.push(json!("energy:miso-ancillary"));
            keys.push(json!(format!("power-reserve-zone:{}", profile.number)));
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

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx() -> SourceContext {
        SourceContext {
            latitude: 41.8,
            longitude: -89.0,
            anchor_label: "MISO".into(),
            theme: "power-markets".into(),
            asset_class: "energy".into(),
            keywords: vec![],
            related_layers: vec![],
        }
    }

    #[test]
    fn parses_zonal_ancillary_prices_and_fixed_est() {
        let data = br#"{"MCPData":{"RefId":"01-Jul-2026 - Interval 13:40 EST","RealTimeMCP":{"Zone":[
            {"number":"1","GenRegMCP":"12.83","GenSpinMCP":"0.22","GenSuppMCP":"0.01","StrMcp":"0","DemandRegMcp":"12.83","DemandSpinMcp":"0.22","DemandSuppMcp":"0.01","RcpUpMcp":"0","RcpDownMcp":"0"},
            {"number":"8","GenRegMCP":"16.10","GenSpinMCP":"0.30","GenSuppMCP":"0.02","StrMcp":"0","DemandRegMcp":"16.10","DemandSpinMcp":"0.30","DemandSuppMcp":"0.02","RcpUpMcp":"0","RcpDownMcp":"0"}
        ]}}}"#;
        let entities = parse_miso_ancillary_prices(data, "test", &ctx(), 10);
        assert_eq!(entities.len(), 2);
        let zone1 = entities
            .iter()
            .find(|entity| entity.properties["reserveZone"] == json!("1"))
            .unwrap();
        assert_eq!(zone1.properties["generationRegulationMcp"], json!(12.83));
        assert_eq!(
            zone1.properties["crossZoneRegulationSpread"],
            json!(3.2700000000000014)
        );
        assert_eq!(
            zone1.properties["marketStructureAnalysis"]["midpointLevel"],
            json!(14.465)
        );
        assert_eq!(zone1.timestamp.to_rfc3339(), "2026-07-01T18:40:00+00:00");
    }
}
