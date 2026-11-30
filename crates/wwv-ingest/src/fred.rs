use crate::support::valid_coordinates;
use crate::yahoo::{entity_with_context, shared_correlation_properties, SourceContext};
use chrono::{NaiveDate, TimeZone, Utc};
use serde_json::{json, Value};
use wwv_core::GeoEntity;

fn round_value(value: f64) -> f64 {
    (value * 10_000.0).round() / 10_000.0
}

fn moving_average(values: &[f64], period: usize) -> Option<f64> {
    (values.len() >= period)
        .then(|| values[values.len() - period..].iter().sum::<f64>() / period as f64)
}

fn window_extreme(values: &[f64], period: usize, maximum: bool) -> Option<f64> {
    let start = values.len().saturating_sub(period);
    let window = &values[start..];
    if window.is_empty() {
        return None;
    }
    window
        .iter()
        .copied()
        .reduce(if maximum { f64::max } else { f64::min })
}

fn direction_vote(value: f64, reference: f64) -> i32 {
    if value > reference {
        1
    } else if value < reference {
        -1
    } else {
        0
    }
}

fn key_level(name: &str, value: Option<f64>, kind: &str) -> Option<Value> {
    value.map(|value| json!({"name":name,"price":round_value(value),"type":kind}))
}

fn series_id(plugin_id: &str, fallback: &str) -> String {
    plugin_id
        .rsplit("fred-")
        .next()
        .filter(|value| !value.is_empty())
        .unwrap_or(fallback)
        .replace('-', "")
        .to_ascii_uppercase()
}

/// Parse FRED's public graph CSV format (`observation_date,<series>`) into the latest
/// observation with momentum, moving-average, and trading key-level context.
pub fn parse_fred_series(
    bytes: &[u8],
    plugin_id: &str,
    context: &SourceContext,
    source_credit: Option<&str>,
) -> Vec<GeoEntity> {
    if !valid_coordinates(context.latitude, context.longitude) {
        return vec![];
    }
    let mut reader = csv::Reader::from_reader(bytes);
    let Ok(headers) = reader.headers().cloned() else {
        return vec![];
    };
    let Some(series_column) = headers.iter().position(|name| name != "observation_date") else {
        return vec![];
    };
    let series = series_id(plugin_id, headers.get(series_column).unwrap_or("SERIES"));
    let mut rows = Vec::new();
    for row in reader.records().flatten() {
        let Some(date) = row
            .get(0)
            .and_then(|raw| NaiveDate::parse_from_str(raw, "%Y-%m-%d").ok())
        else {
            continue;
        };
        let Some(value) = row
            .get(series_column)
            .and_then(|raw| raw.parse::<f64>().ok())
        else {
            continue;
        };
        if value.is_finite() {
            rows.push((date, value));
        }
    }
    if rows.len() < 20 {
        return vec![];
    }
    rows.sort_by_key(|row| row.0);
    rows.dedup_by_key(|row| row.0);
    let values = rows.iter().map(|row| row.1).collect::<Vec<_>>();
    let (date, value) = *rows.last().unwrap();
    let prior = rows.get(rows.len() - 2).map(|row| row.1);
    let change_1 = prior.map(|prior| value - prior);
    let change_20 = rows
        .get(rows.len().saturating_sub(21))
        .map(|row| value - row.1);
    let pct_change_20 = rows
        .get(rows.len().saturating_sub(21))
        .filter(|row| row.1 != 0.0)
        .map(|row| (value - row.1) / row.1 * 100.0);
    let ma20 = moving_average(&values, 20);
    let ma50 = moving_average(&values, 50);
    let ma200 = moving_average(&values, 200);
    let trend_score = ma20.map_or(0, |ma| direction_vote(value, ma))
        + ma50.map_or(0, |ma| direction_vote(value, ma))
        + ma200.map_or(0, |ma| direction_vote(value, ma))
        + change_20.map_or(0, |change| direction_vote(change, 0.0));
    let trend = match trend_score {
        2..=4 => "rising",
        -4..=-2 => "falling",
        _ => "mixed",
    };
    let timestamp = Utc.from_utc_datetime(&date.and_hms_opt(12, 0, 0).unwrap());
    let mut entity = entity_with_context(
        series.clone(),
        plugin_id,
        context,
        timestamp,
        format!("{series} macro series — {:.4}", round_value(value)),
    );
    let mut properties = shared_correlation_properties(context);
    properties.insert("seriesId".into(), json!(series));
    properties.insert(
        "publisher".into(),
        json!("Federal Reserve Bank of St. Louis FRED"),
    );
    properties.insert(
        "sourceCredit".into(),
        source_credit.map(Value::from).unwrap_or(Value::Null),
    );
    properties.insert("newsCategory".into(), json!("official-macro-series"));
    properties.insert("value".into(), json!(round_value(value)));
    properties.insert("observationDate".into(), json!(date.to_string()));
    properties.insert("timestampMeaning".into(), json!(
        "Timestamp is noon UTC on the FRED observation date; it represents the observation period, not the exact data-release time."
    ));
    properties.insert(
        "change1Observation".into(),
        change_1
            .map(round_value)
            .map(Value::from)
            .unwrap_or(Value::Null),
    );
    properties.insert(
        "change20Observations".into(),
        change_20
            .map(round_value)
            .map(Value::from)
            .unwrap_or(Value::Null),
    );
    properties.insert(
        "pctChange20Observations".into(),
        pct_change_20
            .map(round_value)
            .map(Value::from)
            .unwrap_or(Value::Null),
    );
    properties.insert(
        "ma20".into(),
        ma20.map(round_value)
            .map(Value::from)
            .unwrap_or(Value::Null),
    );
    properties.insert(
        "ma50".into(),
        ma50.map(round_value)
            .map(Value::from)
            .unwrap_or(Value::Null),
    );
    properties.insert(
        "ma200".into(),
        ma200
            .map(round_value)
            .map(Value::from)
            .unwrap_or(Value::Null),
    );
    let mut windows = Vec::new();
    for period in [20, 60, 252] {
        let window = values.len().min(period);
        if !windows.contains(&window) {
            windows.push(window);
        }
    }
    let key_levels = windows
        .into_iter()
        .flat_map(|window| {
            [
                key_level(
                    &format!("{window}-observation high"),
                    window_extreme(&values, window, true),
                    "macro-resistance",
                ),
                key_level(
                    &format!("{window}-observation low"),
                    window_extreme(&values, window, false),
                    "macro-support",
                ),
            ]
        })
        .flatten()
        .collect::<Vec<_>>();
    properties.insert("keyLevels".into(), json!(key_levels));
    properties.insert("marketStructureAnalysis".into(), json!({
        "alias":"MSA",
        "method":"FRED macro series momentum: latest value versus 20/50/200-observation moving averages, 20-observation momentum, and rolling support/resistance.",
        "trend":trend,
        "trendScore":trend_score,
        "aboveMa20":ma20.map(|ma| value > ma),
        "aboveMa50":ma50.map(|ma| value > ma),
        "aboveMa200":ma200.map(|ma| value > ma),
        "momentum20Observations":change_20.map(round_value),
    }));
    if let Some(keys) = properties
        .get("correlationKeys")
        .and_then(Value::as_array)
        .cloned()
    {
        let mut keys = keys;
        keys.push(json!(format!("fred-series:{series}")));
        keys.push(json!("theme:official-macro"));
        properties.insert("correlationKeys".into(), json!(keys));
    }
    entity.properties = properties;
    vec![entity]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_latest_fred_series() {
        let mut csv = b"observation_date,DGS10\n".to_vec();
        for day in 1..=30 {
            csv.extend(format!("2026-11-{day:02},4.{day:02}\n").as_bytes());
        }
        let context = SourceContext {
            latitude: 38.0,
            longitude: -77.0,
            anchor_label: "Washington".into(),
            theme: "rates".into(),
            asset_class: "rates".into(),
            keywords: vec![],
            related_layers: vec![],
        };
        let entities = parse_fred_series(&csv, "earth.fred-dgs10", &context, None);
        assert_eq!(entities.len(), 1);
        assert_eq!(entities[0].properties["seriesId"], json!("DGS10"));
        assert_eq!(entities[0].properties["value"], json!(4.3));
        let key_levels = entities[0].properties["keyLevels"].as_array().unwrap();
        assert_eq!(key_levels.len(), 4);
        assert!(key_levels
            .iter()
            .all(|level| level["name"] != json!("252-observation high")));
        assert!(key_levels
            .iter()
            .any(|level| level["name"] == json!("30-observation high")));
        let mut names = key_levels
            .iter()
            .map(|level| level["name"].as_str().unwrap())
            .collect::<Vec<_>>();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), key_levels.len());
    }
    #[test]
    fn flat_series_does_not_cast_falling_votes() {
        let mut csv = b"observation_date,DFEDTARU\n".to_vec();
        for day in 1..=30 {
            csv.extend(format!("2026-11-{day:02},4.00\n").as_bytes());
        }
        let context = SourceContext {
            latitude: 38.0,
            longitude: -77.0,
            anchor_label: "Washington".into(),
            theme: "rates".into(),
            asset_class: "rates".into(),
            keywords: vec![],
            related_layers: vec![],
        };
        let entities = parse_fred_series(&csv, "earth.fred-dfedtaru", &context, None);
        assert_eq!(
            entities[0].properties["marketStructureAnalysis"]["trendScore"],
            json!(0)
        );
        assert_eq!(
            entities[0].properties["marketStructureAnalysis"]["trend"],
            json!("mixed")
        );
    }
}
