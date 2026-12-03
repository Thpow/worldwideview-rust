use crate::yahoo::{entity_with_context, shared_correlation_properties, SourceContext};
use chrono::{NaiveDate, Utc};
use serde_json::{json, Value};
use std::collections::{BTreeSet, HashMap};
use wwv_core::GeoEntity;

#[derive(Clone)]
struct ClaimsRow {
    state: String,
    report_date: String,
    reflected_week: String,
    initial_claims: f64,
    continued_weeks: f64,
    average_continued_weeks: f64,
    covered_employment: f64,
    insured_rate: Option<f64>,
    status: String,
}

fn number(row: &csv::StringRecord, index: usize) -> f64 {
    row.get(index)
        .and_then(|value| value.trim().replace(',', "").parse::<f64>().ok())
        .filter(|value| value.is_finite())
        .unwrap_or(0.0)
}

fn timestamp(date: &str) -> chrono::DateTime<Utc> {
    NaiveDate::parse_from_str(date, "%Y-%m-%d")
        .ok()
        .and_then(|date| date.and_hms_opt(0, 0, 0))
        .map(|naive| chrono::DateTime::<Utc>::from_naive_utc_and_offset(naive, Utc))
        .unwrap_or_else(Utc::now)
}

fn pct_change(current: f64, previous: f64) -> Option<f64> {
    (previous != 0.0).then_some((current - previous) / previous * 100.0)
}

fn round2(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

/// Parse the DOL ETA-539 state weekly claims CSV into a current national labor pulse.
///
/// Important semantics: c3 is state UI initial claims, c8 is adjusted continued
/// weeks claimed, c17 is average adjusted total continued weeks claimed, c18 is
/// covered employment, and c19 is the insured unemployment rate. The file is
/// state-reported and non-seasonally-adjusted; it is not the seasonally adjusted
/// national headline print.
pub fn parse_dol_weekly_claims(
    bytes: &[u8],
    plugin_id: &str,
    context: &SourceContext,
    _limit: usize,
) -> Vec<GeoEntity> {
    let mut reader = csv::ReaderBuilder::new().flexible(true).from_reader(bytes);
    let mut rows = Vec::new();
    for row in reader.records().map_while(Result::ok) {
        if row.len() < 23 {
            continue;
        }
        let state = row.get(0).unwrap_or("").trim().to_owned();
        let report_date = row.get(1).unwrap_or("").trim().to_owned();
        let reflected_week = row.get(3).unwrap_or("").trim().to_owned();
        if state.len() != 2 || report_date.len() != 10 || reflected_week.len() != 10 {
            continue;
        }
        rows.push(ClaimsRow {
            state,
            report_date,
            reflected_week,
            initial_claims: number(&row, 4),
            continued_weeks: number(&row, 9),
            average_continued_weeks: number(&row, 18),
            covered_employment: number(&row, 19),
            insured_rate: row
                .get(20)
                .and_then(|value| value.trim().parse::<f64>().ok()),
            // ETA-539 column c22 (file index 23) is the state extended-benefit
            // status code; index 22 is c21, a numeric rate comparison.
            status: row.get(23).unwrap_or("").trim().to_owned(),
        });
    }
    let dates = rows
        .iter()
        .map(|row| row.report_date.clone())
        .collect::<BTreeSet<_>>();
    let Some(latest_date) = dates.iter().next_back().cloned() else {
        return vec![];
    };
    let previous_date = dates.iter().rev().nth(1).cloned();
    let latest = rows
        .iter()
        .filter(|row| row.report_date == latest_date)
        .cloned()
        .collect::<Vec<_>>();
    if latest.is_empty() {
        return vec![];
    }
    let year_ago_date = NaiveDate::parse_from_str(&latest_date, "%Y-%m-%d")
        .ok()
        .map(|date| date - chrono::Duration::days(364))
        .map(|date| date.format("%Y-%m-%d").to_string());
    let year_ago_rows = year_ago_date
        .as_ref()
        .map(|date| {
            rows.iter()
                .filter(|row| &row.report_date == date)
                .cloned()
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let year_initial = year_ago_rows
        .iter()
        .map(|row| row.initial_claims)
        .sum::<f64>();
    let year_continued = year_ago_rows
        .iter()
        .map(|row| row.continued_weeks)
        .sum::<f64>();
    let previous_by_state = previous_date
        .as_ref()
        .map(|date| {
            rows.iter()
                .filter(|row| &row.report_date == date)
                .map(|row| (row.state.clone(), row.clone()))
                .collect::<HashMap<_, _>>()
        })
        .unwrap_or_default();

    let initial = latest.iter().map(|row| row.initial_claims).sum::<f64>();
    let continued = latest.iter().map(|row| row.continued_weeks).sum::<f64>();
    let average_continued = latest
        .iter()
        .map(|row| row.average_continued_weeks)
        .sum::<f64>();
    let covered = latest.iter().map(|row| row.covered_employment).sum::<f64>();
    let previous_initial = previous_by_state
        .values()
        .map(|row| row.initial_claims)
        .sum::<f64>();
    let previous_continued = previous_by_state
        .values()
        .map(|row| row.continued_weeks)
        .sum::<f64>();
    let initial_year_change_pct = pct_change(initial, year_initial);
    let continued_year_change_pct = pct_change(continued, year_continued);
    let initial_change_pct = pct_change(initial, previous_initial);
    let continued_change_pct = pct_change(continued, previous_continued);
    // DOL's published insured unemployment rate uses the 13-week average of
    // continued weeks claimed, not the single week — verified against the csv:
    // AK 16996/205263*100 = 8.28 exactly matches the published state rate,
    // while the weekly figure would give 10.34. National must match the states.
    let insured_rate = (covered > 0.0).then_some(average_continued / covered * 100.0);

    let mut state_changes = latest
        .iter()
        .filter_map(|row| {
            previous_by_state.get(&row.state).map(|previous| {
                json!({
                    "state": row.state,
                    "initialClaims": row.initial_claims,
                    "initialClaimsChangePct": pct_change(row.initial_claims, previous.initial_claims),
                    "insuredRatePct": row.insured_rate,
                    "status": row.status,
                })
            })
        })
        .collect::<Vec<_>>();
    state_changes.sort_by(|left, right| {
        right
            .get("initialClaimsChangePct")
            .and_then(Value::as_f64)
            .unwrap_or(f64::NEG_INFINITY)
            .total_cmp(
                &left
                    .get("initialClaimsChangePct")
                    .and_then(Value::as_f64)
                    .unwrap_or(f64::NEG_INFINITY),
            )
    });
    let increases = state_changes
        .iter()
        .filter(|row| {
            row.get("initialClaimsChangePct")
                .and_then(Value::as_f64)
                .unwrap_or(0.0)
                > 0.0
        })
        .count();
    let reflected_week = latest
        .iter()
        .map(|row| row.reflected_week.clone())
        .max()
        .unwrap_or_default();
    let trend = match (initial_change_pct, initial_year_change_pct) {
        (Some(_), Some(year)) if year > 2.0 => "rising-yearly-claims-labor-softening",
        (Some(_), Some(year)) if year < -2.0 => "falling-yearly-claims-labor-resilience",
        (Some(week), _) if week > 2.0 => "seasonal-weekly-claims-increase",
        (Some(week), _) if week < -2.0 => "seasonal-weekly-claims-decrease",
        _ => "stable-claims-mixed-labor",
    };

    let mut entity = entity_with_context(
        format!("national-{latest_date}"),
        plugin_id,
        context,
        timestamp(&latest_date),
        format!(
            "US state UI claims — initial {initial:.0}, insured rate {:.2}%",
            insured_rate.unwrap_or(0.0)
        ),
    );
    let mut properties = shared_correlation_properties(context);
    properties.insert("newsCategory".into(), json!("macro-labor"));
    properties.insert("publisher".into(), json!("US Department of Labor ETA"));
    properties.insert("reportDate".into(), json!(latest_date));
    properties.insert("reflectedWeekEnding".into(), json!(reflected_week));
    properties.insert("initialClaimsNsa".into(), json!(initial));
    properties.insert("continuedWeeksClaimedNsa".into(), json!(continued));
    properties.insert(
        "averageContinuedWeeksClaimedNsa".into(),
        json!(average_continued),
    );
    properties.insert("coveredEmployment".into(), json!(covered));
    properties.insert(
        "insuredUnemploymentRatePct".into(),
        insured_rate
            .map(|v| json!(round2(v)))
            .unwrap_or(Value::Null),
    );
    properties.insert(
        "initialClaimsWeekChangePct".into(),
        initial_change_pct
            .map(|v| json!(round2(v)))
            .unwrap_or(Value::Null),
    );
    properties.insert(
        "continuedClaimsWeekChangePct".into(),
        continued_change_pct
            .map(|v| json!(round2(v)))
            .unwrap_or(Value::Null),
    );
    properties.insert(
        "yearAgoReportDate".into(),
        year_ago_date.map(Value::from).unwrap_or(Value::Null),
    );
    properties.insert(
        "initialClaimsYearChangePct".into(),
        initial_year_change_pct
            .map(|v| json!(round2(v)))
            .unwrap_or(Value::Null),
    );
    properties.insert(
        "continuedClaimsYearChangePct".into(),
        continued_year_change_pct
            .map(|v| json!(round2(v)))
            .unwrap_or(Value::Null),
    );
    properties.insert("stateCount".into(), json!(latest.len()));
    properties.insert("statesWithInitialClaimsIncrease".into(), json!(increases));
    properties.insert(
        "topStateInitialClaimsIncreases".into(),
        json!(state_changes
            .iter()
            .filter(|row| {
                row.get("initialClaimsChangePct")
                    .and_then(Value::as_f64)
                    .unwrap_or(0.0)
                    > 0.0
            })
            .take(8)
            .cloned()
            .collect::<Vec<_>>()),
    );
    properties.insert("dataSemantics".into(), json!("DOL ETA-539 state-reported non-seasonally-adjusted administrative claims. This is not the seasonally adjusted national initial-claims headline and may be revised by states."));
    properties.insert("timestampMeaning".into(), json!("Timestamp is the Saturday report-period ending date at 00:00 UTC. Initial claims are for the report week itself; continued weeks and insured unemployment reflect the week ending seven days earlier (the ETA-539 reflected week)."));
    properties.insert("marketStructureAnalysis".into(), json!({
        "alias": "MSA",
        "method": "Latest state-reported UI claims versus prior report week; rising initial claims and broad state increases indicate labor softening.",
        "trend": trend,
        "initialClaims": initial,
        "initialClaimsWeekChangePct": initial_change_pct,
        "initialClaimsYearChangePct": initial_year_change_pct,
        "continuedClaimsYearChangePct": continued_year_change_pct,
        "insuredUnemploymentRatePct": insured_rate,
        "statesWithInitialClaimsIncrease": increases,
        "stateCount": latest.len(),
    }));
    properties.insert(
        "keyLevels".into(),
        json!([
            {"name":"current NSA initial claims","price":initial,"type":"labor-level"},
            {"name":"prior NSA initial claims","price":previous_initial,"type":"labor-prior"},
            {"name":"year-ago NSA initial claims","price":year_initial,"type":"labor-year-ago"},
            {"name":"insured unemployment rate","price":insured_rate,"type":"labor-rate"}
        ]),
    );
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
    fn parses_latest_national_claims() {
        let csv = b"st,rptdate,c1,c2,c3,c4,c5,c6,c7,c8,c9,c10,c11,c12,c13,c14,c15,c16,c17,c18,c19,c20,c21,c22,c23\nCA,2026-11-14,45,2026-11-07,40000,0,0,0,0,300000,0,0,0,0,0,0,0,0,310000,18000000,1.72,1.9,90,E,2021-01-01\nTX,2026-11-14,45,2026-11-07,20000,0,0,0,0,100000,0,0,0,0,0,0,0,0,100000,10000000,1.0,1.1,90,E,2021-01-01\nCA,2026-11-21,46,2026-11-14,42000,0,0,0,0,301000,0,0,0,0,0,0,0,0,311000,18000000,1.73,1.9,90,E,2021-01-01\nTX,2026-11-21,46,2026-11-14,24000,0,0,0,0,101000,0,0,0,0,0,0,0,0,105000,10000000,1.05,1.1,90,E,2021-01-01\n";
        let entities = parse_dol_weekly_claims(csv, "test.dol", &context(), 10);
        assert_eq!(entities.len(), 1);
        let props = &entities[0].properties;
        assert_eq!(props["initialClaimsNsa"], json!(66000.0));
        assert_eq!(props["initialClaimsWeekChangePct"], json!(10.0));
        assert_eq!(props["stateCount"], json!(2));
    }
}
