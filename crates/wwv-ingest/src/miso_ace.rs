use crate::support::{count_zero_crossings, valid_coordinates};
use crate::yahoo::{entity_with_context, shared_correlation_properties, SourceContext};
use chrono::{DateTime, FixedOffset, NaiveDateTime, TimeZone, Utc};
use serde_json::{json, Value};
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
    let naive = NaiveDateTime::parse_from_str(value.trim(), "%Y-%m-%d %l:%M:%S %p")
        .or_else(|_| NaiveDateTime::parse_from_str(value.trim(), "%Y-%m-%d %I:%M:%S %p"))
        .ok()?;
    FixedOffset::west_opt(5 * 60 * 60)?
        .from_local_datetime(&naive)
        .single()
        .map(|timestamp| timestamp.with_timezone(&Utc))
}

fn imbalance_state(latest_abs: f64) -> &'static str {
    if latest_abs >= 300.0 {
        "large-area-control-error-magnitude"
    } else if latest_abs >= 100.0 {
        "elevated-area-control-error-magnitude"
    } else {
        "normal-area-control-error-magnitude"
    }
}

pub fn parse_miso_area_control_error(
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
    let mut series = payload
        .get("ACE")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
        .iter()
        .filter_map(|row| {
            let timestamp = row
                .get("instantEST")
                .and_then(Value::as_str)
                .and_then(parse_est_timestamp)?;
            let ace = number(row.get("value"))?;
            Some((timestamp, ace))
        })
        .collect::<Vec<_>>();
    series.sort_by_key(|(timestamp, _)| *timestamp);
    series.dedup_by_key(|(timestamp, _)| *timestamp);
    let Some((latest_timestamp, latest_ace)) = series.last().copied() else {
        return vec![];
    };
    let values = series.iter().map(|(_, ace)| *ace).collect::<Vec<_>>();
    let first = values.first().copied().unwrap_or(latest_ace);
    let low = values.iter().copied().reduce(f64::min);
    let high = values.iter().copied().reduce(f64::max);
    let midpoint = low.zip(high).map(|(low, high)| (low + high) / 2.0);
    let average = (!values.is_empty()).then_some(values.iter().sum::<f64>() / values.len() as f64);
    let mean_absolute = (!values.is_empty())
        .then_some(values.iter().map(|value| value.abs()).sum::<f64>() / values.len() as f64);
    let max_absolute = values.iter().copied().map(f64::abs).reduce(f64::max);
    let range_position = low.zip(high).and_then(|(low, high)| {
        let range = high - low;
        (range > 0.0).then_some((latest_ace - low) / range)
    });
    let change = latest_ace - first;
    let deltas = series
        .windows(2)
        .map(|window| window[1].1 - window[0].1)
        .collect::<Vec<_>>();
    let mean_absolute_step_change = (!deltas.is_empty())
        .then_some(deltas.iter().map(|delta| delta.abs()).sum::<f64>() / deltas.len() as f64);
    let max_absolute_step_change = deltas.iter().copied().map(f64::abs).reduce(f64::max);
    let zero_crossings =
        count_zero_crossings(&series.iter().map(|(_, ace)| *ace).collect::<Vec<_>>());
    let variance = average.map(|mean| {
        values
            .iter()
            .map(|value| {
                let delta = value - mean;
                delta * delta
            })
            .sum::<f64>()
            / values.len() as f64
    });
    let standard_deviation = variance.map(f64::sqrt);
    let state = imbalance_state(latest_ace.abs());
    let trend_state = if latest_ace.abs() >= 300.0 {
        "large-instantaneous-imbalance"
    } else if mean_absolute_step_change.is_some_and(|change| change >= 100.0) {
        "volatile-imbalance"
    } else if zero_crossings >= 3 {
        "oscillating-imbalance"
    } else {
        "stable-imbalance"
    };

    let mut entity = entity_with_context(
        "miso-area-control-error".to_owned(),
        plugin_id,
        context,
        latest_timestamp,
        "MISO Area Control Error".to_owned(),
    );
    let mut properties = shared_correlation_properties(context);
    properties.insert("newsCategory".into(), json!("power-system-imbalance"));
    properties.insert("market".into(), json!("MISO area control error"));
    properties.insert("latestAceMw".into(), json!(latest_ace));
    properties.insert("absoluteAceMw".into(), json!(latest_ace.abs()));
    properties.insert("windowOpenAceMw".into(), json!(first));
    properties.insert("windowLowAceMw".into(), json!(low));
    properties.insert("windowHighAceMw".into(), json!(high));
    properties.insert("windowAverageAceMw".into(), json!(average));
    properties.insert("windowMeanAbsoluteAceMw".into(), json!(mean_absolute));
    properties.insert("windowMaxAbsoluteAceMw".into(), json!(max_absolute));
    properties.insert("aceStandardDeviationMw".into(), json!(standard_deviation));
    properties.insert("aceChangeMw".into(), json!(change));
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
    properties.insert("imbalanceState".into(), json!(state));
    properties.insert("observationCount".into(), json!(series.len()));
    properties.insert(
        "signMeaning".into(),
        json!("ACE sign is exposed in MISO source-native orientation. The endpoint does not define whether a positive value represents over-generation or under-generation, so this source measures imbalance magnitude and volatility without assigning a supply direction."),
    );
    properties.insert(
        "keyLevels".into(),
        json!([
            {"type":"negative-large-reference","label":"Analytical large negative ACE magnitude","value":-300.0,"unit":"MW"},
            {"type":"negative-elevated-reference","label":"Analytical elevated negative ACE magnitude","value":-100.0,"unit":"MW"},
            {"type":"zero","label":"Balanced ACE","value":0.0,"unit":"MW"},
            {"type":"positive-elevated-reference","label":"Analytical elevated positive ACE magnitude","value":100.0,"unit":"MW"},
            {"type":"positive-large-reference","label":"Analytical large positive ACE magnitude","value":300.0,"unit":"MW"},
            {"type":"window-low","label":"Observation-window low ACE","value":low,"unit":"MW"},
            {"type":"window-high","label":"Observation-window high ACE","value":high,"unit":"MW"}
        ]),
    );
    properties.insert(
        "marketStructureAnalysis".into(),
        json!({
            "alias":"MSA",
            "scope":"MISO rolling thirty-second area control error",
            "trendState":trend_state,
            "supportLevel":low,
            "resistanceLevel":high,
            "midpointLevel":midpoint,
            "rangePosition":range_position,
            "standardDeviationMw":standard_deviation,
            "meanAbsoluteStepChangeMw":mean_absolute_step_change,
            "maxAbsoluteStepChangeMw":max_absolute_step_change,
            "zeroCrossingCount":zero_crossings,
            "interpretation":"Area control error magnitude and volatility measure real-time balancing stress. Large or rapidly oscillating ACE can precede ancillary-service scarcity, reserve deployment, and power-price volatility. The 100 and 300 MW levels are analytical references, not official MISO thresholds."
        }),
    );
    properties.insert(
        "timestampMeaning".into(),
        json!("MISO ACE instantEST timestamps are labelled EST and interpreted as fixed Eastern Standard Time, converted to UTC."),
    );
    properties.insert("locationName".into(), json!(context.anchor_label));
    properties.insert(
        "locationType".into(),
        json!("power-system-imbalance-monitor"),
    );
    properties.insert("isEventLocation".into(), json!(false));
    properties.insert(
        "geographicMeaning".into(),
        json!("Entity is anchored to the MISO market operations area because ACE is a system balancing metric rather than a physical asset location."),
    );
    if let Some(keys) = properties
        .get("correlationKeys")
        .and_then(Value::as_array)
        .cloned()
    {
        let mut keys = keys;
        keys.push(json!("energy:miso-power"));
        keys.push(json!("power-imbalance:miso"));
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
            latitude: 39.978,
            longitude: -86.118,
            anchor_label: "MISO market operations".into(),
            theme: "power-markets".into(),
            asset_class: "energy".into(),
            keywords: vec![],
            related_layers: vec![],
        }
    }

    #[test]
    fn parses_ace_levels_volatility_and_fixed_est() {
        let payload =
            br#"{"MktDay":"07-01-2026","RefId":"01-Jul-2026 - Interval 15:00:00 EST","ACE":[
            {"instantEST":"2026-07-01 2:59:00 PM","value":"80"},
            {"instantEST":"2026-07-01 2:59:30 PM","value":"-120"},
            {"instantEST":"2026-07-01 3:00:00 PM","value":"350"}
        ]}"#;
        let entities = parse_miso_area_control_error(payload, "test", &ctx(), 1);
        assert_eq!(entities.len(), 1);
        let entity = &entities[0];
        assert_eq!(entity.properties["latestAceMw"], json!(350.0));
        assert_eq!(
            entity.properties["imbalanceState"],
            json!("large-area-control-error-magnitude")
        );
        assert_eq!(entity.properties["zeroCrossingCount"], json!(2));
        assert_eq!(entity.timestamp.to_rfc3339(), "2026-07-01T20:00:00+00:00");
    }

    #[test]
    fn zero_ace_values_do_not_create_false_crossings() {
        let payload =
            br#"{"MktDay":"07-01-2026","RefId":"01-Jul-2026 - Interval 15:00:30 EST","ACE":[
            {"instantEST":"2026-07-01 2:59:00 PM","value":"-80"},
            {"instantEST":"2026-07-01 2:59:30 PM","value":"0"},
            {"instantEST":"2026-07-01 3:00:00 PM","value":"-120"},
            {"instantEST":"2026-07-01 3:00:30 PM","value":"75"}
        ]}"#;
        let entities = parse_miso_area_control_error(payload, "test", &ctx(), 1);
        assert_eq!(entities[0].properties["zeroCrossingCount"], json!(1));
    }
}
