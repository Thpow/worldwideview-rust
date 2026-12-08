use crate::support::{as_f64, parse_timestamp_str};
use crate::yahoo::{entity_with_context, shared_correlation_properties, SourceContext};
use chrono::{NaiveDate, Utc};
use serde_json::{json, Value};
use std::collections::BTreeMap;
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

fn metric_groups() -> Vec<(&'static str, Vec<&'static str>)> {
    vec![
        (
            "Revenue",
            vec![
                "Revenues",
                "RevenueFromContractWithCustomerExcludingAssessedTax",
                "RevenueFromContractWithCustomerIncludingAssessedTax",
                "SalesRevenueNet",
                "SalesRevenueGoodsNet",
                "Revenue",
            ],
        ),
        ("Net income", vec!["NetIncomeLoss", "ProfitLoss"]),
        (
            "Operating income",
            vec!["OperatingIncomeLoss", "OperatingProfitLoss"],
        ),
        ("Assets", vec!["Assets"]),
        ("Liabilities", vec!["Liabilities"]),
        (
            "Cash",
            vec![
                "CashAndCashEquivalentsAtCarryingValue",
                "CashAndCashEquivalents",
            ],
        ),
        (
            "Long-term debt",
            vec![
                "LongTermDebt",
                "LongTermDebtNoncurrent",
                "LongTermDebtAndCapitalLeaseObligations",
                "LongTermDebtAndCapitalLeaseObligationsNoncurrent",
                "NoncurrentBorrowings",
                "Borrowings",
            ],
        ),
        (
            "Operating cash flow",
            vec![
                "NetCashProvidedByUsedInOperatingActivities",
                "NetCashFlowsFromUsedInOperatingActivities",
            ],
        ),
        (
            "Stockholders equity",
            vec![
                "StockholdersEquity",
                "StockholdersEquityIncludingPortionAttributableToNoncontrollingInterest",
                "Equity",
                "EquityAttributableToOwnersOfParent",
            ],
        ),
    ]
}

fn latest_observation_end(rows: &[Value]) -> String {
    rows.iter()
        .filter_map(|row| text(row.get("end")))
        .max()
        .unwrap_or_default()
}

fn newest_unit_rows(
    units: &serde_json::Map<String, Value>,
) -> Option<(String, Vec<Value>, String)> {
    let mut best: Option<(String, Vec<Value>, String, bool)> = None;
    for (unit, rows) in units {
        let Some(rows) = rows.as_array() else {
            continue;
        };
        if rows.is_empty() {
            continue;
        }
        let latest_end = latest_observation_end(rows);
        if latest_end.is_empty() {
            continue;
        }
        let prefers_usd = unit == "USD";
        let replace = best
            .as_ref()
            .is_none_or(|(_, _, current_end, current_prefers_usd)| {
                latest_end > *current_end
                    || (latest_end == *current_end && prefers_usd && !current_prefers_usd)
            });
        if replace {
            best = Some((unit.clone(), rows.clone(), latest_end, prefers_usd));
        }
    }
    best.map(|(unit, rows, latest_end, _)| (unit, rows, latest_end))
}

fn observations_for_metric(
    facts: &Value,
    aliases: &[&str],
) -> Option<(String, String, Vec<Value>)> {
    let namespaces = facts.get("facts")?.as_object()?;
    let mut best: Option<(String, String, Vec<Value>, String)> = None;
    for namespace in ["us-gaap", "ifrs-full"] {
        let Some(taxonomy) = namespaces.get(namespace).and_then(Value::as_object) else {
            continue;
        };
        for alias in aliases {
            let Some(metric) = taxonomy.get(*alias) else {
                continue;
            };
            let Some(units) = metric.get("units").and_then(Value::as_object) else {
                continue;
            };
            let Some((unit, observations, latest_end)) = newest_unit_rows(units) else {
                continue;
            };
            let replace = best
                .as_ref()
                .is_none_or(|(_, _, _, current_end)| latest_end > *current_end);
            if replace {
                best = Some(((*alias).to_owned(), unit, observations, latest_end));
            }
        }
    }
    best.map(|(metric, unit, rows, _)| (metric, unit, rows))
}

fn duration_days(row: &Value) -> Option<i64> {
    let start = text(row.get("start"))?;
    let end = text(row.get("end"))?;
    let start = NaiveDate::parse_from_str(&start, "%Y-%m-%d").ok()?;
    let end = NaiveDate::parse_from_str(&end, "%Y-%m-%d").ok()?;
    Some((end - start).num_days())
}

/// Flow metrics (cash flow, income) arrive as cumulative durations — the same
/// end date often carries both a year-to-date row and a standalone-quarter
/// row (verified live: Constellation end 2026-06-30 has both the 181-day YTD
/// 18.6B and the 91-day Q2 7.5B). Two rules keep the series honest:
/// 1. Within each end date prefer the SHORTEST duration — the most granular
///    measurement, so YTD figures never masquerade as quarterly ones.
/// 2. Across end dates compare only the duration class of the latest end's
///    chosen row, so series never mix quarters with cumulative totals.
fn comparable_duration_rows(rows: Vec<Value>) -> Vec<Value> {
    let mut by_end = BTreeMap::<String, Value>::new();
    for row in rows {
        let Some(end) = text(row.get("end")) else {
            continue;
        };
        let replace = match by_end.get(&end) {
            None => true,
            Some(existing) => {
                let new_days = duration_days(&row).unwrap_or(i64::MAX);
                let old_days = duration_days(existing).unwrap_or(i64::MAX);
                if (new_days - old_days).abs() <= 20 {
                    // Same period restated or refiled with a one-day calendar
                    // shift: the later filing wins, never the obsolete value.
                    text(row.get("filed")) > text(existing.get("filed"))
                } else {
                    // Genuinely different periods sharing an end date (YTD
                    // versus standalone quarter): the most granular wins.
                    new_days < old_days
                }
            }
        };
        if replace {
            by_end.insert(end, row);
        }
    }
    // Same fiscal period refiled across years can also arrive with end dates
    // shifted by a day or two. Collapse approximate duplicates — starts within
    // ten days AND ends within ten days — keeping the latest-filed row so a
    // restatement always supersedes the obsolete value.
    let mut collapsed: Vec<Value> = Vec::new();
    for row in by_end.into_values() {
        let row_days = duration_days(&row);
        let duplicate = collapsed.iter().position(|existing: &Value| {
            let close = |key: &str| match (text(row.get(key)), text(existing.get(key))) {
                (Some(a), Some(b)) => {
                    let parse = |v: &str| NaiveDate::parse_from_str(v, "%Y-%m-%d").ok();
                    match (parse(&a), parse(&b)) {
                        (Some(a), Some(b)) => (a - b).num_days().abs() <= 10,
                        _ => a == b,
                    }
                }
                (None, None) => true,
                _ => false,
            };
            close("start") && close("end")
        });
        match duplicate {
            Some(index) => {
                if text(row.get("filed")) > text(collapsed[index].get("filed")) {
                    collapsed[index] = row;
                }
            }
            None => collapsed.push(row),
        }
    }
    let mut rows: Vec<Value> = collapsed;
    let latest_days = rows
        .iter()
        .filter_map(|row| text(row.get("end")).map(|end| (end, row)))
        .max_by(|(left, _), (right, _)| left.cmp(right))
        .and_then(|(_, row)| duration_days(row));
    if let Some(latest_days) = latest_days {
        rows.retain(|row| duration_days(row).is_none_or(|days| (days - latest_days).abs() <= 20));
    }
    rows
}

fn dedupe_rows(rows: Vec<Value>) -> Vec<Value> {
    let mut by_end = BTreeMap::<String, Value>::new();
    for row in comparable_duration_rows(rows) {
        let Some(end) = text(row.get("end")) else {
            continue;
        };
        if as_f64(row.get("val")).is_none() {
            continue;
        }
        match by_end
            .get(&end)
            .and_then(|existing| text(existing.get("filed")))
        {
            Some(existing_filed)
                if text(row.get("filed")).is_some_and(|filed| filed < existing_filed) => {}
            _ => {
                by_end.insert(end, row);
            }
        }
    }
    by_end.into_values().collect()
}

fn rounded_magnitude(value: f64) -> f64 {
    10f64.powf(value.abs().max(1.0).log10().floor())
}

pub fn parse_sec_company_facts(
    payload: &Value,
    plugin_id: &str,
    context: &SourceContext,
    ticker: &str,
    company_name: &str,
    limit: usize,
) -> Vec<GeoEntity> {
    // SEC returns the CIK as a string for some issuers and a number for
    // others (verified: CoreWeave string, Southern Company number).
    let cik = payload
        .get("cik")
        .and_then(|value| {
            value
                .as_u64()
                .map(|number| number.to_string())
                .or_else(|| value.as_str().map(str::to_owned))
        })
        .unwrap_or_else(|| "unknown".into());
    let mut entities = Vec::new();
    for (metric_label, aliases) in metric_groups() {
        if entities.len() >= limit {
            break;
        }
        let Some((metric_code, unit, raw_rows)) = observations_for_metric(&payload, &aliases)
        else {
            continue;
        };
        let rows = dedupe_rows(raw_rows);
        let values = rows
            .iter()
            .filter_map(|row| as_f64(row.get("val")))
            .collect::<Vec<_>>();
        let Some(latest) = rows.last() else {
            continue;
        };
        let Some(value) = as_f64(latest.get("val")) else {
            continue;
        };
        let end = text(latest.get("end")).unwrap_or_else(|| "unknown".into());
        let timestamp = parse_timestamp_str(&end).unwrap_or_else(Utc::now);
        let previous = rows
            .iter()
            .rev()
            .nth(1)
            .and_then(|row| as_f64(row.get("val")));
        let change = previous.map(|previous| value - previous);
        let change_percent = previous.and_then(|previous| {
            if previous.abs() > f64::EPSILON {
                Some((value - previous) / previous.abs() * 100.0)
            } else {
                None
            }
        });
        let recent = values.iter().rev().take(4).copied().collect::<Vec<_>>();
        let sma4 = mean(&recent);
        let support = recent.iter().copied().reduce(f64::min);
        let resistance = recent.iter().copied().reduce(f64::max);
        let trend = match sma4 {
            Some(average) if value > average => "improving-fundamental-trend",
            Some(average) if value < average => "weakening-fundamental-trend",
            _ => "mixed-fundamental-structure",
        };
        let magnitude = rounded_magnitude(value);
        let pivot = (value / magnitude).round() * magnitude;
        let label = format!("{company_name} {metric_label} — {end}");
        let mut entity = entity_with_context(
            format!("{cik}-{metric_code}-{end}"),
            plugin_id,
            context,
            timestamp,
            label.clone(),
        );
        let mut properties = shared_correlation_properties(context);
        properties.insert("title".into(), json!(label));
        properties.insert("publisher".into(), json!("SEC EDGAR Company Facts"));
        properties.insert("newsCategory".into(), json!("corporate-fundamentals"));
        properties.insert("ticker".into(), json!(ticker));
        properties.insert("companyName".into(), json!(company_name));
        properties.insert("cik".into(), json!(cik));
        properties.insert("metric".into(), json!(metric_label));
        properties.insert("metricCode".into(), json!(metric_code));
        properties.insert("periodEnd".into(), json!(end));
        properties.insert(
            "fiscalYear".into(),
            latest.get("fy").cloned().unwrap_or(Value::Null),
        );
        properties.insert(
            "fiscalPeriod".into(),
            text(latest.get("fp"))
                .map(Value::from)
                .unwrap_or(Value::Null),
        );
        properties.insert(
            "form".into(),
            text(latest.get("form"))
                .map(Value::from)
                .unwrap_or(Value::Null),
        );
        properties.insert(
            "filed".into(),
            text(latest.get("filed"))
                .map(Value::from)
                .unwrap_or(Value::Null),
        );
        properties.insert("value".into(), json!(value));
        properties.insert("valueBn".into(), json!(value / 1_000_000_000.0));
        properties.insert(
            "valueUsdBn".into(),
            if unit == "USD" {
                json!(value / 1_000_000_000.0)
            } else {
                Value::Null
            },
        );
        properties.insert("unit".into(), json!(unit));
        properties.insert(
            "previousValue".into(),
            previous.map(Value::from).unwrap_or(Value::Null),
        );
        properties.insert(
            "change".into(),
            change.map(Value::from).unwrap_or(Value::Null),
        );
        properties.insert(
            "changePercent".into(),
            change_percent.map(Value::from).unwrap_or(Value::Null),
        );
        properties.insert("sma4".into(), sma4.map(Value::from).unwrap_or(Value::Null));
        properties.insert(
            "support4".into(),
            support.map(Value::from).unwrap_or(Value::Null),
        );
        properties.insert(
            "resistance4".into(),
            resistance.map(Value::from).unwrap_or(Value::Null),
        );
        properties.insert("history".into(), json!(rows.iter().rev().take(12).map(|row| json!({
            "end":row.get("end"),"value":row.get("val"),"fiscalYear":row.get("fy"),"fiscalPeriod":row.get("fp"),"form":row.get("form"),"filed":row.get("filed")
        })).collect::<Vec<_>>()));
        properties.insert("keyLevels".into(), json!([
            {"name":"reported fundamental level","price":value,"type":"reported-value"},
            {"name":"nearest lower order-of-magnitude level","price":pivot-magnitude,"type":"fundamental-support"},
            {"name":"nearest order-of-magnitude pivot","price":pivot,"type":"fundamental-pivot"},
            {"name":"nearest upper order-of-magnitude level","price":pivot+magnitude,"type":"fundamental-resistance"},
            {"name":"four-report moving average (MSA)","price":sma4,"type":"moving-average"}
        ]));
        properties.insert("marketStructureAnalysis".into(), json!({
            "alias":"MSA",
            "method":"SEC XBRL fundamentals with sequential momentum, four-report moving average, recent support/resistance, and order-of-magnitude key levels.",
            "trend":trend,
            "value":value,
            "sma4":sma4,
            "support4":support,
            "resistance4":resistance
        }));
        properties.insert("isEventLocation".into(), json!(false));
        properties.insert("geographicMeaning".into(), json!("Coordinates represent the company's headquarters/corporate center, not the filing location."));
        if let Some(keys) = properties
            .get("correlationKeys")
            .and_then(Value::as_array)
            .cloned()
        {
            let mut keys = keys;
            keys.push(json!(ticker.to_ascii_lowercase()));
            keys.push(json!(format!("company:{ticker}")));
            keys.push(json!("corporate-fundamentals"));
            keys.push(json!("sec-edgar"));
            properties.insert("correlationKeys".into(), json!(keys));
        }
        entity.properties = properties;
        entities.push(entity);
    }
    entities
}

#[cfg(test)]
mod tests {
    #[test]
    fn restated_same_period_supersedes_regardless_of_one_day_shift() {
        // SAP pattern: the same fiscal year restated in a later filing with a
        // one-day duration shift — the later-filed (restated) value must win.
        let rows = vec![
            json!({"start":"2017-01-01","end":"2017-12-31","val":4056000000.0,"filed":"2018-02-22"}),
            json!({"start":"2017-01-01","end":"2017-12-30","val":4046000000.0,"filed":"2019-02-21"}),
        ];
        let comparable = super::comparable_duration_rows(rows);
        let december = comparable
            .iter()
            .filter(|row| {
                row.get("end")
                    .and_then(Value::as_str)
                    .is_some_and(|e| e.starts_with("2017-12"))
            })
            .collect::<Vec<_>>();
        assert_eq!(december.len(), 1);
        assert_eq!(
            crate::support::as_f64(december[0].get("val")),
            Some(4046000000.0)
        );
    }

    #[test]
    fn ytd_rows_never_masquerade_as_quarters() {
        // Live Constellation pattern: end 2026-06-30 carries both the 181-day
        // YTD row and the 91-day standalone Q2 row; the series must use Q2.
        let rows = vec![
            json!({"start":"2026-01-01","end":"2026-06-30","val":18626000000.0,"filed":"2026-08-06"}),
            json!({"start":"2026-04-01","end":"2026-06-30","val":7504000000.0,"filed":"2026-08-06"}),
            json!({"start":"2026-01-01","end":"2026-03-31","val":11122000000.0,"filed":"2026-05-11"}),
        ];
        let comparable = super::comparable_duration_rows(rows);
        // Q1 (itself a ~90-day row) and standalone Q2 both survive; the
        // 181-day YTD row for the same end date is gone.
        assert_eq!(comparable.len(), 2);
        let june = comparable
            .iter()
            .find(|row| row.get("end").and_then(Value::as_str) == Some("2026-06-30"))
            .expect("june row present");
        assert_eq!(crate::support::as_f64(june.get("val")), Some(7504000000.0));
    }

    use super::*;
    use crate::yahoo::SourceContext;

    #[test]
    fn parses_company_facts_metric() {
        let payload = json!({"cik":320193,"facts":{"us-gaap":{"Revenues":{"units":{"USD":[
            {"end":"2025-09-30","val":100000000000.0,"fy":2025,"fp":"FY","form":"10-K","filed":"2025-10-31"},
            {"end":"2026-09-30","val":110000000000.0,"fy":2026,"fp":"FY","form":"10-K","filed":"2026-10-31"}
        ]}}}}});
        let context = SourceContext {
            latitude: 37.3,
            longitude: -122.0,
            anchor_label: "Cupertino".into(),
            theme: "fundamentals".into(),
            asset_class: "equities".into(),
            keywords: vec![],
            related_layers: vec![],
        };
        let rows = parse_sec_company_facts(&payload, "earth.test", &context, "AAPL", "Apple", 10);
        assert!(!rows.is_empty());
        assert_eq!(rows[0].properties["ticker"], json!("AAPL"));
    }

    fn test_context() -> SourceContext {
        SourceContext {
            latitude: 35.0,
            longitude: 137.0,
            anchor_label: "test headquarters".into(),
            theme: "fundamentals".into(),
            asset_class: "equities".into(),
            keywords: vec![],
            related_layers: vec![],
        }
    }

    #[test]
    fn prefers_newer_ifrs_over_stale_us_gaap() {
        let payload = json!({"cik":1094517,"facts":{
            "us-gaap":{"Revenues":{"units":{"USD":[{"end":"2020-03-31","val":1.0,"form":"20-F","filed":"2020-06-01"}]}}},
            "ifrs-full":{"Revenue":{"units":{"JPY":[{"end":"2025-03-31","val":2.0,"form":"20-F","filed":"2025-06-01"}]}}}
        }});
        let rows =
            parse_sec_company_facts(&payload, "earth.test", &test_context(), "TM", "Toyota", 2);
        assert_eq!(rows[0].properties["periodEnd"], json!("2025-03-31"));
        assert_eq!(rows[0].properties["metricCode"], json!("Revenue"));
        assert_eq!(rows[0].properties["unit"], json!("JPY"));
    }

    #[test]
    fn prefers_newest_unit_over_stale_usd_translation() {
        let payload = json!({"cik":1000184,"facts":{"ifrs-full":{"Revenue":{"units":{
            "USD":[{"end":"2017-12-31","val":1.0,"form":"20-F","filed":"2018-02-01"}],
            "EUR":[{"end":"2025-12-31","val":2.0,"form":"20-F","filed":"2026-02-01"}]
        }}}}});
        let rows =
            parse_sec_company_facts(&payload, "earth.test", &test_context(), "SAP", "SAP", 2);
        assert_eq!(rows[0].properties["periodEnd"], json!("2025-12-31"));
        assert_eq!(rows[0].properties["unit"], json!("EUR"));
    }
}
