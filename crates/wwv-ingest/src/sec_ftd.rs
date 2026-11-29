use crate::yahoo::{entity_with_context, shared_correlation_properties, SourceContext};
use chrono::{NaiveDate, Utc};
use serde_json::{json, Value};
use std::collections::HashMap;
use wwv_core::GeoEntity;

#[derive(Clone)]
struct FtdRow {
    date: String,
    cusip: String,
    symbol: String,
    quantity: f64,
    description: String,
    price: f64,
}

fn slug(value: &str) -> String {
    value
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() {
                character.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect::<String>()
        .trim_matches('-')
        .to_owned()
}

fn round2(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

fn timestamp(date: &str) -> chrono::DateTime<Utc> {
    NaiveDate::parse_from_str(date, "%Y%m%d")
        .ok()
        .and_then(|date| date.and_hms_opt(0, 0, 0))
        .map(|naive| chrono::DateTime::<Utc>::from_naive_utc_and_offset(naive, Utc))
        .unwrap_or_else(Utc::now)
}

fn base_properties(context: &SourceContext) -> serde_json::Map<String, Value> {
    let mut properties = shared_correlation_properties(context);
    properties.insert("newsCategory".into(), json!("market-microstructure"));
    properties.insert("market".into(), json!("SEC NSCC fails-to-deliver"));
    properties.insert("locationType".into(), json!("market-settlement-risk"));
    properties.insert("isEventLocation".into(), json!(false));
    properties.insert("dataSemantics".into(), json!("Fails-to-deliver quantities are cumulative outstanding settlement balances, not new fails occurring on the reporting day."));
    properties.insert("timestampMeaning".into(), json!("Entity timestamps use the settlement date at 00:00 UTC; SEC files are published after the half-month reporting period closes."));
    properties
}

/// Parse an SEC CNS fails-to-deliver text file into aggregate and top-security settlement risk.
pub fn parse_sec_fails_to_deliver(
    bytes: &[u8],
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
) -> Vec<GeoEntity> {
    if limit == 0 {
        return vec![];
    }
    let mut reader = csv::ReaderBuilder::new()
        .delimiter(b'|')
        .has_headers(true)
        .flexible(true)
        .from_reader(bytes);
    let mut rows = Vec::new();
    for row in reader.records().map_while(Result::ok) {
        if row.len() < 6 {
            continue;
        }
        let date = row.get(0).unwrap_or("").trim();
        let symbol = row.get(2).unwrap_or("").trim();
        if date.len() != 8 || symbol.is_empty() {
            continue;
        }
        let Some(quantity) = row
            .get(3)
            .and_then(|value| value.trim().parse::<f64>().ok())
            .filter(|value| value.is_finite())
        else {
            continue;
        };
        let price = row
            .get(5)
            .and_then(|value| value.trim().parse::<f64>().ok())
            .filter(|value| value.is_finite())
            .unwrap_or(0.0);
        rows.push(FtdRow {
            date: date.to_owned(),
            cusip: row.get(1).unwrap_or("").trim().to_owned(),
            symbol: symbol.to_owned(),
            quantity,
            description: row.get(4).unwrap_or("").trim().to_owned(),
            price,
        });
    }
    let Some(latest_date) = rows.iter().map(|row| row.date.clone()).max() else {
        return vec![];
    };
    let previous_date = rows
        .iter()
        .filter(|row| row.date < latest_date)
        .map(|row| row.date.clone())
        .max();
    let mut latest_rows = rows
        .iter()
        .filter(|row| row.date == latest_date)
        .cloned()
        .collect::<Vec<_>>();
    latest_rows.sort_by(|left, right| {
        (right.quantity * right.price).total_cmp(&(left.quantity * left.price))
    });
    let previous_by_symbol = previous_date
        .as_ref()
        .map(|date| {
            rows.iter()
                .filter(|row| &row.date == date)
                .map(|row| (row.symbol.clone(), row.clone()))
                .collect::<HashMap<_, _>>()
        })
        .unwrap_or_default();
    let total_shares = latest_rows.iter().map(|row| row.quantity).sum::<f64>();
    let total_dollars = latest_rows
        .iter()
        .map(|row| row.quantity * row.price)
        .sum::<f64>();
    let previous_total_shares = previous_date.as_ref().map(|date| {
        rows.iter()
            .filter(|row| &row.date == date)
            .map(|row| row.quantity)
            .sum::<f64>()
    });
    let previous_total_dollars = previous_date.as_ref().map(|date| {
        rows.iter()
            .filter(|row| &row.date == date)
            .map(|row| row.quantity * row.price)
            .sum::<f64>()
    });
    let share_change_pct = previous_total_shares.and_then(|previous| {
        (previous != 0.0).then_some((total_shares - previous) / previous * 100.0)
    });
    let dollar_change_pct = previous_total_dollars.and_then(|previous| {
        (previous != 0.0).then_some((total_dollars - previous) / previous * 100.0)
    });
    let top10_dollars = latest_rows
        .iter()
        .take(10)
        .map(|row| row.quantity * row.price)
        .sum::<f64>();
    let top10_concentration = (total_dollars != 0.0).then_some(top10_dollars / total_dollars);
    let aggregate_state = if dollar_change_pct.is_some_and(|change| change >= 20.0) {
        "rising-settlement-fails"
    } else if dollar_change_pct.is_some_and(|change| change <= -20.0) {
        "clearing-settlement-fails"
    } else if top10_concentration.is_some_and(|concentration| concentration >= 0.35) {
        "concentrated-settlement-fails"
    } else {
        "normal-settlement-fails"
    };
    let time = timestamp(&latest_date);
    let mut entities = Vec::new();
    let mut aggregate = entity_with_context(
        "sec-fails-to-deliver-market".to_owned(),
        plugin_id,
        context,
        time,
        "SEC Market Fails-To-Deliver".to_owned(),
    );
    let mut properties = base_properties(context);
    properties.insert("settlementDate".into(), json!(latest_date));
    properties.insert("previousSettlementDate".into(), json!(previous_date));
    properties.insert("securityCount".into(), json!(latest_rows.len()));
    properties.insert("totalFailShares".into(), json!(total_shares));
    properties.insert("totalFailDollars".into(), json!(round2(total_dollars)));
    properties.insert("top10FailDollars".into(), json!(round2(top10_dollars)));
    properties.insert("top10Concentration".into(), json!(top10_concentration));
    properties.insert("shareChangePct".into(), json!(share_change_pct.map(round2)));
    properties.insert(
        "dollarChangePct".into(),
        json!(dollar_change_pct.map(round2)),
    );
    properties.insert(
        "largestFailSymbol".into(),
        json!(latest_rows.first().map(|row| row.symbol.clone())),
    );
    properties.insert("settlementState".into(), json!(aggregate_state));
    properties.insert("keyLevels".into(), json!([
        {"type":"total-fail-dollars","label":"Total dollar value of outstanding fails","value":round2(total_dollars),"unit":"USD"},
        {"type":"total-fail-shares","label":"Total outstanding failed shares","value":total_shares,"unit":"shares"},
        {"type":"top10-concentration","label":"Top-ten failure concentration","value":top10_concentration,"unit":"ratio"}
    ]));
    properties.insert("marketStructureAnalysis".into(), json!({
        "alias":"MSA",
        "scope":"official SEC NSCC cumulative fails-to-deliver settlement balances",
        "trendState":aggregate_state,
        "supportLevel":previous_total_dollars,
        "resistanceLevel":round2(total_dollars),
        "dollarChangePct":dollar_change_pct.map(round2),
        "interpretation":"Rising or concentrated cumulative fails can signal settlement stress, hard-to-borrow conditions, or short-squeeze fragility; falling balances indicate clearing rather than new daily fail flow."
    }));
    properties.insert(
        "correlationKeys".into(),
        json!([
            "equities",
            "settlement-risk",
            "short-selling",
            "market-microstructure"
        ]),
    );
    properties.insert(
        "relatedLayers".into(),
        json!([
            "earth.finra-short-sale-volume",
            "earth.sec-edgar-filings",
            "earth.cboe-options-statistics"
        ]),
    );
    aggregate.properties = properties;
    entities.push(aggregate);

    for row in latest_rows.into_iter().take(limit.saturating_sub(1)) {
        let dollars = row.quantity * row.price;
        let previous = previous_by_symbol.get(&row.symbol);
        let quantity_change_pct = previous.and_then(|previous| {
            (previous.quantity != 0.0)
                .then_some((row.quantity - previous.quantity) / previous.quantity * 100.0)
        });
        let dollar_share = (total_dollars != 0.0).then_some(dollars / total_dollars);
        let state = if dollars >= 50_000_000.0 {
            "severe-settlement-fails"
        } else if dollars >= 10_000_000.0 {
            "elevated-settlement-fails"
        } else if quantity_change_pct.is_some_and(|change| change >= 50.0) {
            "rising-security-fails"
        } else {
            "normal-security-fails"
        };
        let mut entity = entity_with_context(
            format!("sec-ftd-{}", slug(&row.symbol)),
            plugin_id,
            context,
            time,
            format!("SEC {} Fails-To-Deliver", row.symbol),
        );
        let mut properties = base_properties(context);
        properties.insert("settlementDate".into(), json!(latest_date));
        properties.insert("symbol".into(), json!(row.symbol));
        properties.insert("cusip".into(), json!(row.cusip));
        properties.insert("issuerDescription".into(), json!(row.description));
        properties.insert("failShares".into(), json!(row.quantity));
        properties.insert("referencePrice".into(), json!(row.price));
        properties.insert("failDollars".into(), json!(round2(dollars)));
        properties.insert("marketFailShare".into(), json!(dollar_share));
        properties.insert(
            "quantityChangePct".into(),
            json!(quantity_change_pct.map(round2)),
        );
        properties.insert("settlementState".into(), json!(state));
        properties.insert("keyLevels".into(), json!([
            {"type":"fail-shares","label":"Outstanding failed shares","value":row.quantity,"unit":"shares"},
            {"type":"fail-dollars","label":"Dollar value of outstanding fails","value":round2(dollars),"unit":"USD"},
            {"type":"reference-price","label":"SEC reference price","value":row.price,"unit":"USD"}
        ]));
        properties.insert("marketStructureAnalysis".into(), json!({
            "alias":"MSA",
            "scope":"security-level cumulative fails-to-deliver settlement balance",
            "trendState":state,
            "supportLevel":previous.map(|previous| previous.quantity * previous.price),
            "resistanceLevel":round2(dollars),
            "quantityChangePct":quantity_change_pct.map(round2),
            "interpretation":"Large or rapidly rising outstanding fails can indicate settlement fragility, borrow scarcity, or squeeze risk, but the SEC balance is cumulative rather than a new daily failure count."
        }));
        properties.insert(
            "correlationKeys".into(),
            json!([
                "equities",
                "settlement-risk",
                "short-selling",
                format!("ticker:{}", row.symbol.to_ascii_lowercase())
            ]),
        );
        properties.insert(
            "relatedLayers".into(),
            json!([
                format!("ticker:{}", row.symbol.to_ascii_lowercase()),
                "earth.finra-short-sale-volume",
                "earth.sec-edgar-filings"
            ]),
        );
        entity.properties = properties;
        entities.push(entity);
    }
    entities
}

#[cfg(test)]
mod tests {
    use super::*;

    fn context() -> SourceContext {
        SourceContext {
            latitude: 38.897,
            longitude: -77.036,
            anchor_label: "SEC".into(),
            theme: "settlement-risk".into(),
            asset_class: "equities".into(),
            keywords: vec![],
            related_layers: vec![],
        }
    }

    #[test]
    fn parses_latest_fails_and_cumulative_semantics() {
        let data = br#"SETTLEMENT DATE|CUSIP|SYMBOL|QUANTITY (FAILS)|DESCRIPTION|PRICE
20261029|1|ABC|1000|ALPHA|10.00
20261029|2|XYZ|2000|XYZ INC|20.00
20261030|1|ABC|2000|ALPHA|10.00
20261030|2|XYZ|1500000|XYZ INC|20.00
Trailer record count 4
"#;
        let entities = parse_sec_fails_to_deliver(data, "test.ftd", &context(), 3);
        assert_eq!(entities.len(), 3);
        assert_eq!(entities[0].properties["securityCount"], json!(2));
        assert_eq!(entities[0].properties["largestFailSymbol"], json!("XYZ"));
        let xyz = entities
            .iter()
            .find(|entity| entity.properties.get("symbol") == Some(&json!("XYZ")))
            .unwrap();
        assert_eq!(xyz.properties["failDollars"], json!(30000000.0));
        assert_eq!(
            xyz.properties["settlementState"],
            json!("elevated-settlement-fails")
        );
        assert!(xyz.properties["dataSemantics"]
            .as_str()
            .unwrap()
            .contains("cumulative"));
    }
}
