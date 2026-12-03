use crate::support::valid_coordinates;
use crate::yahoo::{entity_with_context, shared_correlation_properties, SourceContext};
use chrono::{Datelike, NaiveDate, TimeZone, Utc};
use serde_json::{json, Value};
use wwv_core::GeoEntity;

fn round_value(value: f64) -> f64 {
    (value * 10_000.0).round() / 10_000.0
}

fn month_date(year: &str, period: &str) -> Option<NaiveDate> {
    let year = year.parse::<i32>().ok()?;
    let month = period.strip_prefix('M')?.parse::<u32>().ok()?;
    NaiveDate::from_ymd_opt(year, month, 1)
}

fn series_id(plugin_id: &str, payload: &Value) -> String {
    payload
        .pointer("/Results/series/0/seriesID")
        .and_then(Value::as_str)
        .map(str::to_owned)
        .unwrap_or_else(|| {
            plugin_id
                .rsplit('-')
                .next()
                .unwrap_or("BLS")
                .to_ascii_uppercase()
        })
}

/// Parse the public BLS v1/v2 time-series JSON response into latest-value,
/// month-change, trend, and labor-market trading context.
pub fn parse_bls_series(
    payload: &Value,
    plugin_id: &str,
    context: &SourceContext,
) -> Vec<GeoEntity> {
    if !valid_coordinates(context.latitude, context.longitude) {
        return vec![];
    }
    let series = series_id(plugin_id, payload);
    let mut rows =
        payload
            .pointer("/Results/series/0/data")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default()
            .iter()
            .filter_map(|row| {
                let date = month_date(row.get("year")?.as_str()?, row.get("period")?.as_str()?)?;
                let value = row.get("value")?.as_str()?.parse::<f64>().ok()?;
                let preliminary =
                    row.get("footnotes")
                        .and_then(Value::as_array)
                        .is_some_and(|notes| {
                            notes.iter().any(|note| {
                                note.get("code").and_then(Value::as_str) == Some("P")
                                    || note.get("text").and_then(Value::as_str).is_some_and(
                                        |text| text.to_ascii_lowercase().contains("preliminary"),
                                    )
                            })
                        });
                value.is_finite().then_some((date, value, preliminary))
            })
            .collect::<Vec<_>>();
    rows.sort_by_key(|row| row.0);
    rows.dedup_by_key(|row| row.0);
    if rows.len() < 4 {
        return vec![];
    }
    let (date, value, preliminary) = rows.last().copied().unwrap();
    // Calendar-month arithmetic, not row offsets: BLS omits some months
    // (e.g. missing values in the source series), and positional indexing
    // then mislabels e.g. a 13-month gain as the annual change.
    let months_back = |n: i32| -> Option<NaiveDate> {
        let zero_based = date.year() * 12 + (date.month() as i32 - 1) - n;
        NaiveDate::from_ymd_opt(
            zero_based.div_euclid(12),
            zero_based.rem_euclid(12) as u32 + 1,
            1,
        )
    };
    let value_at = |target: Option<NaiveDate>| {
        target.and_then(|t| rows.iter().find(|row| row.0 == t).map(|row| row.1))
    };
    let prior = value_at(months_back(1));
    let prior_3 = value_at(months_back(3));
    let prior_12 = value_at(months_back(12));
    let change_1 = prior.map(|prior| value - prior);
    let change_3 = prior_3.map(|prior| value - prior);
    let pct_change_1 = prior
        .filter(|prior| *prior != 0.0)
        .map(|prior| (value - prior) / prior * 100.0);
    let pct_change_3 = prior_3
        .filter(|prior| *prior != 0.0)
        .map(|prior| (value - prior) / prior * 100.0);
    let change_12 = prior_12.map(|prior| value - prior);
    let pct_change_12 = prior_12
        .filter(|prior| *prior != 0.0)
        .map(|prior| (value - prior) / prior * 100.0);
    let trend = match change_3 {
        Some(change) if change > 0.0 => "rising-three-month",
        Some(change) if change < 0.0 => "falling-three-month",
        Some(_) => "flat-three-month",
        None => "unknown-three-month",
    };
    let timestamp = Utc.from_utc_datetime(&date.and_hms_opt(12, 0, 0).unwrap());
    let mut entity = entity_with_context(
        series.clone(),
        plugin_id,
        context,
        timestamp,
        format!("BLS {series} — {:.4}", round_value(value)),
    );
    let mut properties = shared_correlation_properties(context);
    properties.insert("seriesId".into(), json!(series));
    properties.insert("publisher".into(), json!("US Bureau of Labor Statistics"));
    properties.insert("newsCategory".into(), json!("official-macro-series"));
    properties.insert("value".into(), json!(round_value(value)));
    properties.insert("observationDate".into(), json!(date.to_string()));
    properties.insert("preliminary".into(), json!(preliminary));
    properties.insert("timestampMeaning".into(), json!("Timestamp is noon UTC on the first day of the BLS observation month; it represents the observation period, not the exact release time."));
    properties.insert("dataSemantics".into(), json!("Official BLS public API observation. Payroll employment levels are thousands of persons, so a one-month positive change in CES0000000001 is the payroll gain in thousands."));
    properties.insert(
        "change1Observation".into(),
        change_1
            .map(round_value)
            .map(Value::from)
            .unwrap_or(Value::Null),
    );
    properties.insert(
        "change3Observations".into(),
        change_3
            .map(round_value)
            .map(Value::from)
            .unwrap_or(Value::Null),
    );
    properties.insert(
        "pctChange1Observation".into(),
        pct_change_1
            .map(round_value)
            .map(Value::from)
            .unwrap_or(Value::Null),
    );
    properties.insert(
        "pctChange3Observations".into(),
        pct_change_3
            .map(round_value)
            .map(Value::from)
            .unwrap_or(Value::Null),
    );
    properties.insert(
        "change12Observations".into(),
        change_12
            .map(round_value)
            .map(Value::from)
            .unwrap_or(Value::Null),
    );
    properties.insert(
        "pctChange12Observations".into(),
        pct_change_12
            .map(round_value)
            .map(Value::from)
            .unwrap_or(Value::Null),
    );
    properties.insert(
        "keyLevels".into(),
        json!([
            {"name":"latest observation","price":value,"type":"official-macro"},
            {"name":"prior observation","price":prior,"type":"official-macro-prior"},
            {"name":"one-observation change","price":change_1,"type":"official-macro-change"}
        ]),
    );
    properties.insert("marketStructureAnalysis".into(), json!({
        "alias":"MSA",
        "method":"Latest official BLS observation versus prior/monthly trend. For payroll levels, the one-observation change approximates the headline payroll gain in thousands.",
        "trend":trend,
        "latest":value,
        "prior":prior,
        "change1Observation":change_1,
        "change3Observations":change_3,
        "pctChange1Observation":pct_change_1,
        "pctChange3Observations":pct_change_3,
        "change12Observations":change_12,
        "preliminary":preliminary
    }));
    entity.properties = properties;
    vec![entity]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::yahoo::SourceContext;

    fn context() -> SourceContext {
        SourceContext {
            latitude: 38.9,
            longitude: -77.0,
            anchor_label: "Washington labor-policy center".into(),
            theme: "labor-market".into(),
            asset_class: "macro".into(),
            keywords: vec![],
            related_layers: vec![],
        }
    }

    #[test]
    fn parses_bls_series_changes() {
        let payload = json!({"status":"REQUEST_SUCCEEDED","Results":{"series":[{"seriesID":"CES0000000001","data":[
            {"year":"2026","period":"M10","value":"159293","footnotes":[{"code":"P","text":"preliminary"}]},
            {"year":"2026","period":"M09","value":"159128","footnotes":[{}]},
            {"year":"2026","period":"M08","value":"159068","footnotes":[{}]},
            {"year":"2026","period":"M07","value":"159000","footnotes":[{}]}
        ]}]}});
        let entities = parse_bls_series(&payload, "earth.bls-total-nonfarm-payrolls", &context());
        assert_eq!(entities.len(), 1);
        assert_eq!(entities[0].properties["change1Observation"], json!(165.0));
        assert_eq!(entities[0].properties["preliminary"], json!(true));
    }

    #[test]
    fn missing_months_use_calendar_arithmetic() {
        // 14 rows with October 2025 absent: positional indexing would treat
        // September 2025 (13 rows back) as the year-ago value; calendar
        // arithmetic must instead report no annual change at all.
        let mut rows = vec![json!({"year":"2026","period":"M10","value":"310.0","footnotes":[{}]})];
        for month in (1..=9).rev() {
            rows.push(json!({"year":"2026","period":format!("M{:02}", month),"value":"300.0","footnotes":[{}]}));
        }
        // October 2025 deliberately missing
        for month in (1..=9).rev() {
            rows.push(json!({"year":"2025","period":format!("M{:02}", month),"value":"290.0","footnotes":[{}]}));
        }
        let payload = json!({"status":"REQUEST_SUCCEEDED","Results":{"series":[{"seriesID":"CUSR0000SA0","data":rows}]}});
        let entities = parse_bls_series(&payload, "earth.bls-cpi-all-items", &context());
        assert_eq!(entities.len(), 1);
        assert_eq!(
            entities[0].properties["change12Observations"],
            Value::Null,
            "year-ago month absent — annual change must be null, not a mislabeled 13-month gain"
        );
        // month-over-month still works: September 2026 is present
        assert_eq!(entities[0].properties["change1Observation"], json!(10.0));
    }

    #[test]
    fn missing_three_month_baseline_reports_unknown_trend() {
        // months present: M10, M09, M08 plus a stale Dec-2025 row; the
        // three-month baseline (July 2026) is absent, so the trend must
        // not claim flat — it is unknown.
        let payload = json!({"status":"REQUEST_SUCCEEDED","Results":{"series":[{"seriesID":"CUSR0000SA0","data":[
            {"year":"2026","period":"M10","value":"310.0","footnotes":[{}]},
            {"year":"2026","period":"M09","value":"300.0","footnotes":[{}]},
            {"year":"2026","period":"M08","value":"295.0","footnotes":[{}]},
            {"year":"2025","period":"M12","value":"280.0","footnotes":[{}]}
        ]}]}});
        let entities = parse_bls_series(&payload, "earth.bls-cpi-all-items", &context());
        assert_eq!(entities.len(), 1);
        assert_eq!(
            entities[0].properties["marketStructureAnalysis"]["trend"],
            json!("unknown-three-month"),
            "no three-month baseline — trend must be unknown, not false-flat"
        );
    }
}
