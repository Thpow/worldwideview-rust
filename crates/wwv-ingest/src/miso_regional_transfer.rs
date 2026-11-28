use crate::support::valid_coordinates;
use crate::yahoo::{entity_with_context, shared_correlation_properties, SourceContext};
use chrono::{DateTime, FixedOffset, NaiveDateTime, TimeZone, Utc};
use serde_json::{json, Value};
use wwv_core::GeoEntity;

#[derive(Clone, Copy)]
struct TransferRow {
    timestamp: DateTime<Utc>,
    north_south_limit: Option<f64>,
    south_north_limit: Option<f64>,
    raw_flow: f64,
    uds_flow: Option<f64>,
}

fn number(value: Option<&Value>) -> Option<f64> {
    match value? {
        Value::String(raw) => raw.replace(',', "").parse::<f64>().ok(),
        Value::Number(number) => number.as_f64(),
        _ => None,
    }
    .filter(|number| number.is_finite())
}

fn parse_est_timestamp(value: &str) -> Option<DateTime<Utc>> {
    let naive = NaiveDateTime::parse_from_str(value.trim(), "%Y-%m-%d %l:%M:%S %p")
        .or_else(|_| NaiveDateTime::parse_from_str(value.trim(), "%Y-%m-%d %I:%M:%S %p"))
        .ok()?;
    FixedOffset::west_opt(5 * 60 * 60)?
        .from_local_datetime(&naive)
        .single()
        .map(|timestamp| timestamp.with_timezone(&Utc))
}

fn transfer_direction(flow: f64) -> &'static str {
    if flow > 0.0 {
        "positive-south-to-north-inferred"
    } else if flow < 0.0 {
        "negative-north-to-south-inferred"
    } else {
        "balanced"
    }
}

fn utilization_state(utilization: Option<f64>) -> &'static str {
    match utilization {
        Some(value) if value >= 0.9 => "near-directional-transfer-limit",
        Some(value) if value >= 0.7 => "elevated-directional-transfer-utilization",
        Some(_) => "within-directional-transfer-limits",
        None => "transfer-limit-unavailable",
    }
}

pub fn parse_miso_regional_transfer(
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
    let mut rows = payload
        .get("Interval")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
        .iter()
        .filter_map(|row| {
            let timestamp = row
                .get("instantEST")
                .and_then(Value::as_str)
                .and_then(parse_est_timestamp)?;
            let raw_flow = number(row.get("RAW_MW"))?;
            Some(TransferRow {
                timestamp,
                north_south_limit: number(row.get("NORTH_SOUTH_LIMIT")),
                south_north_limit: number(row.get("SOUTH_NORTH_LIMIT")),
                raw_flow,
                uds_flow: number(row.get("UDSFLOW_MW")),
            })
        })
        .collect::<Vec<_>>();
    rows.sort_by_key(|row| row.timestamp);
    rows.dedup_by_key(|row| row.timestamp);
    let Some(latest) = rows.last().copied() else {
        return vec![];
    };
    let first = rows.first().copied().unwrap_or(latest);
    let values = rows.iter().map(|row| row.raw_flow).collect::<Vec<_>>();
    let low = values.iter().copied().reduce(f64::min);
    let high = values.iter().copied().reduce(f64::max);
    let midpoint = low.zip(high).map(|(low, high)| (low + high) / 2.0);
    let average = (!values.is_empty()).then_some(values.iter().sum::<f64>() / values.len() as f64);
    let range_position = low.zip(high).and_then(|(low, high)| {
        let range = high - low;
        (range > 0.0).then_some((latest.raw_flow - low) / range)
    });
    let change = latest.raw_flow - first.raw_flow;
    let value_minutes_ago = |minutes: i64| {
        rows.iter()
            .rev()
            .find(|row| row.timestamp <= latest.timestamp - chrono::Duration::minutes(minutes))
            .map(|row| row.raw_flow)
    };
    let change_15m = value_minutes_ago(15).map(|prior| latest.raw_flow - prior);
    let change_60m = value_minutes_ago(60).map(|prior| latest.raw_flow - prior);
    let directional_limit = if latest.raw_flow >= 0.0 {
        latest.south_north_limit
    } else {
        latest.north_south_limit.map(f64::abs)
    };
    let limit_utilization = directional_limit
        .filter(|limit| *limit > 0.0)
        .map(|limit| latest.raw_flow.abs() / limit);
    let directional_headroom = directional_limit.map(|limit| limit - latest.raw_flow.abs());
    let state = utilization_state(limit_utilization);
    let direction = transfer_direction(latest.raw_flow);
    let trend_state = if limit_utilization.is_some_and(|utilization| utilization >= 0.9) {
        "transfer-constrained"
    } else if change_60m.is_some_and(|delta| delta > 250.0) {
        "positive-transfer-ramping-up"
    } else if change_60m.is_some_and(|delta| delta < -250.0) {
        "positive-transfer-ramping-down"
    } else {
        "transfer-range-bound"
    };

    let mut entity = entity_with_context(
        "miso-regional-directional-transfer".to_owned(),
        plugin_id,
        context,
        latest.timestamp,
        "MISO Regional Directional Transfer".to_owned(),
    );
    let mut properties = shared_correlation_properties(context);
    properties.insert("newsCategory".into(), json!("power-regional-transfer"));
    properties.insert("market".into(), json!("MISO regional directional transfer"));
    properties.insert("rawFlowMw".into(), json!(latest.raw_flow));
    properties.insert("udsFlowMw".into(), json!(latest.uds_flow));
    properties.insert("northSouthLimitMw".into(), json!(latest.north_south_limit));
    properties.insert("southNorthLimitMw".into(), json!(latest.south_north_limit));
    properties.insert("directionalLimitMw".into(), json!(directional_limit));
    properties.insert(
        "directionalLimitUtilization".into(),
        json!(limit_utilization),
    );
    properties.insert("directionalHeadroomMw".into(), json!(directional_headroom));
    properties.insert("flowDirection".into(), json!(direction));
    properties.insert("windowOpenFlowMw".into(), json!(first.raw_flow));
    properties.insert("windowLowFlowMw".into(), json!(low));
    properties.insert("windowHighFlowMw".into(), json!(high));
    properties.insert("windowAverageFlowMw".into(), json!(average));
    properties.insert("flowChangeMw".into(), json!(change));
    properties.insert("flowChange15mMw".into(), json!(change_15m));
    properties.insert("flowChange60mMw".into(), json!(change_60m));
    properties.insert("windowRangePosition".into(), json!(range_position));
    properties.insert("transferState".into(), json!(state));
    properties.insert("observationCount".into(), json!(rows.len()));
    properties.insert(
        "directionMeaning".into(),
        json!("Positive RAW_MW is interpreted as South-to-North and negative RAW_MW as North-to-South because those signs align with the positive SOUTH_NORTH_LIMIT and negative NORTH_SOUTH_LIMIT fields. UDSFLOW_MW is exposed under its source-native name because MISO does not define it in the endpoint payload."),
    );
    properties.insert(
        "keyLevels".into(),
        json!([
            {"type":"north-south-limit","label":"North-to-South transfer limit","value":latest.north_south_limit,"unit":"MW"},
            {"type":"zero-flow","label":"Balanced regional transfer","value":0.0,"unit":"MW"},
            {"type":"window-low","label":"Observation-window low flow","value":low,"unit":"MW"},
            {"type":"window-midpoint","label":"Observation-window midpoint flow","value":midpoint,"unit":"MW"},
            {"type":"window-high","label":"Observation-window high flow","value":high,"unit":"MW"},
            {"type":"south-north-limit","label":"South-to-North transfer limit","value":latest.south_north_limit,"unit":"MW"}
        ]),
    );
    properties.insert(
        "marketStructureAnalysis".into(),
        json!({
            "alias":"MSA",
            "scope":"MISO rolling regional directional transfer",
            "trendState":trend_state,
            "supportLevel":low,
            "resistanceLevel":high,
            "midpointLevel":midpoint,
            "rangePosition":range_position,
            "directionalLimitUtilization":limit_utilization,
            "directionalHeadroomMw":directional_headroom,
            "flowChange15mMw":change_15m,
            "flowChange60mMw":change_60m,
            "interpretation":"Regional transfer utilization measures internal North/South transmission stress. Approaching the directional limit raises the probability of binding constraints, zonal price separation, scarcity pricing, and power-spread volatility."
        }),
    );
    properties.insert(
        "timestampMeaning".into(),
        json!("MISO regional-transfer instantEST timestamps are labelled EST and interpreted as fixed Eastern Standard Time, converted to UTC."),
    );
    properties.insert("locationName".into(), json!(context.anchor_label));
    properties.insert(
        "locationType".into(),
        json!("power-regional-transfer-interface"),
    );
    properties.insert("isEventLocation".into(), json!(false));
    properties.insert(
        "geographicMeaning".into(),
        json!("Entity is anchored near the broad MISO North/South transfer interface because transfer flow is an aggregate across many transmission elements rather than a single physical asset."),
    );
    if let Some(keys) = properties
        .get("correlationKeys")
        .and_then(Value::as_array)
        .cloned()
    {
        let mut keys = keys;
        keys.push(json!("energy:miso-power"));
        keys.push(json!("power-transfer:miso-north-south"));
        keys.push(json!("market:us-energy"));
        keys.push(json!("commodity:natural-gas"));
        keys.push(json!("theme:grid-stress"));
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
            latitude: 36.5,
            longitude: -89.5,
            anchor_label: "MISO North/South transfer interface".into(),
            theme: "power-markets".into(),
            asset_class: "energy".into(),
            keywords: vec![],
            related_layers: vec![],
        }
    }

    #[test]
    fn parses_transfer_limits_utilization_and_fixed_est() {
        let payload = br#"{"RefId":"01-Jul-2026 - Interval 3:15 EST","Interval":[
            {"instantEST":"2026-07-01 2:45:00 PM","NORTH_SOUTH_LIMIT":"-3000","SOUTH_NORTH_LIMIT":"2500","RAW_MW":"1800","UDSFLOW_MW":"1000"},
            {"instantEST":"2026-07-01 3:15:00 PM","NORTH_SOUTH_LIMIT":"-3000","SOUTH_NORTH_LIMIT":"2500","RAW_MW":"2250","UDSFLOW_MW":"1100"}
        ]}"#;
        let entities = parse_miso_regional_transfer(payload, "test", &ctx(), 1);
        assert_eq!(entities.len(), 1);
        let entity = &entities[0];
        assert_eq!(entity.properties["rawFlowMw"], json!(2250.0));
        assert_eq!(entity.properties["directionalLimitUtilization"], json!(0.9));
        assert_eq!(
            entity.properties["transferState"],
            json!("near-directional-transfer-limit")
        );
        assert_eq!(entity.timestamp.to_rfc3339(), "2026-07-01T20:15:00+00:00");
    }
}
