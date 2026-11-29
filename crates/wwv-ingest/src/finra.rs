use crate::support::valid_coordinates;
use crate::yahoo::{entity_with_context, shared_correlation_properties, SourceContext};
use chrono::{Datelike, NaiveDate, Utc};
use serde_json::{json, Value};
use wwv_core::GeoEntity;

fn number(value: Option<&str>) -> Option<f64> {
    value?.trim().parse().ok()
}
fn symbol_key(value: &str) -> String {
    value
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_string()
            } else {
                format!("-{:x}-", c as u32)
            }
        })
        .collect()
}
fn close_time(date: NaiveDate) -> chrono::DateTime<Utc> {
    let mut dst_start = NaiveDate::from_ymd_opt(date.year(), 3, 1).unwrap();
    while dst_start.weekday() != chrono::Weekday::Sun {
        dst_start += chrono::Duration::days(1);
    }
    dst_start += chrono::Duration::weeks(1);
    let mut dst_end = NaiveDate::from_ymd_opt(date.year(), 11, 1).unwrap();
    while dst_end.weekday() != chrono::Weekday::Sun {
        dst_end += chrono::Duration::days(1);
    }
    let offset = if date >= dst_start && date < dst_end {
        4
    } else {
        5
    };
    chrono::DateTime::<Utc>::from_naive_utc_and_offset(
        date.and_hms_opt(16 + offset, 0, 0).unwrap(),
        Utc,
    )
}
pub fn parse_finra_short_volume(
    bytes: &[u8],
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
) -> Vec<GeoEntity> {
    if !valid_coordinates(context.latitude, context.longitude) {
        return vec![];
    }
    let mut reader = csv::ReaderBuilder::new()
        .delimiter(b'|')
        .flexible(true)
        .from_reader(bytes);
    let mut rows = Vec::new();
    for row in reader.records().flatten() {
        let date = row
            .get(0)
            .and_then(|v| NaiveDate::parse_from_str(v, "%Y%m%d").ok());
        let (Some(date), Some(symbol)) = (date, row.get(1)) else {
            continue;
        };
        let short = number(row.get(2)).unwrap_or(0.0);
        let exempt = number(row.get(3)).unwrap_or(0.0);
        let total = number(row.get(4)).unwrap_or(0.0);
        if total > 0.0 {
            rows.push((
                date,
                symbol.to_owned(),
                short,
                exempt,
                total,
                row.get(5).unwrap_or("").to_owned(),
            ))
        }
    }
    if rows.is_empty() {
        return vec![];
    }
    let date = rows[0].0;
    let timestamp = close_time(date);
    rows.sort_by(|a, b| b.4.total_cmp(&a.4));
    let aggregate_total: f64 = rows.iter().map(|r| r.4).sum();
    let aggregate_short: f64 = rows.iter().map(|r| r.2).sum();
    let aggregate_exempt: f64 = rows.iter().map(|r| r.3).sum();
    let mut entities = Vec::new();
    let mut make_entity = |id: String,
                           label: String,
                           short: f64,
                           exempt: f64,
                           total: f64,
                           symbol: Option<&str>,
                           markets: &str,
                           rank: Option<usize>| {
        let ratio = short / total;
        let exempt_ratio = exempt / total;
        let mut entity = entity_with_context(id, plugin_id, context, timestamp, label);
        let mut properties = shared_correlation_properties(context);
        properties.insert(
            "newsCategory".into(),
            json!("equity-short-volume-observation"),
        );
        properties.insert(
            "reportDate".into(),
            json!(date.format("%Y%m%d").to_string()),
        );
        properties.insert("symbol".into(), json!(symbol));
        properties.insert("shortVolume".into(), json!(short));
        properties.insert("shortExemptVolume".into(), json!(exempt));
        properties.insert("totalVolume".into(), json!(total));
        properties.insert("shortVolumeRatio".into(), json!(ratio));
        properties.insert("shortExemptRatio".into(), json!(exempt_ratio));
        properties.insert("markets".into(), json!(markets));
        properties.insert("volumeRank".into(), json!(rank));
        properties.insert("keyLevels".into(),json!([{"type":"short-volume-ratio","label":"Short volume ratio","value":ratio},{"type":"elevated-threshold","label":"Elevated short-volume threshold","value":0.4},{"type":"high-threshold","label":"High short-volume threshold","value":0.5}]));
        let bias = if ratio > 0.5 {
            "very-high-short-flow"
        } else if ratio > 0.4 {
            "elevated-short-flow"
        } else if ratio < 0.25 {
            "low-short-flow"
        } else {
            "typical-short-flow"
        };
        properties.insert("marketStructureAnalysis".into(),json!({"alias":"MSA","scope":"FINRA consolidated daily short-sale volume","shortFlowState":bias,"shortVolumeRatio":ratio,"shortExemptRatio":exempt_ratio,"interpretation":"Daily FINRA short-sale volume ratios are positioning/flow inputs for equity and options correlation; values above 0.4 are elevated and above 0.5 are high."}));
        properties.insert("timestampMeaning".into(),json!("Approximate 4pm US Eastern market close on the trade date; reportDate is authoritative. FINRA publishes files by 6pm Eastern."));
        properties.insert(
            "locationName".into(),
            json!("US consolidated equity market"),
        );
        properties.insert("locationType".into(), json!("market-aggregate"));
        properties.insert("isEventLocation".into(), json!(false));
        if let Some(keys) = properties
            .get("correlationKeys")
            .and_then(Value::as_array)
            .cloned()
        {
            let mut keys = keys;
            keys.push(json!("finra:short-volume"));
            if let Some(symbol) = symbol {
                keys.push(json!(format!("ticker:{}", symbol.to_ascii_lowercase())))
            }
            properties.insert("correlationKeys".into(), json!(keys));
        }
        entity.properties = properties;
        entity
    };
    entities.push(make_entity(
        format!("aggregate-{}", date),
        "FINRA Consolidated Short Sale Volume".into(),
        aggregate_short,
        aggregate_exempt,
        aggregate_total,
        None,
        "consolidated",
        None,
    ));
    for (rank, (date, symbol, short, exempt, total, markets)) in
        rows.iter().take(limit.saturating_sub(1)).enumerate()
    {
        entities.push(make_entity(
            format!("{}-{}", symbol_key(symbol), date),
            format!("{symbol} Short Sale Volume"),
            *short,
            *exempt,
            *total,
            Some(symbol),
            markets,
            Some(rank + 1),
        ));
    }
    entities.truncate(limit);
    entities
}
#[cfg(test)]
mod tests {
    use super::*;
    fn ctx() -> SourceContext {
        SourceContext {
            latitude: 40.706,
            longitude: -74.011,
            anchor_label: "NY".into(),
            theme: "equity-flow".into(),
            asset_class: "equities".into(),
            keywords: vec![],
            related_layers: vec![],
        }
    }
    #[test]
    fn parses_short_volume() {
        let data=b"Date|Symbol|ShortVolume|ShortExemptVolume|TotalVolume|Market\n20261127|NVDA|30|1|100|B,Q,N\n20261127|A|10|0|50|Q\n";
        let x = parse_finra_short_volume(data, "test", &ctx(), 10);
        assert_eq!(x.len(), 3);
        assert_eq!(x[0].properties["shortVolumeRatio"], json!(40.0 / 150.0));
        assert_eq!(x[1].properties["symbol"], json!("NVDA"));
    }

    #[test]
    fn case_sensitive_symbols_have_distinct_entity_ids() {
        let data=b"Date|Symbol|ShortVolume|ShortExemptVolume|TotalVolume|Market\n20261127|TPC|30|1|100|Q\n20261127|TpC|10|0|50|Q\n";
        let x = parse_finra_short_volume(data, "test", &ctx(), 10);
        assert_eq!(x.len(), 3);
        assert_eq!(x[1].id, "test-TPC-2026-11-27");
        assert_eq!(x[2].id, "test-TpC-2026-11-27");
        assert_ne!(x[1].id, x[2].id);
    }
}
