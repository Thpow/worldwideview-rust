use crate::yahoo::{entity_with_context, shared_correlation_properties, SourceContext};
use chrono::{Datelike, NaiveDate, Timelike, Utc};
use serde_json::{json, Value};
use wwv_core::GeoEntity;

fn round_bps(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

fn maturity_months(label: &str) -> Option<f64> {
    let parts = label.split_whitespace().collect::<Vec<_>>();
    let value = parts.first()?.parse::<f64>().ok()?;
    if label.contains("Yr") {
        Some(value * 12.0)
    } else if label.contains("Mo") || label.contains("Month") {
        Some(value)
    } else {
        None
    }
}

fn latest_row_date(row: &csv::StringRecord) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(row.get(0)?.trim(), "%m/%d/%Y").ok()
}

fn nth_sunday(year: i32, month: u32, nth: u32) -> NaiveDate {
    let mut date = NaiveDate::from_ymd_opt(year, month, 1).unwrap();
    while date.weekday() != chrono::Weekday::Sun {
        date += chrono::Duration::days(1);
    }
    date + chrono::Duration::weeks((nth - 1) as i64)
}

fn treasury_publication_time(date: NaiveDate) -> chrono::DateTime<Utc> {
    let dst_start = nth_sunday(date.year(), 3, 2);
    let dst_end = NaiveDate::from_ymd_opt(date.year(), 11, 1)
        .map(|first| {
            let mut date = first;
            while date.weekday() != chrono::Weekday::Sun {
                date += chrono::Duration::days(1);
            }
            date
        })
        .unwrap();
    let utc_hour = if date >= dst_start && date < dst_end {
        20
    } else {
        21
    };
    chrono::DateTime::<Utc>::from_naive_utc_and_offset(
        date.and_hms_opt(utc_hour, 30, 0).unwrap(),
        Utc,
    )
}

/// Parse the official US Treasury daily yield-curve CSV into the latest curve.
pub fn parse_treasury_yield_curve(
    bytes: &[u8],
    plugin_id: &str,
    context: &SourceContext,
) -> Vec<GeoEntity> {
    let mut reader = csv::Reader::from_reader(bytes);
    let Ok(headers) = reader.headers().cloned() else {
        return vec![];
    };
    let maturity_indexes = headers
        .iter()
        .enumerate()
        .skip(1)
        .filter_map(|(index, label)| {
            maturity_months(label).map(|months| (index, label.to_owned(), months))
        })
        .collect::<Vec<_>>();
    let mut latest: Option<(NaiveDate, csv::StringRecord)> = None;
    for row in reader.records().flatten() {
        let Some(date) = latest_row_date(&row) else {
            continue;
        };
        if latest
            .as_ref()
            .is_none_or(|(latest_date, _)| date > *latest_date)
        {
            latest = Some((date, row));
        }
    }
    let Some((date, row)) = latest else {
        return vec![];
    };
    let points = maturity_indexes
        .iter()
        .filter_map(|(index, label, months)| {
            row.get(*index)
                .and_then(|value| value.trim().parse::<f64>().ok())
                .map(|yield_pct| {
                    json!({
                        "label": label,
                        "maturityMonths": months,
                        "yieldPct": yield_pct,
                    })
                })
        })
        .collect::<Vec<_>>();
    if points.len() < 5 {
        return vec![];
    }
    let yield_for = |label: &str| {
        points.iter().find_map(|point| {
            (point.get("label").and_then(Value::as_str) == Some(label))
                .then(|| point.get("yieldPct").and_then(Value::as_f64))
                .flatten()
        })
    };
    let two_year = yield_for("2 Yr");
    let ten_year = yield_for("10 Yr");
    let thirty_year = yield_for("30 Yr");
    let three_month = yield_for("3 Mo");
    let spread_10y2y = ten_year
        .zip(two_year)
        .map(|(ten, two)| round_bps((ten - two) * 100.0));
    let spread_30y3m = thirty_year
        .zip(three_month)
        .map(|(long, short)| round_bps((long - short) * 100.0));
    let curve_shape = spread_10y2y.map(|spread| {
        if spread < -5.0 {
            "inverted"
        } else if spread < 25.0 {
            "flat"
        } else {
            "normal"
        }
    });
    let timestamp = treasury_publication_time(date);
    let mut entity = entity_with_context(
        format!("yield-curve-{date}"),
        plugin_id,
        context,
        timestamp,
        "US Treasury yield curve".into(),
    );
    let mut properties = shared_correlation_properties(context);
    properties.insert("newsCategory".into(), json!("sovereign-rates-yield-curve"));
    properties.insert("reportDate".into(), json!(date.to_string()));
    properties.insert("curvePoints".into(), json!(points));
    properties.insert(
        "yield2yPct".into(),
        two_year.map(Value::from).unwrap_or(Value::Null),
    );
    properties.insert(
        "yield10yPct".into(),
        ten_year.map(Value::from).unwrap_or(Value::Null),
    );
    properties.insert(
        "yield30yPct".into(),
        thirty_year.map(Value::from).unwrap_or(Value::Null),
    );
    properties.insert(
        "spread10y2yBps".into(),
        spread_10y2y.map(Value::from).unwrap_or(Value::Null),
    );
    properties.insert(
        "spread30y3mBps".into(),
        spread_30y3m.map(Value::from).unwrap_or(Value::Null),
    );
    properties.insert(
        "curveShape".into(),
        curve_shape.map(Value::from).unwrap_or(Value::Null),
    );
    properties.insert("timestampMeaning".into(), json!("Approximate same-day Treasury publication time (about 4:30pm US Eastern); the authoritative observation date is reportDate."));
    properties.insert(
        "keyLevels".into(),
        json!([
            {"type":"policy-sensitive-front-end","label":"2Y yield","value":two_year},
            {"type":"global-duration-benchmark","label":"10Y yield","value":ten_year},
            {"type":"long-duration-benchmark","label":"30Y yield","value":thirty_year},
        ]),
    );
    properties.insert("marketStructureAnalysis".into(), json!({
        "alias":"MSA",
        "scope":"Treasury yield curve",
        "curveShape":curve_shape,
        "spread10y2yBps":spread_10y2y,
        "spread30y3mBps":spread_30y3m,
        "interpretation":"Curve shape and benchmark yields are macro market-structure inputs; they are not intraday execution prices."
    }));
    if let Some(keys) = properties
        .get("correlationKeys")
        .and_then(Value::as_array)
        .cloned()
    {
        let mut keys = keys;
        keys.push(json!("rates:treasury"));
        keys.push(json!("theme:yield-curve"));
        properties.insert("correlationKeys".into(), json!(keys));
    }
    entity.properties = properties;
    vec![entity]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_latest_treasury_curve() {
        let csv =
            b"Date,\"3 Mo\",\"1 Yr\",\"2 Yr\",\"10 Yr\",\"30 Yr\"\n11/25/2026,3.0,3.5,4.0,4.5,5.0\n11/26/2026,3.1,3.6,4.1,4.4,5.1\n";
        let context = SourceContext {
            latitude: 38.0,
            longitude: -77.0,
            anchor_label: "Treasury".into(),
            theme: "treasuries".into(),
            asset_class: "rates".into(),
            keywords: vec![],
            related_layers: vec![],
        };
        let entities = parse_treasury_yield_curve(csv, "test.treasury", &context);
        assert_eq!(entities.len(), 1);
        assert_eq!(entities[0].properties["yield10yPct"], json!(4.4));
        assert_eq!(entities[0].properties["spread10y2yBps"], json!(30.0));
    }

    #[test]
    fn timestamps_use_second_sunday_dst_start() {
        assert_eq!(
            treasury_publication_time(NaiveDate::from_ymd_opt(2026, 3, 1).unwrap()).hour(),
            21
        );
        assert_eq!(
            treasury_publication_time(NaiveDate::from_ymd_opt(2026, 3, 15).unwrap()).hour(),
            20
        );
    }
}
