use crate::news_geo::infer_locations;
use crate::support::{as_f64, parse_timestamp_str};
use crate::yahoo::{entity_with_context, shared_correlation_properties, SourceContext};
use chrono::Utc;
use serde_json::{json, Value};
use wwv_core::GeoEntity;

fn text(value: Option<&Value>) -> Option<String> {
    value
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty() && *value != "null")
        .map(str::to_owned)
}

fn camel(key: &str) -> String {
    let mut output = String::new();
    let mut upper = false;
    for ch in key.chars() {
        if ch == '_' {
            upper = true;
        } else if upper {
            output.push(ch.to_ascii_uppercase());
            upper = false;
        } else {
            output.push(ch);
        }
    }
    output
}

fn numeric(row: &Value, key: &str) -> Option<f64> {
    as_f64(row.get(key))
}

fn insert_number(properties: &mut serde_json::Map<String, Value>, row: &Value, key: &str) {
    if let Some(value) = numeric(row, key) {
        properties.insert(camel(key), json!(value));
    }
}

fn insert_text(properties: &mut serde_json::Map<String, Value>, row: &Value, key: &str) {
    if let Some(value) = text(row.get(key)) {
        properties.insert(camel(key), json!(value));
    }
}

fn rounded_level(value: f64, step: f64) -> f64 {
    (value / step).round() * step
}

pub fn parse_treasury_fiscal(
    payload: &Value,
    plugin_id: &str,
    context: &SourceContext,
    dataset_kind: &str,
    limit: usize,
) -> Vec<GeoEntity> {
    let Some(rows) = payload.get("data").and_then(Value::as_array) else {
        return vec![];
    };
    rows.iter()
        .take(limit)
        .filter_map(|row| {
            let record_date = text(row.get("record_date"))
                .or_else(|| text(row.get("auction_date")))
                .or_else(|| text(row.get("effective_date")))?;
            let timestamp = parse_timestamp_str(&record_date).unwrap_or_else(Utc::now);
            let (identity, title) = match dataset_kind {
                "debt" => (
                    format!("debt-{record_date}"),
                    format!("US public debt outstanding — {record_date}"),
                ),
                "avg-rate" => (
                    format!("avg-rate-{}-{record_date}", text(row.get("security_desc"))?),
                    format!("{} average interest rate", text(row.get("security_desc"))?),
                ),
                "interest-expense" => (
                    format!("interest-{}-{record_date}", text(row.get("expense_type_desc"))?),
                    format!("{} interest expense", text(row.get("expense_type_desc"))?),
                ),
                "tga-balance" => (
                    format!("tga-balance-{}-{record_date}", text(row.get("account_type"))?),
                    format!("{} — {}", text(row.get("account_type"))?, record_date),
                ),
                "tga-flow" => (
                    format!("tga-flow-{}-{}-{record_date}", text(row.get("transaction_type"))?, text(row.get("transaction_catg"))?),
                    format!("{} — {}", text(row.get("transaction_type"))?, text(row.get("transaction_catg"))?),
                ),
                "fx" => (
                    format!("fx-{}-{record_date}", text(row.get("country_currency_desc"))?),
                    format!("{} Treasury exchange-rate reference", text(row.get("country_currency_desc"))?),
                ),
                "upcoming-auction" => (
                    format!("upcoming-auction-{}-{}", text(row.get("cusip"))?, text(row.get("auction_date")).unwrap_or_else(|| record_date.clone())),
                    format!("{} {} Treasury auction", text(row.get("security_term"))?, text(row.get("security_type"))?),
                ),
                "auction-result" => (
                    format!("auction-result-{}-{}", text(row.get("cusip"))?, text(row.get("auction_date")).unwrap_or_else(|| record_date.clone())),
                    format!("{} {} Treasury auction result", text(row.get("security_term"))?, text(row.get("security_type"))?),
                ),
                "dts-debt-transactions" => (
                    format!("{}|{}|{}|{}", text(row.get("transaction_type"))?, text(row.get("security_market"))?, text(row.get("security_type"))?, record_date),
                    format!("Treasury {} {}", text(row.get("transaction_type"))?, text(row.get("security_type"))?),
                ),
                "dts-cash-adjustments" => (
                    format!("{}|{}|{}|{}", text(row.get("transaction_type"))?, text(row.get("adj_type"))?, text(row.get("src_line_nbr"))?, record_date),
                    format!("Treasury cash adjustment {}", text(row.get("adj_type"))?),
                ),
                "dts-debt-limit" => (
                    format!("{}|{}|{}", text(row.get("debt_catg"))?, text(row.get("src_line_nbr"))?, record_date),
                    format!("Treasury debt-limit {}", text(row.get("debt_catg"))?),
                ),
                "dts-tax-transfers" => (
                    format!("{}|{}|{}", text(row.get("classification"))?, text(row.get("src_line_nbr"))?, record_date),
                    format!("Treasury tax transfer {}", text(row.get("classification"))?),
                ),
                "dts-tax-refunds" => (
                    format!("{}|{}|{}", text(row.get("tax_refund_type"))?, text(row.get("src_line_nbr"))?, record_date),
                    format!("Treasury tax refund {}", text(row.get("tax_refund_type"))?),
                ),
                "mspd-summary" => (
                    format!("{}|{}|{}", text(row.get("security_type_desc"))?, text(row.get("security_class_desc"))?, record_date),
                    format!("Treasury securities {} {}", text(row.get("security_type_desc"))?, text(row.get("security_class_desc"))?),
                ),
                "mspd-debt-limit" => (
                    format!("{}|{}|{}", text(row.get("debt_limit_desc"))?, text(row.get("src_line_nbr"))?, record_date),
                    format!("Treasury statutory debt-limit {}", text(row.get("debt_limit_desc"))?),
                ),
                "mspd-marketable" => (
                    format!("{}|{}|{}", text(row.get("security_class2_desc"))?, text(row.get("issue_date"))?, record_date),
                    format!("Treasury marketable security {}", text(row.get("security_class2_desc"))?),
                ),
                "mspd-nonmarketable" => (
                    format!("{}|{}|{}|{}", text(row.get("security_class1_desc"))?, text(row.get("security_class2_desc"))?, text(row.get("src_line_nbr"))?, record_date),
                    format!("Treasury nonmarketable security {}", text(row.get("security_class2_desc"))?),
                ),
                "mspd-strips" => (
                    format!("{}|{}", text(row.get("cusip"))?, record_date),
                    format!("Treasury stripped security {}", text(row.get("cusip"))?),
                ),
                "fed-debt-daily-activity" => (
                    format!("{}|{}|{}", text(row.get("type"))?, text(row.get("src_line_nbr"))?, record_date),
                    format!("Federal debt daily activity {}", text(row.get("type"))?),
                ),
                "fed-debt-daily-summary" => (
                    format!("summary|{}", record_date),
                    "Federal debt daily summary".into(),
                ),
                "mts-summary" | "mts-receipts" | "mts-outlays" | "mts-financing" | "mts-agency-investments" => (
                    format!("{}|{}|{}", text(row.get("classification_id"))?, text(row.get("src_line_nbr"))?, record_date),
                    format!("Monthly Treasury {}", text(row.get("classification_desc"))?),
                ),
                "receipts-department" => (
                    format!("{}|{}", text(row.get("receipt_line_item_nm"))?, record_date),
                    format!("Treasury receipt {}", text(row.get("receipt_line_item_nm"))?),
                ),
                "historical-debt" => (
                    format!("historical-debt|{}", record_date),
                    "US historical federal debt outstanding".into(),
                ),
                _ => return None,
            };

            let mut entity = entity_with_context(identity, plugin_id, context, timestamp, title.clone());
            let mut properties = shared_correlation_properties(context);
            properties.insert("title".into(), json!(title));
            properties.insert("publisher".into(), json!("US Treasury Fiscal Data"));
            properties.insert("newsCategory".into(), json!("fiscal-market-data"));
            properties.insert("datasetKind".into(), json!(dataset_kind));
            properties.insert("recordDate".into(), json!(record_date));

            for key in [
                "debt_held_public_amt", "intragov_hold_amt", "tot_pub_debt_out_amt",
                "debt_held_public_mil_amt", "intragov_hold_mil_amt", "total_mil_amt",
                "adj_today_amt", "adj_mtd_amt", "adj_fytd_amt", "today_amt", "mtd_amt", "fytd_amt",
                "tax_refund_today_amt", "tax_refund_mtd_amt", "tax_refund_fytd_amt",
                "issued_amt", "inflation_adj_amt", "redeemed_amt", "outstanding_amt",
                "prior_month_outstanding_amt", "current_month_issued_amt", "current_month_redeemed_amt", "current_month_outstanding_amt",
                "portion_unstripped_amt", "portion_stripped_amt", "reconstituted_amt",
                "public_prin_borrowings_amt", "public_prin_repayments_amt", "public_interest_accrued_amt", "public_interest_paid_amt",
                "public_net_unamortized_amt", "public_net_amortization_amt", "intragov_prin_net_increase_amt",
                "intragov_interest_accrued_amt", "intragov_interest_paid_amt", "intragov_net_unamortized_amt", "intragov_net_amortization_amt",
                "public_principal_mil_amt", "public_accr_int_pay_mil_amt", "public_net_unamortized_mil_amt",
                "intragov_principal_mil_amt", "intragov_accr_int_pay_mil_amt", "intragov_net_unamort_mil_amt",
                "current_month_gross_rcpt_amt", "current_month_gross_outly_amt", "current_month_dfct_sur_amt",
                "current_month_net_txn_amt", "fytd_net_txn_amt", "prior_fytd_net_txn_amt",
                "begin_year_acct_bal_amt", "begin_month_acct_bal_amt", "close_month_acct_bal_amt",
                "receipt_amt", "debt_outstanding_amt",
                "avg_interest_rate_amt", "month_expense_amt", "fytd_expense_amt",
                "close_today_bal", "open_today_bal", "open_month_bal", "open_fiscal_year_bal",
                "transaction_today_amt", "transaction_mtd_amt", "transaction_fytd_amt",
                "exchange_rate", "offering_amt", "total_tendered", "total_accepted",
                "bid_to_cover_ratio", "high_yield", "high_investment_rate", "high_discnt_rate",
                "avg_med_yield", "avg_med_investment_rate", "avg_med_discnt_rate",
                "price_per100", "high_price", "int_rate", "allocation_pctage",
                "direct_bidder_accepted", "indirect_bidder_accepted", "primary_dealer_accepted",
                "comp_tendered", "comp_accepted", "noncomp_accepted", "currently_outstanding",
            ] {
                insert_number(&mut properties, row, key);
            }
            for key in [
                "security_type_desc", "security_desc", "expense_catg_desc", "expense_group_desc",
                "security_class_desc", "security_class1_desc", "security_class2_desc", "security_class3_desc",
                "debt_limit_desc", "debt_limit_class1_desc", "debt_limit_class2_desc", "type",
                "adj_type", "debt_catg", "classification", "classification_id", "classification_desc",
                "tax_refund_type", "receipt_line_item_nm", "series_cd", "interest_rate_pct", "yield_pct",
                "expense_type_desc", "account_type", "transaction_type", "transaction_catg",
                "transaction_catg_desc", "country", "currency", "country_currency_desc",
                "effective_date", "security_type", "security_term", "cusip", "auction_date",
                "issue_date", "maturity_date", "announcemt_date", "reopening", "auction_format",
                "inflation_index_security", "series",
            ] {
                insert_text(&mut properties, row, key);
            }

            if dataset_kind == "fx" {
                if let Some(country) = text(row.get("country")) {
                    let locations = infer_locations(&country);
                    if let Some(location) = locations.first() {
                        entity.latitude = location.latitude;
                        entity.longitude = location.longitude;
                        properties.insert("locationName".into(), json!(location.name));
                        properties.insert("locationCountry".into(), json!(location.country));
                        properties.insert("locationCountryCode".into(), json!(location.country_code));
                        properties.insert("locationConfidence".into(), json!(location.confidence));
                        properties.insert("locationMatchedTerm".into(), json!(location.matched_term));
                        if let Some(keys) = properties.get("correlationKeys").and_then(Value::as_array).cloned() {
                            let mut keys = keys;
                            keys.push(json!(format!("place:{}", location.country_code)));
                            keys.push(json!(format!("place-name:{}", location.name)));
                            properties.insert("correlationKeys".into(), json!(keys));
                        }
                    }
                }
            }

            let primary_value = match dataset_kind {
                "debt" => numeric(row, "tot_pub_debt_out_amt"),
                "avg-rate" => numeric(row, "avg_interest_rate_amt"),
                "interest-expense" => numeric(row, "month_expense_amt"),
                "tga-balance" => numeric(row, "open_today_bal").or_else(|| numeric(row, "close_today_bal")),
                "tga-flow" => numeric(row, "transaction_today_amt"),
                "fx" => numeric(row, "exchange_rate"),
                "dts-debt-transactions" => numeric(row, "transaction_today_amt"),
                "dts-cash-adjustments" => numeric(row, "adj_today_amt"),
                "dts-debt-limit" => numeric(row, "close_today_bal"),
                "dts-tax-transfers" => numeric(row, "today_amt"),
                "dts-tax-refunds" => numeric(row, "tax_refund_today_amt"),
                "mspd-summary" => numeric(row, "total_mil_amt"),
                "mspd-debt-limit" => numeric(row, "total_mil_amt"),
                "mspd-marketable" => numeric(row, "outstanding_amt"),
                "mspd-nonmarketable" => numeric(row, "current_month_outstanding_amt"),
                "mspd-strips" => numeric(row, "outstanding_amt"),
                "fed-debt-daily-activity" => numeric(row, "public_prin_borrowings_amt"),
                "fed-debt-daily-summary" => numeric(row, "public_principal_mil_amt"),
                "mts-summary" => numeric(row, "current_month_dfct_sur_amt"),
                "mts-receipts" => numeric(row, "current_month_gross_rcpt_amt"),
                "mts-outlays" => numeric(row, "current_month_gross_outly_amt"),
                "mts-financing" | "mts-agency-investments" => numeric(row, "current_month_net_txn_amt"),
                "receipts-department" => numeric(row, "receipt_amt"),
                "historical-debt" => numeric(row, "debt_outstanding_amt"),
                "upcoming-auction" => numeric(row, "offering_amt"),
                "auction-result" => numeric(row, "high_yield")
                    .or_else(|| numeric(row, "high_investment_rate"))
                    .or_else(|| numeric(row, "bid_to_cover_ratio")),
                _ => None,
            };
            if let Some(value) = primary_value {
                properties.insert("primaryValue".into(), json!(value));
                let (unit, step) = match dataset_kind {
                    "debt" => ("USD", 1_000_000_000_000.0),
                    "avg-rate" | "auction-result" => ("percent-or-ratio", 0.25),
                    "interest-expense" => ("USD", 10_000_000_000.0),
                    "tga-balance" | "tga-flow" | "dts-debt-transactions" | "dts-cash-adjustments" | "dts-debt-limit" | "dts-tax-transfers" | "dts-tax-refunds" => ("USD-millions", 100_000.0),
                    "mspd-summary" | "mspd-debt-limit" | "fed-debt-daily-summary" => ("USD-millions", 100_000.0),
                    "fx" => ("local-currency-per-USD", (value.abs() / 100.0).max(0.01)),
                    _ => ("USD", 1_000_000_000.0),
                };
                properties.insert("primaryUnit".into(), json!(unit));
                properties.insert("keyLevels".into(), json!([
                    {"name":"observed fiscal/market level","price":value,"type":"observed-value"},
                    {"name":"nearest lower reference level","price":rounded_level(value,step)-step,"type":"reference-support"},
                    {"name":"nearest reference level","price":rounded_level(value,step),"type":"reference-pivot"},
                    {"name":"nearest upper reference level","price":rounded_level(value,step)+step,"type":"reference-resistance"}
                ]));
                properties.insert("marketStructureAnalysis".into(), json!({
                    "alias":"MSA",
                    "method":"Latest official Treasury observation compared with rounded fiscal/market reference levels, financing size, rate/yield, balance, turnover, or exchange-rate context.",
                    "primaryValue":value,
                    "primaryUnit":unit,
                    "datasetKind":dataset_kind
                }));
            }

            properties.insert("isEventLocation".into(), json!(dataset_kind == "fx"));
            properties.insert("geographicMeaning".into(), json!(if dataset_kind == "fx" {
                "Coordinates represent the country whose currency is referenced by the Treasury exchange-rate table."
            } else {
                "Coordinates represent the Washington DC Treasury/fiscal-policy center publishing the data."
            }));
            if let Some(keys) = properties.get("correlationKeys").and_then(Value::as_array).cloned() {
                let mut keys = keys;
                keys.push(json!("us-treasury"));
                keys.push(json!("fiscal-data"));
                if matches!(dataset_kind, "upcoming-auction" | "auction-result" | "avg-rate" | "debt" | "interest-expense") {
                    keys.push(json!("interest-rates"));
                }
                properties.insert("correlationKeys".into(), json!(keys));
            }
            entity.properties = properties;
            Some(entity)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::yahoo::SourceContext;

    #[test]
    fn parses_debt_row() {
        let payload = json!({"data":[{"record_date":"2026-11-25","tot_pub_debt_out_amt":"40770711005867.60","debt_held_public_amt":"32954740552044.49"}]});
        let context = SourceContext {
            latitude: 38.9,
            longitude: -77.0,
            anchor_label: "Washington DC".into(),
            theme: "fiscal".into(),
            asset_class: "rates".into(),
            keywords: vec![],
            related_layers: vec![],
        };
        let rows = parse_treasury_fiscal(&payload, "earth.test", &context, "debt", 10);
        assert_eq!(rows.len(), 1);
        assert!(rows[0].properties.get("keyLevels").is_some());
    }
}
