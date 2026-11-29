use crate::support::{as_f64, as_string};
use crate::yahoo::{entity_with_context, shared_correlation_properties, SourceContext};
use chrono::{DateTime, NaiveDate, Utc};
use serde_json::{json, Map, Value};
use wwv_core::GeoEntity;

fn text(value: Option<&Value>) -> Option<String> {
    as_string(value)
}

fn number(row: &Value, key: &str) -> Option<f64> {
    as_f64(row.get(key))
}

fn slug(value: &str) -> String {
    value
        .to_ascii_lowercase()
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() {
                character
            } else {
                '-'
            }
        })
        .collect::<String>()
        .split('-')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

fn parse_series_date(value: &str) -> Option<DateTime<Utc>> {
    for format in ["%Y-%m-%d", "%Y-%m"] {
        if let Ok(date) = NaiveDate::parse_from_str(value, format) {
            return date
                .and_hms_opt(12, 0, 0)
                .map(|time| DateTime::from_naive_utc_and_offset(time, Utc));
        }
    }
    None
}

fn coordinates_for(series_label: &str, context: &SourceContext) -> (f64, f64) {
    let label = series_label.to_ascii_lowercase();
    if label.contains("long beach") {
        (33.77, -118.19)
    } else if label.contains("los angeles") {
        (33.73, -118.26)
    } else if label.contains("new york") || label.contains("new jersey") {
        (40.68, -74.02)
    } else if label.contains("savannah") {
        (32.08, -81.09)
    } else if label.contains("west coast") {
        (34.0, -120.0)
    } else if label.contains("east coast") {
        (35.0, -76.0)
    } else if label.contains("gulf coast") {
        (29.0, -90.0)
    } else {
        (context.latitude, context.longitude)
    }
}

fn add_keys(properties: &mut Map<String, Value>, extra: &[String]) {
    if let Some(keys) = properties
        .get("correlationKeys")
        .and_then(Value::as_array)
        .cloned()
    {
        let mut keys = keys;
        keys.extend(extra.iter().map(|key| json!(key)));
        keys.sort_by(|a, b| a.as_str().cmp(&b.as_str()));
        keys.dedup();
        properties.insert("correlationKeys".into(), json!(keys));
    }
}

pub fn parse_dwell_series(
    payload: &Value,
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
) -> Vec<GeoEntity> {
    let Some(series_rows) = payload.get("series").and_then(Value::as_array) else {
        return vec![];
    };
    let title = text(payload.get("title")).unwrap_or_else(|| "US port logistics".into());
    let page_url = text(payload.get("page_url")).unwrap_or_default();
    let source = text(payload.get("source")).unwrap_or_else(|| "The Dwell".into());
    let frequency = text(payload.get("frequency")).unwrap_or_default();
    let payload_unit = text(payload.get("unit")).unwrap_or_else(|| "units".into());
    let per_series_limit = (limit / series_rows.len().max(1)).max(1);
    let mut entities = Vec::new();
    for series in series_rows {
        let series_label = text(series.get("label")).unwrap_or_else(|| title.clone());
        let series_unit = text(series.get("unit")).unwrap_or_else(|| payload_unit.clone());
        let Some(points) = series.get("points").and_then(Value::as_array) else {
            continue;
        };
        let recent = points
            .iter()
            .rev()
            .take(per_series_limit)
            .collect::<Vec<_>>();
        let window = recent
            .iter()
            .take(12)
            .filter_map(|row| number(row, "value"))
            .collect::<Vec<_>>();
        let sma12 = (!window.is_empty()).then(|| window.iter().sum::<f64>() / window.len() as f64);
        let support12 = window.iter().copied().reduce(f64::min);
        let resistance12 = window.iter().copied().reduce(f64::max);
        for (index, row) in recent.iter().enumerate() {
            let Some(date) = text(row.get("date")) else {
                continue;
            };
            let Some(value) = number(row, "value") else {
                continue;
            };
            let timestamp = parse_series_date(&date).unwrap_or_else(Utc::now);
            let id = format!("{}-{}", slug(&series_label), date);
            let mut entity = entity_with_context(
                id,
                plugin_id,
                context,
                timestamp,
                format!("{series_label} — {date}"),
            );
            let (latitude, longitude) = coordinates_for(&series_label, context);
            entity.latitude = latitude;
            entity.longitude = longitude;
            let mut properties = shared_correlation_properties(context);
            properties.insert("newsCategory".into(), json!("port-logistics-congestion"));
            properties.insert("publisher".into(), json!("The Dwell"));
            properties.insert("title".into(), json!(title));
            properties.insert("seriesLabel".into(), json!(series_label));
            properties.insert("seriesUnit".into(), json!(series_unit));
            properties.insert("primaryValue".into(), json!(value));
            properties.insert("primaryUnit".into(), json!(series_unit));
            properties.insert("date".into(), json!(date));
            properties.insert("frequency".into(), json!(frequency));
            properties.insert("source".into(), json!(source));
            properties.insert("link".into(), json!(page_url));
            if let Some(headline) = text(payload.get("headline")) {
                properties.insert("headline".into(), json!(headline));
            }
            if let Some(previous) = recent.get(index + 1).and_then(|row| number(row, "value")) {
                properties.insert("previousValue".into(), json!(previous));
                properties.insert("change".into(), json!(value - previous));
                if previous != 0.0 {
                    properties.insert(
                        "changePercent".into(),
                        json!((value - previous) / previous * 100.0),
                    );
                }
            }
            if let Some(value) = sma12 {
                properties.insert("sma12".into(), json!(value));
            }
            if let Some(value) = support12 {
                properties.insert("support12".into(), json!(value));
            }
            if let Some(value) = resistance12 {
                properties.insert("resistance12".into(), json!(value));
            }
            properties.insert("keyLevels".into(), json!([
                {"name": "current logistics reading", "price": value, "type": "observation"},
                {"name": "12-observation moving average", "price": sma12, "type": "moving-average"},
                {"name": "12-observation support", "price": support12, "type": "support"},
                {"name": "12-observation resistance", "price": resistance12, "type": "resistance"},
                {"name": "zero-congestion floor", "price": 0.0, "type": "flow-floor"}
            ]));
            properties.insert("marketStructureAnalysis".into(), json!({
                "alias": "MSA",
                "method": "Port-logistics time-series analysis using current reading, sequential change, 12-observation mean, rolling support/resistance, congestion direction, and supply-chain correlations.",
                "current": value,
                "sma12": sma12,
                "support12": support12,
                "resistance12": resistance12,
                "frequency": frequency,
                "seriesUnit": series_unit
            }));
            add_keys(
                &mut properties,
                &[
                    "port-congestion".into(),
                    "supply-chain".into(),
                    format!("series:{}", slug(&series_label)),
                ],
            );
            entity.properties = properties;
            entities.push(entity);
        }
    }
    entities.into_iter().take(limit).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_series_points_with_levels() {
        let payload = json!({
            "title":"LA/Long Beach ships awaiting berth",
            "unit":"vessels",
            "page_url":"https://the-dwell.com/example",
            "series":[{"label":"Ships awaiting berth","unit":"vessels","points":[
                {"date":"2026-11-17","value":2},{"date":"2026-11-24","value":0}
            ]}]
        });
        let context = SourceContext {
            latitude: 33.75,
            longitude: -118.2,
            anchor_label: "LA/Long Beach".into(),
            theme: "port-logistics".into(),
            asset_class: "supply-chain".into(),
            keywords: vec![],
            related_layers: vec![],
        };
        let entities = parse_dwell_series(&payload, "earth.test", &context, 10);
        assert_eq!(entities.len(), 2);
        assert_eq!(entities[0].properties["primaryValue"], json!(0.0));
        assert!(entities[0]
            .properties
            .get("marketStructureAnalysis")
            .is_some());
    }
}
