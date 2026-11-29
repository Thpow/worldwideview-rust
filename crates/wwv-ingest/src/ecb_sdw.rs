use crate::support::{as_f64, parse_timestamp_str};
use crate::yahoo::{entity_with_context, shared_correlation_properties, SourceContext};
use chrono::Utc;
use serde_json::{json, Value};
use wwv_core::GeoEntity;

fn text(value: Option<&Value>) -> Option<String> {
    value
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}

fn mean(values: &[f64]) -> Option<f64> {
    if values.is_empty() {
        None
    } else {
        Some(values.iter().sum::<f64>() / values.len() as f64)
    }
}

fn rounded(value: f64, digits: i32) -> f64 {
    let scale = 10f64.powi(digits);
    (value * scale).round() / scale
}

pub fn parse_ecb_sdw_series(
    payload: &Value,
    plugin_id: &str,
    context: &SourceContext,
    series_label: &str,
    unit: &str,
    limit: usize,
) -> Vec<GeoEntity> {
    let Some(series_map) = payload
        .get("dataSets")
        .and_then(Value::as_array)
        .and_then(|sets| sets.first())
        .and_then(|set| set.get("series"))
        .and_then(Value::as_object)
    else {
        return vec![];
    };
    let time_values = payload
        .get("structure")
        .and_then(|structure| structure.get("dimensions"))
        .and_then(|dimensions| dimensions.get("observation"))
        .and_then(Value::as_array)
        .and_then(|dimensions| dimensions.first())
        .and_then(|dimension| dimension.get("values"))
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let series_dimensions = payload
        .get("structure")
        .and_then(|structure| structure.get("dimensions"))
        .and_then(|dimensions| dimensions.get("series"))
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();

    let mut entities = Vec::new();
    for (series_key, series) in series_map.iter().take(limit) {
        let Some(observations_map) = series.get("observations").and_then(Value::as_object) else {
            continue;
        };
        let mut observations = observations_map
            .iter()
            .filter_map(|(index, value)| {
                let position = index.parse::<usize>().ok()?;
                let number = value
                    .as_array()?
                    .first()
                    .and_then(|value| as_f64(Some(value)))?;
                let time = time_values.get(position)?;
                let period = text(time.get("id")).or_else(|| text(time.get("name")))?;
                let start = text(time.get("start"));
                Some((position, period, start, number))
            })
            .collect::<Vec<_>>();
        observations.sort_by_key(|observation| observation.0);
        if observations.is_empty() {
            continue;
        }
        let values = observations
            .iter()
            .map(|observation| observation.3)
            .collect::<Vec<_>>();
        let Some((_, latest_period, latest_start, latest_value)) = observations.last().cloned()
        else {
            continue;
        };
        let timestamp = latest_start
            .as_deref()
            .and_then(parse_timestamp_str)
            .or_else(|| parse_timestamp_str(&latest_period))
            .unwrap_or_else(Utc::now);
        let previous_value = observations
            .iter()
            .rev()
            .nth(1)
            .map(|observation| observation.3);
        let change = previous_value.map(|previous| latest_value - previous);
        let change_percent = previous_value.and_then(|previous| {
            if previous.abs() > f64::EPSILON {
                Some((latest_value - previous) / previous.abs() * 100.0)
            } else {
                None
            }
        });
        let sma3 = mean(&values.iter().rev().take(3).copied().collect::<Vec<_>>());
        let sma6 = mean(&values.iter().rev().take(6).copied().collect::<Vec<_>>());
        let sma12 = mean(&values.iter().rev().take(12).copied().collect::<Vec<_>>());
        let recent = values.iter().rev().take(12).copied().collect::<Vec<_>>();
        let support = recent.iter().copied().reduce(f64::min);
        let resistance = recent.iter().copied().reduce(f64::max);
        let trend = match (sma3, sma12) {
            (Some(short), Some(long)) if latest_value > short && short > long => {
                "bullish-rate-trend"
            }
            (Some(short), Some(long)) if latest_value < short && short < long => {
                "bearish-rate-trend"
            }
            _ => "mixed-rate-structure",
        };

        let mut dimension_metadata = serde_json::Map::new();
        for (dimension_position, index) in series_key.split(':').enumerate() {
            let Ok(value_index) = index.parse::<usize>() else {
                continue;
            };
            if let Some(dimension) = series_dimensions.get(dimension_position) {
                let dimension_id = text(dimension.get("id"))
                    .unwrap_or_else(|| format!("dimension{dimension_position}"));
                let value = dimension
                    .get("values")
                    .and_then(Value::as_array)
                    .and_then(|values| values.get(value_index));
                let label = value
                    .and_then(|value| text(value.get("name")).or_else(|| text(value.get("id"))))
                    .unwrap_or_else(|| value_index.to_string());
                dimension_metadata.insert(dimension_id, json!(label));
            }
        }

        let label = format!("{series_label} — {latest_period}");
        let mut entity = entity_with_context(
            format!("{}-{latest_period}", series_key.replace(':', "-")),
            plugin_id,
            context,
            timestamp,
            label.clone(),
        );
        let mut properties = shared_correlation_properties(context);
        properties.insert("title".into(), json!(label));
        properties.insert(
            "publisher".into(),
            json!("European Central Bank Statistical Data Warehouse"),
        );
        properties.insert("newsCategory".into(), json!("official-rates-data"));
        properties.insert("seriesLabel".into(), json!(series_label));
        properties.insert("seriesKey".into(), json!(series_key));
        properties.insert("seriesDimensions".into(), json!(dimension_metadata));
        properties.insert("period".into(), json!(latest_period));
        properties.insert("value".into(), json!(latest_value));
        properties.insert("unit".into(), json!(unit));
        properties.insert(
            "previousValue".into(),
            previous_value.map(Value::from).unwrap_or(Value::Null),
        );
        properties.insert(
            "change".into(),
            change.map(Value::from).unwrap_or(Value::Null),
        );
        properties.insert(
            "changePercent".into(),
            change_percent.map(Value::from).unwrap_or(Value::Null),
        );
        properties.insert(
            "sma3".into(),
            sma3.map(|value| json!(rounded(value, 6)))
                .unwrap_or(Value::Null),
        );
        properties.insert(
            "sma6".into(),
            sma6.map(|value| json!(rounded(value, 6)))
                .unwrap_or(Value::Null),
        );
        properties.insert(
            "sma12".into(),
            sma12
                .map(|value| json!(rounded(value, 6)))
                .unwrap_or(Value::Null),
        );
        properties.insert(
            "support12".into(),
            support.map(Value::from).unwrap_or(Value::Null),
        );
        properties.insert(
            "resistance12".into(),
            resistance.map(Value::from).unwrap_or(Value::Null),
        );
        properties.insert(
            "history".into(),
            json!(observations
                .iter()
                .rev()
                .take(24)
                .map(|(_, period, _, value)| json!({"period":period,"value":value}))
                .collect::<Vec<_>>()),
        );
        properties.insert("keyLevels".into(), json!([
            {"name":"latest official observation","price":latest_value,"type":"observed-yield"},
            {"name":"3-observation moving average (MSA)","price":sma3,"type":"moving-average"},
            {"name":"6-observation moving average (MSA)","price":sma6,"type":"moving-average"},
            {"name":"12-observation moving average (MSA)","price":sma12,"type":"moving-average"},
            {"name":"recent support","price":support,"type":"support"},
            {"name":"recent resistance","price":resistance,"type":"resistance"}
        ]));
        properties.insert("marketStructureAnalysis".into(), json!({
            "alias":"MSA",
            "method":"Official ECB time-series moving averages, latest/previous momentum, and recent support/resistance.",
            "trend":trend,
            "latestValue":latest_value,
            "sma3":sma3,
            "sma6":sma6,
            "sma12":sma12,
            "support12":support,
            "resistance12":resistance
        }));
        properties.insert("isEventLocation".into(), json!(false));
        properties.insert("geographicMeaning".into(), json!("Coordinates represent the euro-area monetary-policy/rates center rather than a discrete event location."));
        if let Some(keys) = properties
            .get("correlationKeys")
            .and_then(Value::as_array)
            .cloned()
        {
            let mut keys = keys;
            keys.push(json!("ecb"));
            keys.push(json!("euro-rates"));
            keys.push(json!("yield-curve"));
            keys.push(json!("interest-rates"));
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
    use crate::yahoo::SourceContext;

    #[test]
    fn parses_sdmx_series() {
        let payload = json!({
            "dataSets":[{"series":{"0:0":{"observations":{"0":[2.0],"1":[3.0]}}}}],
            "structure":{"dimensions":{"series":[],"observation":[{"id":"TIME_PERIOD","values":[
                {"id":"2026-10","start":"2026-10-01T00:00:00.000+00:00"},
                {"id":"2026-11","start":"2026-11-01T00:00:00.000+00:00"}
            ]}]}}
        });
        let context = SourceContext {
            latitude: 50.1,
            longitude: 8.7,
            anchor_label: "Frankfurt".into(),
            theme: "rates".into(),
            asset_class: "rates".into(),
            keywords: vec![],
            related_layers: vec![],
        };
        let rows = parse_ecb_sdw_series(
            &payload,
            "earth.test",
            &context,
            "Euro 10Y yield",
            "percent",
            10,
        );
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].properties["value"], json!(3.0));
    }
}
