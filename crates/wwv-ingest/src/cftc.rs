use crate::external::extract_archive_bytes;
use crate::yahoo::{entity_with_context, shared_correlation_properties, SourceContext};
use chrono::{NaiveDate, Utc};
use serde_json::{json, Map, Value};
use wwv_core::GeoEntity;

fn number(row: &csv::StringRecord, index: usize) -> Option<f64> {
    row.get(index)
        .and_then(|value| value.trim().parse::<f64>().ok())
        .filter(|value| value.is_finite())
}

fn text(row: &csv::StringRecord, index: usize) -> Option<String> {
    row.get(index)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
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
        .split('-')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

fn filters(metadata: Option<&Map<String, Value>>) -> Vec<String> {
    metadata
        .and_then(|metadata| metadata.get("marketFilters"))
        .and_then(Value::as_array)
        .map(|values| {
            values
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_ascii_lowercase)
                .collect()
        })
        .unwrap_or_default()
}

fn report_date(row: &csv::StringRecord) -> chrono::DateTime<Utc> {
    text(row, 2)
        .and_then(|value| NaiveDate::parse_from_str(&value, "%Y-%m-%d").ok())
        .and_then(|date| date.and_hms_opt(0, 0, 0))
        .map(|time| chrono::DateTime::<Utc>::from_naive_utc_and_offset(time, Utc))
        .unwrap_or_else(Utc::now)
}

fn insert_position(
    properties: &mut Map<String, Value>,
    group: &str,
    long: Option<f64>,
    short: Option<f64>,
) {
    if let Some(value) = long {
        properties.insert(format!("{group}Long"), json!(value));
    }
    if let Some(value) = short {
        properties.insert(format!("{group}Short"), json!(value));
    }
    if let (Some(long), Some(short)) = (long, short) {
        properties.insert(format!("{group}Net"), json!(long - short));
    }
}

/// Parse the weekly CFTC commitments-of-traders text files.
///
/// The public files have no header row. The disaggregated futures layout places
/// producer/swap/managed-money positions at stable indexes 8-15; the financial
/// futures layout places dealer/asset-manager/leveraged-fund positions at 8-13.
pub fn parse_cftc_cot(
    archive_bytes: &[u8],
    plugin_id: &str,
    context: &SourceContext,
    metadata: Option<&Map<String, Value>>,
    report_type: &str,
    limit: usize,
) -> Vec<GeoEntity> {
    let bytes = extract_archive_bytes(archive_bytes, &[".txt", ".csv"], "CFTC")
        .unwrap_or_else(|_| archive_bytes.to_vec());
    let text_payload = String::from_utf8_lossy(&bytes);
    let mut reader = csv::ReaderBuilder::new()
        .has_headers(false)
        .flexible(true)
        .from_reader(text_payload.as_bytes());
    let filters = filters(metadata);
    let mut latest_rows = std::collections::HashMap::<String, csv::StringRecord>::new();
    for row in reader.records().flatten() {
        if row
            .get(0)
            .is_some_and(|value| value.contains("Market_and_Exchange"))
        {
            continue;
        }
        if let Some(market) = text(&row, 0) {
            latest_rows.entry(market).or_insert(row);
        }
    }
    let mut rows = latest_rows.into_values().collect::<Vec<_>>();
    rows.sort_by_key(report_date);
    rows.reverse();
    let mut entities = Vec::new();
    for row in rows {
        if entities.len() >= limit {
            break;
        }
        let Some(market) = text(&row, 0) else {
            continue;
        };
        let market_lower = market.to_ascii_lowercase();
        if !filters.is_empty() && !filters.iter().any(|filter| market_lower.contains(filter)) {
            continue;
        }
        let open_interest = number(&row, 7);
        let mut properties = shared_correlation_properties(context);
        properties.insert("newsCategory".into(), json!("futures-positioning"));
        properties.insert("reportType".into(), json!(report_type));
        properties.insert("positioningBasis".into(), json!("futures-only"));
        // Consumers must not treat micro contracts as the main market: micro
        // positioning can invert the signal. Flag them explicitly because the
        // substring market filters intentionally match both.
        properties.insert(
            "isMicroContract".into(),
            json!(market_lower.contains("micro")),
        );
        properties.insert("marketName".into(), json!(market.clone()));
        properties.insert("reportDate".into(), json!(report_date(&row).to_rfc3339()));
        if let Some(value) = open_interest {
            properties.insert("openInterest".into(), json!(value));
        }
        if report_type == "financial-futures" {
            insert_position(&mut properties, "dealer", number(&row, 8), number(&row, 9));
            insert_position(
                &mut properties,
                "assetManager",
                number(&row, 11),
                number(&row, 12),
            );
            insert_position(
                &mut properties,
                "leveragedFunds",
                number(&row, 14),
                number(&row, 15),
            );
        } else {
            insert_position(
                &mut properties,
                "producerMerchant",
                number(&row, 8),
                number(&row, 9),
            );
            insert_position(
                &mut properties,
                "swapDealer",
                number(&row, 10),
                number(&row, 11),
            );
            insert_position(
                &mut properties,
                "managedMoney",
                number(&row, 13),
                number(&row, 14),
            );
        }
        let primary_net = if report_type == "financial-futures" {
            number(&row, 14).zip(number(&row, 15)).map(|(l, s)| l - s)
        } else {
            number(&row, 13).zip(number(&row, 14)).map(|(l, s)| l - s)
        };
        if let (Some(net), Some(oi)) = (primary_net, open_interest.filter(|value| *value != 0.0)) {
            properties.insert("primarySpeculativeNet".into(), json!(net));
            properties.insert("primarySpeculativeNetPctOi".into(), json!(net / oi * 100.0));
            properties.insert(
                "positioningBias".into(),
                json!(if net > 0.0 {
                    "net-long"
                } else if net < 0.0 {
                    "net-short"
                } else {
                    "neutral"
                }),
            );
        }
        if let Some(keys) = properties
            .get("correlationKeys")
            .and_then(Value::as_array)
            .cloned()
        {
            let mut keys = keys;
            keys.push(json!(format!("market:{}", slug(&market))));
            keys.push(json!("positioning:futures"));
            properties.insert("correlationKeys".into(), json!(keys));
        }
        let code = text(&row, 3).unwrap_or_else(|| slug(&market));
        let mut entity = entity_with_context(
            code,
            plugin_id,
            context,
            report_date(&row),
            format!("{market} CFTC positioning"),
        );
        entity.properties = properties;
        entities.push(entity);
    }
    entities
}

fn json_number(row: &Value, key: &str) -> Option<f64> {
    row.get(key).and_then(|value| {
        value
            .as_f64()
            .or_else(|| value.as_str()?.trim().parse::<f64>().ok())
    })
}

fn json_text<'a>(row: &'a Value, key: &str) -> Option<&'a str> {
    row.get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|v| !v.is_empty())
}

fn parse_json_timestamp(value: Option<&str>) -> chrono::DateTime<Utc> {
    value
        .and_then(|value| {
            chrono::DateTime::parse_from_rfc3339(value)
                .map(|parsed| parsed.with_timezone(&Utc))
                .ok()
                .or_else(|| {
                    chrono::NaiveDateTime::parse_from_str(value, "%Y-%m-%dT%H:%M:%S%.f")
                        .ok()
                        .map(|parsed| {
                            chrono::DateTime::<Utc>::from_naive_utc_and_offset(parsed, Utc)
                        })
                })
        })
        .unwrap_or_else(Utc::now)
}

/// Parse CFTC Public Reporting Socrata rows for disaggregated or financial futures.
pub fn parse_cftc_socrata(
    payload: &Value,
    plugin_id: &str,
    context: &SourceContext,
    metadata: Option<&Map<String, Value>>,
    report_type: &str,
    limit: usize,
) -> Vec<GeoEntity> {
    let Some(rows) = payload.as_array() else {
        return vec![];
    };
    let filters = filters(metadata);
    let desired_basis = metadata
        .and_then(|metadata| metadata.get("positioningBasis"))
        .and_then(Value::as_str)
        .unwrap_or("futures-only");
    let mut latest = std::collections::HashMap::<String, &Value>::new();
    for row in rows {
        let Some(market) = json_text(row, "market_and_exchange_names") else {
            continue;
        };
        if let Some(basis) = json_text(row, "futonly_or_combined") {
            let matches_basis = if desired_basis == "futures-plus-options" {
                basis.eq_ignore_ascii_case("Combined")
            } else {
                basis.eq_ignore_ascii_case("FutOnly")
            };
            if !matches_basis {
                continue;
            }
        }
        let market_lower = market.to_ascii_lowercase();
        if !filters.is_empty() && !filters.iter().any(|filter| market_lower.contains(filter)) {
            continue;
        }
        latest.entry(market.to_owned()).or_insert(row);
    }
    let mut markets = latest.into_iter().collect::<Vec<_>>();
    markets.sort_by_key(|(_, row)| {
        json_text(row, "report_date_as_yyyy_mm_dd")
            .map(str::to_owned)
            .unwrap_or_default()
    });
    markets.reverse();
    let mut entities = Vec::new();
    for (market, row) in markets.into_iter().take(limit) {
        let timestamp = parse_json_timestamp(json_text(row, "report_date_as_yyyy_mm_dd"));
        let open_interest = json_number(row, "open_interest_all");
        let mut properties = shared_correlation_properties(context);
        properties.insert("newsCategory".into(), json!("futures-positioning"));
        properties.insert("reportType".into(), json!(report_type));
        properties.insert("positioningBasis".into(), json!(desired_basis));
        // Consumers must not treat micro contracts as the main market: micro
        // positioning can invert the signal. Flag them explicitly because the
        // substring market filters intentionally match both.
        properties.insert(
            "isMicroContract".into(),
            json!(market.to_ascii_lowercase().contains("micro")),
        );
        properties.insert("marketName".into(), json!(market.clone()));
        properties.insert("reportDate".into(), json!(timestamp.to_rfc3339()));
        if let Some(value) = open_interest {
            properties.insert("openInterest".into(), json!(value));
        }
        let groups: &[(&str, &str, &str)] = if report_type == "financial-futures" {
            &[
                (
                    "dealer",
                    "dealer_positions_long_all",
                    "dealer_positions_short_all",
                ),
                (
                    "assetManager",
                    "asset_mgr_positions_long",
                    "asset_mgr_positions_short",
                ),
                (
                    "leveragedFunds",
                    "lev_money_positions_long",
                    "lev_money_positions_short",
                ),
            ]
        } else {
            &[
                (
                    "producerMerchant",
                    "prod_merc_positions_long",
                    "prod_merc_positions_short",
                ),
                (
                    "swapDealer",
                    "swap_positions_long_all",
                    "swap__positions_short_all",
                ),
                (
                    "managedMoney",
                    "m_money_positions_long_all",
                    "m_money_positions_short_all",
                ),
            ]
        };
        for (group, long_key, short_key) in groups {
            insert_position(
                &mut properties,
                group,
                json_number(row, long_key),
                json_number(row, short_key),
            );
        }
        let primary = if report_type == "financial-futures" {
            "leveragedFundsNet"
        } else {
            "managedMoneyNet"
        };
        if let (Some(net), Some(oi)) = (
            properties.get(primary).and_then(Value::as_f64),
            open_interest.filter(|v| *v != 0.0),
        ) {
            properties.insert("primarySpeculativeNet".into(), json!(net));
            properties.insert("primarySpeculativeNetPctOi".into(), json!(net / oi * 100.0));
            properties.insert(
                "positioningBias".into(),
                json!(if net > 0.0 {
                    "net-long"
                } else if net < 0.0 {
                    "net-short"
                } else {
                    "neutral"
                }),
            );
        }
        if let Some(keys) = properties
            .get("correlationKeys")
            .and_then(Value::as_array)
            .cloned()
        {
            let mut keys = keys;
            keys.push(json!(format!("market:{}", slug(&market))));
            keys.push(json!(format!("positioning:{desired_basis}")));
            properties.insert("correlationKeys".into(), json!(keys));
        }
        let code = json_text(row, "cftc_contract_market_code").unwrap_or(market.as_str());
        let mut entity = entity_with_context(
            slug(code),
            plugin_id,
            context,
            timestamp,
            format!("{market} CFTC positioning"),
        );
        entity.properties = properties;
        entities.push(entity);
    }
    entities
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_disaggregated_rows() {
        let context = SourceContext {
            latitude: 41.88,
            longitude: -87.63,
            anchor_label: "Chicago".into(),
            theme: "agriculture".into(),
            asset_class: "commodity".into(),
            keywords: vec!["wheat".into()],
            related_layers: vec![],
        };
        let mut fields = vec![""; 20];
        fields[0] = "WHEAT-SRW - CHICAGO BOARD OF TRADE";
        fields[2] = "2026-11-17";
        fields[3] = "001602";
        fields[7] = "100";
        fields[13] = "30";
        fields[14] = "10";
        let row = fields
            .iter()
            .map(|value| format!("\"{value}\""))
            .collect::<Vec<_>>()
            .join(",");
        let entities = parse_cftc_cot(
            row.as_bytes(),
            "test.cot",
            &context,
            None,
            "disaggregated-futures",
            10,
        );
        assert_eq!(entities.len(), 1);
        assert_eq!(entities[0].properties["managedMoneyNet"], json!(20.0));
        assert_eq!(entities[0].properties["positioningBias"], json!("net-long"));
    }

    #[test]
    fn socrata_rows_exclude_combined_options_positions() {
        let context = SourceContext {
            latitude: 41.88,
            longitude: -87.63,
            anchor_label: "Chicago".into(),
            theme: "rates".into(),
            asset_class: "rates".into(),
            keywords: vec!["Treasuries".into()],
            related_layers: vec![],
        };
        let payload = json!([
            {
                "market_and_exchange_names": "UST 10Y NOTE - CHICAGO BOARD OF TRADE",
                "report_date_as_yyyy_mm_dd": "2026-11-17T00:00:00.000",
                "futonly_or_combined": "Combined",
                "open_interest_all": "200"
            },
            {
                "market_and_exchange_names": "UST 10Y NOTE - CHICAGO BOARD OF TRADE",
                "report_date_as_yyyy_mm_dd": "2026-11-17T00:00:00.000",
                "futonly_or_combined": "FutOnly",
                "open_interest_all": "100"
            }
        ]);
        let entities = parse_cftc_socrata(
            &payload,
            "test.cot",
            &context,
            None,
            "financial-futures",
            10,
        );
        assert_eq!(entities.len(), 1);
        assert_eq!(entities[0].properties["openInterest"], json!(100.0));
        assert_eq!(
            entities[0].properties["positioningBasis"],
            json!("futures-only")
        );
    }

    #[test]
    fn socrata_rows_can_select_combined_options_positioning() {
        let context = SourceContext {
            latitude: 41.88,
            longitude: -87.63,
            anchor_label: "Chicago".into(),
            theme: "rates".into(),
            asset_class: "rates".into(),
            keywords: vec!["Treasuries".into()],
            related_layers: vec![],
        };
        let metadata_value = json!({"positioningBasis": "futures-plus-options"});
        let metadata = metadata_value.as_object().unwrap();
        let payload = json!([
            {
                "market_and_exchange_names": "UST 10Y NOTE - CHICAGO BOARD OF TRADE",
                "report_date_as_yyyy_mm_dd": "2026-11-17T00:00:00.000",
                "futonly_or_combined": "Combined",
                "open_interest_all": "200"
            },
            {
                "market_and_exchange_names": "UST 10Y NOTE - CHICAGO BOARD OF TRADE",
                "report_date_as_yyyy_mm_dd": "2026-11-17T00:00:00.000",
                "futonly_or_combined": "FutOnly",
                "open_interest_all": "100"
            }
        ]);
        let entities = parse_cftc_socrata(
            &payload,
            "test.cot",
            &context,
            Some(metadata),
            "financial-futures",
            10,
        );
        assert_eq!(entities.len(), 1);
        assert_eq!(entities[0].properties["openInterest"], json!(200.0));
        assert_eq!(
            entities[0].properties["positioningBasis"],
            json!("futures-plus-options")
        );
    }
}
