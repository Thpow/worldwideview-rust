use crate::support::{count_zero_crossings, valid_coordinates};
use crate::yahoo::{entity_with_context, shared_correlation_properties, SourceContext};
use chrono::{DateTime, FixedOffset, NaiveDateTime, TimeZone, Utc};
use serde_json::{json, Value};
use std::collections::HashMap;
use wwv_core::GeoEntity;

fn number(value: Option<&Value>) -> Option<f64> {
    match value? {
        Value::String(raw) => raw.replace(',', "").parse::<f64>().ok(),
        Value::Number(number) => number.as_f64(),
        _ => None,
    }
    .filter(|number| number.is_finite())
}

fn parse_est_timestamp(value: &str) -> Option<DateTime<Utc>> {
    let naive = NaiveDateTime::parse_from_str(value.trim(), "%Y-%m-%d %H:%M:%S").ok()?;
    FixedOffset::west_opt(5 * 60 * 60)?
        .from_local_datetime(&naive)
        .single()
        .map(|timestamp| timestamp.with_timezone(&Utc))
}

fn interface_reference(interface: &str, context: &SourceContext) -> (f64, f64, String) {
    let (latitude, longitude, label) = match interface {
        "AECI" => (38.600, -92.200, "MISO-AECI seam reference"),
        "LGEE" => (38.200, -85.700, "MISO-LG&E/KU seam reference"),
        "MHEB" => (49.000, -96.000, "MISO-Manitoba Hydro seam reference"),
        "ONT" => (42.900, -82.500, "MISO-Ontario seam reference"),
        "PJM" => (40.000, -85.000, "MISO-PJM seam reference"),
        "SOCO" => (32.500, -88.000, "MISO-Southern Company seam reference"),
        "SPA" => (
            35.500,
            -92.000,
            "MISO-Southwestern Power Administration seam reference",
        ),
        "SWPP" => (37.500, -97.000, "MISO-SPP seam reference"),
        "TVA" => (35.800, -86.500, "MISO-TVA seam reference"),
        _ => (
            context.latitude,
            context.longitude,
            "MISO system interchange reference",
        ),
    };
    (latitude, longitude, label.to_owned())
}

fn flow_trend(change: f64) -> &'static str {
    if change > 100.0 {
        "scheduled-flow-rising"
    } else if change < -100.0 {
        "scheduled-flow-falling"
    } else {
        "scheduled-flow-range-bound"
    }
}

pub fn parse_miso_scheduled_interchange(
    bytes: &[u8],
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
) -> Vec<GeoEntity> {
    if !valid_coordinates(context.latitude, context.longitude) || limit == 0 {
        return vec![];
    }
    let Ok(payload) = serde_json::from_slice::<Value>(bytes) else {
        return vec![];
    };
    let rows = payload
        .get("instance")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut series: HashMap<String, Vec<(DateTime<Utc>, f64)>> = HashMap::new();
    for row in rows {
        let Some(object) = row.as_object() else {
            continue;
        };
        let Some(timestamp) = object
            .get("timestamp")
            .and_then(Value::as_str)
            .and_then(parse_est_timestamp)
        else {
            continue;
        };
        for (interface, value) in object {
            if interface == "timestamp" {
                continue;
            }
            let Some(flow) = number(Some(value)) else {
                continue;
            };
            series
                .entry(interface.clone())
                .or_default()
                .push((timestamp, flow));
        }
    }
    let mut interfaces = series.keys().cloned().collect::<Vec<_>>();
    interfaces.sort_by_key(|interface| {
        if interface == "MISO" {
            (0, interface.clone())
        } else {
            (1, interface.clone())
        }
    });
    let mut entities = Vec::new();
    for interface in interfaces {
        if entities.len() >= limit {
            break;
        }
        let Some(rows) = series.get_mut(&interface) else {
            continue;
        };
        rows.sort_by_key(|(timestamp, _)| *timestamp);
        rows.dedup_by_key(|(timestamp, _)| *timestamp);
        let Some((latest_timestamp, latest_flow)) = rows.last().copied() else {
            continue;
        };
        let first = rows.first().map(|(_, flow)| *flow).unwrap_or(latest_flow);
        let values = rows.iter().map(|(_, flow)| *flow).collect::<Vec<_>>();
        let low = values.iter().copied().reduce(f64::min);
        let high = values.iter().copied().reduce(f64::max);
        let midpoint = low.zip(high).map(|(low, high)| (low + high) / 2.0);
        let average =
            (!values.is_empty()).then_some(values.iter().sum::<f64>() / values.len() as f64);
        let range_position = low.zip(high).and_then(|(low, high)| {
            let range = high - low;
            (range > 0.0).then_some((latest_flow - low) / range)
        });
        let change = latest_flow - first;
        let change_pct = (first != 0.0).then_some(change / first.abs());
        let deltas = rows
            .windows(2)
            .map(|window| window[1].1 - window[0].1)
            .collect::<Vec<_>>();
        let mean_absolute_step_change = (!deltas.is_empty())
            .then_some(deltas.iter().map(|delta| delta.abs()).sum::<f64>() / deltas.len() as f64);
        let max_absolute_step_change = deltas.iter().copied().map(f64::abs).reduce(f64::max);
        let zero_crossings =
            count_zero_crossings(&rows.iter().map(|(_, flow)| *flow).collect::<Vec<_>>());
        let trend = flow_trend(change);
        let latest_direction = if interface == "MISO" {
            if latest_flow < 0.0 {
                "net-import-into-miso"
            } else if latest_flow > 0.0 {
                "net-export-from-miso"
            } else {
                "balanced"
            }
        } else {
            "source-native-sign"
        };
        let (latitude, longitude, reference_label) = interface_reference(&interface, context);
        let mut interface_context = context.clone();
        interface_context.latitude = latitude;
        interface_context.longitude = longitude;
        interface_context.anchor_label = reference_label;
        let mut entity = entity_with_context(
            format!(
                "miso-scheduled-interchange-{}",
                interface.to_ascii_lowercase()
            ),
            plugin_id,
            &interface_context,
            latest_timestamp,
            if interface == "MISO" {
                "MISO Net Scheduled Interchange".to_owned()
            } else {
                format!("MISO-{interface} Scheduled Interchange")
            },
        );
        let mut properties = shared_correlation_properties(&interface_context);
        properties.insert("newsCategory".into(), json!("power-interchange-flows"));
        properties.insert("market".into(), json!("MISO net scheduled interchange"));
        properties.insert("interface".into(), json!(interface));
        properties.insert("latestScheduledFlowMw".into(), json!(latest_flow));
        properties.insert("absoluteScheduledFlowMw".into(), json!(latest_flow.abs()));
        properties.insert("flowDirection".into(), json!(latest_direction));
        properties.insert("windowOpenFlowMw".into(), json!(first));
        properties.insert("windowLowFlowMw".into(), json!(low));
        properties.insert("windowHighFlowMw".into(), json!(high));
        properties.insert("windowAverageFlowMw".into(), json!(average));
        properties.insert("flowChangeMw".into(), json!(change));
        properties.insert("flowChangePct".into(), json!(change_pct));
        properties.insert("windowRangePosition".into(), json!(range_position));
        properties.insert(
            "meanAbsoluteStepChangeMw".into(),
            json!(mean_absolute_step_change),
        );
        properties.insert(
            "maxAbsoluteStepChangeMw".into(),
            json!(max_absolute_step_change),
        );
        properties.insert("zeroCrossingCount".into(), json!(zero_crossings));
        properties.insert("observationCount".into(), json!(rows.len()));
        properties.insert(
            "flowSignMeaning".into(),
            json!("MISO's snapshot labels negative system interchange as scheduled imports and positive values as scheduled exports. Interface-level signs are exposed in source-native orientation because the endpoint does not separately document each tie direction."),
        );
        properties.insert(
            "keyLevels".into(),
            json!([
                {"type":"zero-flow","label":"Balanced scheduled interchange","value":0.0,"unit":"MW"},
                {"type":"window-low","label":"Observation-window low flow","value":low,"unit":"MW"},
                {"type":"window-midpoint","label":"Observation-window midpoint flow","value":midpoint,"unit":"MW"},
                {"type":"window-high","label":"Observation-window high flow","value":high,"unit":"MW"},
                {"type":"latest-flow","label":"Latest scheduled flow","value":latest_flow,"unit":"MW"}
            ]),
        );
        properties.insert(
            "marketStructureAnalysis".into(),
            json!({
                "alias":"MSA",
                "scope":"MISO rolling five-minute net scheduled interchange",
                "trendState":trend,
                "supportLevel":low,
                "resistanceLevel":high,
                "midpointLevel":midpoint,
                "rangePosition":range_position,
                "meanAbsoluteStepChangeMw":mean_absolute_step_change,
                "maxAbsoluteStepChangeMw":max_absolute_step_change,
                "zeroCrossingCount":zero_crossings,
                "interpretation":"Scheduled interchange links MISO prices with neighboring markets and can transmit scarcity or surplus conditions across seams. Rapid step changes and zero crossings signal shifting regional power balance and cross-market spread pressure."
            }),
        );
        properties.insert(
            "timestampMeaning".into(),
            json!("MISO interchange timestamps are unlabelled market-local values interpreted as fixed Eastern Standard Time, converted to UTC."),
        );
        properties.insert("locationName".into(), json!(interface_context.anchor_label));
        properties.insert("locationType".into(), json!("power-market-seam"));
        properties.insert("isEventLocation".into(), json!(false));
        properties.insert(
            "geographicMeaning".into(),
            json!("Coordinates are approximate seam/market reference points because interchange is aggregated across transmission ties rather than located at one physical asset."),
        );
        if let Some(keys) = properties
            .get("correlationKeys")
            .and_then(Value::as_array)
            .cloned()
        {
            let mut keys = keys;
            keys.push(json!("energy:miso-power"));
            keys.push(json!(format!(
                "power-interchange:{}",
                interface.to_ascii_lowercase()
            )));
            keys.push(json!("market:us-energy"));
            keys.push(json!("commodity:natural-gas"));
            keys.push(json!("theme:cross-market-power-spreads"));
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
            latitude: 39.978,
            longitude: -86.118,
            anchor_label: "MISO system".into(),
            theme: "power-markets".into(),
            asset_class: "energy".into(),
            keywords: vec![],
            related_layers: vec![],
        }
    }

    #[test]
    fn parses_interface_interchange_series() {
        let payload = br#"{"instance":[
            {"timestamp":"2026-07-01 14:55:00","PJM":"-500","SWPP":"300","MISO":"-1800"},
            {"timestamp":"2026-07-01 15:00:00","PJM":"-650","SWPP":"250","MISO":"-2000"}
        ]}"#;
        let entities = parse_miso_scheduled_interchange(payload, "test", &ctx(), 10);
        assert_eq!(entities.len(), 3);
        let miso = entities
            .iter()
            .find(|entity| entity.properties["interface"] == json!("MISO"))
            .unwrap();
        assert_eq!(miso.properties["latestScheduledFlowMw"], json!(-2000.0));
        assert_eq!(
            miso.properties["flowDirection"],
            json!("net-import-into-miso")
        );
        assert_eq!(miso.timestamp.to_rfc3339(), "2026-07-01T20:00:00+00:00");
        let pjm = entities
            .iter()
            .find(|entity| entity.properties["interface"] == json!("PJM"))
            .unwrap();
        assert_eq!(pjm.properties["flowChangeMw"], json!(-150.0));
        assert_eq!(pjm.latitude, 40.0);
    }

    #[test]
    fn zero_interchange_values_do_not_create_false_crossings() {
        let payload = br#"{"instance":[
            {"timestamp":"2026-07-01 14:55:00","PJM":"-500"},
            {"timestamp":"2026-07-01 15:00:00","PJM":"0"},
            {"timestamp":"2026-07-01 15:05:00","PJM":"-450"},
            {"timestamp":"2026-07-01 15:10:00","PJM":"125"}
        ]}"#;
        let entities = parse_miso_scheduled_interchange(payload, "test", &ctx(), 10);
        let pjm = entities
            .iter()
            .find(|entity| entity.properties["interface"] == json!("PJM"))
            .unwrap();
        assert_eq!(pjm.properties["zeroCrossingCount"], json!(1));
    }
}
