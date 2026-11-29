use crate::yahoo::{entity_with_context, shared_correlation_properties, SourceContext};
use chrono::{NaiveDate, TimeZone, Utc};
use serde_json::{json, Value};
use wwv_core::GeoEntity;

fn number(value: Option<&Value>) -> Option<f64> {
    value.and_then(|value| {
        value
            .as_f64()
            .or_else(|| value.as_str()?.parse::<f64>().ok())
            .filter(|value| value.is_finite())
    })
}

fn date_timestamp(value: Option<&str>) -> chrono::DateTime<Utc> {
    value
        .and_then(|value| NaiveDate::parse_from_str(value, "%Y-%m-%d").ok())
        .and_then(|date| date.and_hms_opt(0, 0, 0))
        .map(|naive| chrono::DateTime::<Utc>::from_naive_utc_and_offset(naive, Utc))
        .unwrap_or_else(Utc::now)
}

fn nyfed_properties(context: &SourceContext, market: &str) -> serde_json::Map<String, Value> {
    let mut properties = shared_correlation_properties(context);
    properties.insert("newsCategory".into(), json!("central-bank-liquidity"));
    properties.insert("market".into(), json!(market));
    properties.insert("locationType".into(), json!("central-bank-liquidity"));
    properties.insert("isEventLocation".into(), json!(false));
    properties
}

/// Parse all latest New York Fed reference rates.
pub fn parse_nyfed_reference_rates(
    payload: &Value,
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
) -> Vec<GeoEntity> {
    let Some(rows) = payload.get("refRates").and_then(Value::as_array) else {
        return vec![];
    };
    let rate_by_type = |rate_type: &str| {
        rows.iter()
            .find(|row| row.get("type").and_then(Value::as_str) == Some(rate_type))
            .and_then(|row| number(row.get("percentRate")))
    };
    let sofr_effr_spread_bps = rate_by_type("SOFR")
        .zip(rate_by_type("EFFR"))
        .map(|(sofr, effr)| ((sofr - effr) * 10000.0).round() / 100.0);
    rows.iter()
        .take(limit)
        .filter_map(|row| {
            let rate_type = row.get("type")?.as_str()?;
            let rate = number(row.get("percentRate"));
            let percentile1 = number(row.get("percentPercentile1"));
            let percentile99 = number(row.get("percentPercentile99"));
            let percentile_spread = percentile1.zip(percentile99).map(|(low, high)| high - low);
            let target_from = number(row.get("targetRateFrom"));
            let target_to = number(row.get("targetRateTo"));
            let target_position = rate.zip(target_from).zip(target_to).and_then(
                |((rate, from), to)| (to != from).then_some((rate - from) / (to - from)),
            );
            let state = if rate_type == "SOFR"
                && sofr_effr_spread_bps.is_some_and(|spread| spread >= 10.0)
            {
                "secured-funding-stress"
            } else if percentile_spread.is_some_and(|spread| spread >= 0.2) {
                "wide-rate-dispersion"
            } else if target_position.is_some_and(|position| position >= 0.9) {
                "near-target-ceiling"
            } else if target_position.is_some_and(|position| position <= 0.1) {
                "near-target-floor"
            } else {
                "normal-reference-rate"
            };
            let timestamp = date_timestamp(row.get("effectiveDate").and_then(Value::as_str));
            let mut entity = entity_with_context(
                format!("nyfed-reference-rate-{}", rate_type.to_ascii_lowercase()),
                plugin_id,
                context,
                timestamp,
                format!("NY Fed {rate_type} Reference Rate"),
            );
            let mut properties = nyfed_properties(context, "New York Fed reference rates");
            properties.insert("rateType".into(), json!(rate_type));
            properties.insert("percentRate".into(), json!(rate));
            properties.insert("index".into(), json!(number(row.get("index"))));
            properties.insert("average30day".into(), json!(number(row.get("average30day"))));
            properties.insert("average90day".into(), json!(number(row.get("average90day"))));
            properties.insert("average180day".into(), json!(number(row.get("average180day"))));
            properties.insert("percentile1".into(), json!(percentile1));
            properties.insert("percentile25".into(), json!(number(row.get("percentPercentile25"))));
            properties.insert("percentile75".into(), json!(number(row.get("percentPercentile75"))));
            properties.insert("percentile99".into(), json!(percentile99));
            properties.insert("percentileSpread".into(), json!(percentile_spread));
            properties.insert("targetRateFrom".into(), json!(target_from));
            properties.insert("targetRateTo".into(), json!(target_to));
            properties.insert("targetRangePosition".into(), json!(target_position));
            properties.insert("volumeInBillions".into(), json!(number(row.get("volumeInBillions"))));
            properties.insert("sofrEffrSpreadBps".into(), json!(sofr_effr_spread_bps));
            properties.insert("rateState".into(), json!(state));
            properties.insert("timestampMeaning".into(), json!("Entity timestamps use the official effective date at 00:00 UTC; publication occurs later and percentile/volume fields describe transactions for that effective date."));
            properties.insert("keyLevels".into(), json!([
                {"type":"rate","label":"Reference rate","value":rate,"unit":"percent"},
                {"type":"percentile-1","label":"1st percentile transaction rate","value":percentile1,"unit":"percent"},
                {"type":"percentile-99","label":"99th percentile transaction rate","value":percentile99,"unit":"percent"},
                {"type":"target-ceiling","label":"Policy target ceiling","value":target_to,"unit":"percent"}
            ]));
            properties.insert("marketStructureAnalysis".into(), json!({
                "alias":"MSA",
                "scope":"official daily US money-market reference rates",
                "trendState":state,
                "supportLevel":percentile1,
                "resistanceLevel":percentile99,
                "sofrEffrSpreadBps":sofr_effr_spread_bps,
                "targetRangePosition":target_position,
                "interpretation":"A widening SOFR-EFFR spread or upper-percentile rate dispersion signals secured funding pressure before broader credit and equity volatility."
            }));
            properties.insert("correlationKeys".into(), json!([
                "rates", "liquidity", "money-markets", "central-banks", format!("rate:{}", rate_type.to_ascii_lowercase())
            ]));
            properties.insert("relatedLayers".into(), json!([
                "earth.treasury-yield-curve", "earth.treasury-note-auctions", "earth.fred-sofr", "earth.google-news-central-banks-rates"
            ]));
            entity.properties = properties;
            Some(entity)
        })
        .collect()
}

/// Parse recent New York Fed reverse-repo operations into liquidity absorption state.
pub fn parse_nyfed_reverse_repo(
    payload: &Value,
    plugin_id: &str,
    context: &SourceContext,
) -> Vec<GeoEntity> {
    let Some(rows) = payload
        .get("repo")
        .and_then(|repo| repo.get("operations"))
        .and_then(Value::as_array)
    else {
        return vec![];
    };
    let mut operations = rows
        .iter()
        .filter_map(|row| {
            let date = row.get("operationDate")?.as_str()?.to_owned();
            let accepted = number(row.get("totalAmtAccepted"))?;
            Some((date, row, accepted))
        })
        .collect::<Vec<_>>();
    operations.sort_by(|left, right| left.0.cmp(&right.0));
    let Some((date, latest, accepted_raw)) = operations.last() else {
        return vec![];
    };
    let accepted_billions = accepted_raw / 1_000_000_000.0;
    let submitted_billions = number(latest.get("totalAmtSubmitted")).map(|value| value / 1e9);
    let allocation_ratio = submitted_billions
        .and_then(|submitted| (submitted != 0.0).then_some(accepted_billions / submitted));
    let participating = number(latest.get("participatingCpty"));
    let accepted_counterparties = number(latest.get("acceptedCpty"));
    let detail = latest
        .get("details")
        .and_then(Value::as_array)
        .and_then(|rows| rows.first());
    let offering_rate = detail.and_then(|row| number(row.get("percentOfferingRate")));
    let award_rate = detail.and_then(|row| number(row.get("percentAwardRate")));
    let amounts = operations
        .iter()
        .map(|(_, _, amount)| amount / 1e9)
        .collect::<Vec<_>>();
    let average = amounts.iter().sum::<f64>() / amounts.len() as f64;
    let maximum = amounts.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let minimum = amounts.iter().copied().fold(f64::INFINITY, f64::min);
    let previous = operations
        .len()
        .checked_sub(2)
        .and_then(|index| operations.get(index))
        .map(|(_, _, amount)| amount / 1e9);
    let change_pct = previous.and_then(|previous| {
        (previous != 0.0).then_some((accepted_billions - previous) / previous * 100.0)
    });
    let state = if allocation_ratio.is_some_and(|ratio| ratio < 0.95) {
        "reverse-repo-demand-capped"
    } else if change_pct.is_some_and(|change| change <= -20.0) {
        "reverse-repo-liquidity-drainage"
    } else if change_pct.is_some_and(|change| change >= 20.0) {
        "reverse-repo-liquidity-absorption"
    } else {
        "stable-reverse-repo-liquidity"
    };
    let timestamp = latest
        .get("lastUpdated")
        .and_then(Value::as_str)
        .and_then(|value| chrono::NaiveDateTime::parse_from_str(value, "%Y-%m-%d %H:%M:%S").ok())
        .and_then(|naive| {
            chrono_tz::America::New_York
                .from_local_datetime(&naive)
                .single()
        })
        .map(|timestamp| timestamp.with_timezone(&Utc))
        .unwrap_or_else(|| date_timestamp(Some(date)));
    let mut entity = entity_with_context(
        "nyfed-reverse-repo-operation".to_owned(),
        plugin_id,
        context,
        timestamp,
        "NY Fed Reverse Repo Liquidity".to_owned(),
    );
    let mut properties =
        nyfed_properties(context, "New York Fed overnight reverse-repo operations");
    properties.insert("operationDate".into(), json!(date));
    properties.insert("operationType".into(), json!(latest.get("operationType")));
    properties.insert("term".into(), json!(latest.get("term")));
    properties.insert("acceptedAmountBillions".into(), json!(accepted_billions));
    properties.insert("submittedAmountBillions".into(), json!(submitted_billions));
    properties.insert("allocationRatio".into(), json!(allocation_ratio));
    properties.insert("participatingCounterparties".into(), json!(participating));
    properties.insert(
        "acceptedCounterparties".into(),
        json!(accepted_counterparties),
    );
    properties.insert("offeringRatePct".into(), json!(offering_rate));
    properties.insert("awardRatePct".into(), json!(award_rate));
    properties.insert("recentAverageAcceptedBillions".into(), json!(average));
    properties.insert("recentMaximumAcceptedBillions".into(), json!(maximum));
    properties.insert("recentMinimumAcceptedBillions".into(), json!(minimum));
    properties.insert("dayOverDayChangePct".into(), json!(change_pct));
    properties.insert("liquidityState".into(), json!(state));
    properties.insert("timestampMeaning".into(), json!("Entity timestamps use the official lastUpdated time converted from New York local time to UTC."));
    properties.insert("keyLevels".into(), json!([
        {"type":"accepted-amount","label":"Latest accepted reverse-repo amount","value":accepted_billions,"unit":"USD billions"},
        {"type":"submitted-amount","label":"Latest submitted reverse-repo amount","value":submitted_billions,"unit":"USD billions"},
        {"type":"recent-minimum","label":"Recent minimum accepted amount","value":minimum,"unit":"USD billions"},
        {"type":"recent-maximum","label":"Recent maximum accepted amount","value":maximum,"unit":"USD billions"}
    ]));
    properties.insert("marketStructureAnalysis".into(), json!({
        "alias":"MSA",
        "scope":"official New York Fed overnight reverse-repo liquidity operations",
        "trendState":state,
        "supportLevel":minimum,
        "resistanceLevel":maximum,
        "acceptedAmountBillions":accepted_billions,
        "allocationRatio":allocation_ratio,
        "dayOverDayChangePct":change_pct,
        "interpretation":"Rising reverse-repo use indicates cash being absorbed by the Fed facility; persistent drainage can release money-market liquidity into bills, repo, risk assets, and bank reserves."
    }));
    properties.insert(
        "correlationKeys".into(),
        json!([
            "rates",
            "liquidity",
            "money-markets",
            "reverse-repo",
            "central-banks"
        ]),
    );
    properties.insert(
        "relatedLayers".into(),
        json!([
            "earth.nyfed-reference-rates",
            "earth.treasury-bill-auctions",
            "earth.fred-sofr",
            "earth.google-news-central-banks-rates"
        ]),
    );
    entity.properties = properties;
    vec![entity]
}

/// Parse the latest SOMA holdings summary and weekly balance-sheet direction.
pub fn parse_nyfed_soma_holdings(
    payload: &Value,
    plugin_id: &str,
    context: &SourceContext,
) -> Vec<GeoEntity> {
    let Some(rows) = payload
        .get("soma")
        .and_then(|soma| soma.get("summary"))
        .and_then(Value::as_array)
    else {
        return vec![];
    };
    let holdings = rows
        .iter()
        .filter_map(|row| {
            Some((
                row.get("asOfDate")?.as_str()?.to_owned(),
                number(row.get("total"))?,
                row,
            ))
        })
        .collect::<Vec<_>>();
    let Some((date, total_raw, latest)) = holdings.last() else {
        return vec![];
    };
    let total_billions = total_raw / 1e9;
    let component = |name: &str| number(latest.get(name)).map(|value| value / 1e9);
    let previous = holdings
        .len()
        .checked_sub(2)
        .and_then(|index| holdings.get(index))
        .map(|(_, total, _)| total / 1e9);
    let four_weeks_back = holdings
        .len()
        .checked_sub(5)
        .and_then(|index| holdings.get(index))
        .map(|(_, total, _)| total / 1e9);
    let weekly_change = previous.map(|previous| total_billions - previous);
    let four_week_change = four_weeks_back.map(|previous| total_billions - previous);
    let mbs = component("mbs");
    let bills = component("bills");
    let notes_bonds = component("notesbonds");
    let tips = component("tips");
    let agencies = component("agencies");
    let state = if four_week_change.is_some_and(|change| change <= -25.0) {
        "balance-sheet-runoff"
    } else if four_week_change.is_some_and(|change| change >= 25.0) {
        "balance-sheet-expansion"
    } else {
        "stable-balance-sheet"
    };
    let timestamp = date_timestamp(Some(date));
    let mut entity = entity_with_context(
        "nyfed-soma-holdings".to_owned(),
        plugin_id,
        context,
        timestamp,
        "NY Fed SOMA Holdings".to_owned(),
    );
    let mut properties = nyfed_properties(
        context,
        "Federal Reserve System Open Market Account holdings",
    );
    properties.insert("asOfDate".into(), json!(date));
    properties.insert("totalHoldingsBillions".into(), json!(total_billions));
    properties.insert("weeklyChangeBillions".into(), json!(weekly_change));
    properties.insert("fourWeekChangeBillions".into(), json!(four_week_change));
    properties.insert("mbsBillions".into(), json!(mbs));
    properties.insert("billsBillions".into(), json!(bills));
    properties.insert("notesBondsBillions".into(), json!(notes_bonds));
    properties.insert("tipsBillions".into(), json!(tips));
    properties.insert("agenciesBillions".into(), json!(agencies));
    properties.insert(
        "mbsShare".into(),
        json!(mbs.and_then(|mbs| (total_billions != 0.0).then_some(mbs / total_billions))),
    );
    properties.insert("balanceSheetState".into(), json!(state));
    properties.insert("timestampMeaning".into(), json!("Entity timestamps use the official weekly asOfDate at 00:00 UTC rather than the publication time."));
    properties.insert("keyLevels".into(), json!([
        {"type":"total-holdings","label":"Total SOMA holdings","value":total_billions,"unit":"USD billions"},
        {"type":"weekly-change","label":"Weekly holdings change","value":weekly_change,"unit":"USD billions"},
        {"type":"four-week-change","label":"Four-week holdings change","value":four_week_change,"unit":"USD billions"},
        {"type":"mbs-holdings","label":"Mortgage-backed securities holdings","value":mbs,"unit":"USD billions"}
    ]));
    properties.insert("marketStructureAnalysis".into(), json!({
        "alias":"MSA",
        "scope":"official weekly Federal Reserve SOMA balance-sheet holdings",
        "trendState":state,
        "supportLevel":four_weeks_back,
        "resistanceLevel":total_billions,
        "totalHoldingsBillions":total_billions,
        "fourWeekChangeBillions":four_week_change,
        "interpretation":"SOMA runoff tightens system liquidity and bank reserves, while expansion or stabilization can ease funding pressure across Treasuries, repo, credit, equities, and crypto."
    }));
    properties.insert(
        "correlationKeys".into(),
        json!([
            "rates",
            "liquidity",
            "central-banks",
            "balance-sheet",
            "quantitative-tightening"
        ]),
    );
    properties.insert(
        "relatedLayers".into(),
        json!([
            "earth.nyfed-reference-rates",
            "earth.nyfed-reverse-repo-operations",
            "earth.treasury-yield-curve",
            "earth.fred-sofr"
        ]),
    );
    entity.properties = properties;
    vec![entity]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn context() -> SourceContext {
        SourceContext {
            latitude: 40.708,
            longitude: -74.008,
            anchor_label: "New York Fed".into(),
            theme: "rates".into(),
            asset_class: "rates".into(),
            keywords: vec!["liquidity".into()],
            related_layers: vec![],
        }
    }

    #[test]
    fn parses_reference_rates_and_funding_spread() {
        let payload = json!({"refRates":[
            {"effectiveDate":"2026-11-25","type":"EFFR","percentRate":3.88,"percentPercentile1":3.85,"percentPercentile99":3.95,"targetRateFrom":3.75,"targetRateTo":4.0,"volumeInBillions":84},
            {"effectiveDate":"2026-11-25","type":"SOFR","percentRate":4.05,"percentPercentile1":3.89,"percentPercentile99":4.15,"volumeInBillions":3145}
        ]});
        let entities = parse_nyfed_reference_rates(&payload, "test.rates", &context(), 10);
        assert_eq!(entities.len(), 2);
        let sofr = entities
            .iter()
            .find(|entity| entity.properties["rateType"] == json!("SOFR"))
            .unwrap();
        assert_eq!(sofr.properties["sofrEffrSpreadBps"], json!(17.0));
        assert_eq!(
            sofr.properties["rateState"],
            json!("secured-funding-stress")
        );
    }

    #[test]
    fn parses_reverse_repo_liquidity_change() {
        let payload = json!({"repo":{"operations":[
            {"operationDate":"2026-11-26","totalAmtSubmitted":500000000i64,"totalAmtAccepted":500000000i64,"details":[]},
            {"operationDate":"2026-11-27","lastUpdated":"2026-11-27 13:15:31","totalAmtSubmitted":350000000i64,"totalAmtAccepted":350000000i64,"participatingCpty":1,"acceptedCpty":1,"details":[{"percentOfferingRate":3.75,"percentAwardRate":3.75}]}
        ]}});
        let entities = parse_nyfed_reverse_repo(&payload, "test.rrp", &context());
        assert_eq!(entities.len(), 1);
        assert_eq!(
            entities[0].properties["acceptedAmountBillions"],
            json!(0.35)
        );
        assert_eq!(
            entities[0].properties["liquidityState"],
            json!("reverse-repo-liquidity-drainage")
        );
    }

    #[test]
    fn parses_soma_balance_sheet_direction() {
        let payload = json!({"soma":{"summary":[
            {"asOfDate":"2026-10-28","total":"6500000000000","mbs":"1800000000000"},
            {"asOfDate":"2026-11-04","total":"6480000000000","mbs":"1800000000000"},
            {"asOfDate":"2026-11-11","total":"6460000000000","mbs":"1800000000000"},
            {"asOfDate":"2026-11-18","total":"6440000000000","mbs":"1800000000000"},
            {"asOfDate":"2026-11-25","total":"6420000000000","mbs":"1800000000000","cmbs":"0","tips":"0","frn":"0","tipsInflationCompensation":"0","notesbonds":"0","bills":"0","agencies":"0"}
        ]}});
        let entities = parse_nyfed_soma_holdings(&payload, "test.soma", &context());
        assert_eq!(entities.len(), 1);
        assert_eq!(
            entities[0].properties["totalHoldingsBillions"],
            json!(6420.0)
        );
        assert_eq!(
            entities[0].properties["balanceSheetState"],
            json!("balance-sheet-runoff")
        );
    }
}
