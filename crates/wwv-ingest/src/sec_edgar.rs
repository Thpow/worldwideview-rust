use crate::support::{as_string, parse_timestamp_str};
use crate::yahoo::{entity_with_context, shared_correlation_properties, SourceContext};
use chrono::{DateTime, NaiveDate, Utc};
use serde_json::{json, Value};
use wwv_core::GeoEntity;

fn row_value<'a>(row: &'a Value, key: &str, index: usize) -> Option<&'a Value> {
    row.get(key)
        .and_then(Value::as_array)
        .and_then(|values| values.get(index))
}

fn sec_timestamp(recent: &Value, index: usize) -> DateTime<Utc> {
    if let Some(value) = row_value(recent, "acceptanceDateTime", index).and_then(Value::as_str) {
        if let Ok(timestamp) = DateTime::parse_from_rfc3339(value) {
            return timestamp.with_timezone(&Utc);
        }
    }
    if let Some(value) = row_value(recent, "filingDate", index).and_then(Value::as_str) {
        if let Some(timestamp) = parse_timestamp_str(value) {
            return timestamp;
        }
        if let Ok(date) = NaiveDate::parse_from_str(value, "%Y-%m-%d") {
            if let Some(timestamp) = date.and_hms_opt(0, 0, 0) {
                return DateTime::from_naive_utc_and_offset(timestamp, Utc);
            }
        }
    }
    Utc::now()
}

fn filing_link(cik: u64, accession: &str, primary_document: Option<&str>) -> Option<String> {
    let document = primary_document?;
    Some(format!(
        "https://www.sec.gov/Archives/edgar/data/{}/{}/{}",
        cik,
        accession.replace('-', ""),
        document
    ))
}

pub fn parse_sec_company_filings(
    payload: &Value,
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
) -> Vec<GeoEntity> {
    let Some(recent) = payload
        .get("filings")
        .and_then(|filings| filings.get("recent"))
    else {
        return vec![];
    };
    let Some(accessions) = recent.get("accessionNumber").and_then(Value::as_array) else {
        return vec![];
    };
    let cik = payload
        .get("cik")
        .and_then(Value::as_u64)
        .unwrap_or_default();
    let company = as_string(payload.get("name")).unwrap_or_else(|| context.anchor_label.clone());
    let tickers = payload
        .get("tickers")
        .and_then(Value::as_array)
        .map(|values| {
            values
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let ticker = tickers.first().cloned().unwrap_or_else(|| company.clone());

    accessions
        .iter()
        .filter_map(Value::as_str)
        .take(limit)
        .enumerate()
        .map(|(index, accession)| {
            let form = row_value(recent, "form", index)
                .and_then(Value::as_str)
                .unwrap_or("filing");
            let primary_document = row_value(recent, "primaryDocument", index)
                .and_then(Value::as_str);
            let items = row_value(recent, "items", index)
                .and_then(Value::as_str)
                .unwrap_or_default();
            let report_date = row_value(recent, "reportDate", index)
                .and_then(Value::as_str)
                .unwrap_or_default();
            let filing_date = row_value(recent, "filingDate", index)
                .and_then(Value::as_str)
                .unwrap_or_default();
            let timestamp = sec_timestamp(recent, index);
            let label = format!("{ticker} {form} filing");
            let mut entity = entity_with_context(
                accession.replace('-', ""),
                plugin_id,
                context,
                timestamp,
                label,
            );
            let mut properties = shared_correlation_properties(context);
            properties.insert("company".into(), json!(company));
            properties.insert("ticker".into(), json!(ticker));
            properties.insert("tickers".into(), json!(tickers));
            properties.insert("secCik".into(), json!(cik));
            properties.insert("accessionNumber".into(), json!(accession));
            properties.insert("formType".into(), json!(form));
            properties.insert("filingDate".into(), json!(filing_date));
            properties.insert("reportDate".into(), json!(report_date));
            properties.insert("items".into(), json!(items));
            properties.insert("primaryDocument".into(), json!(primary_document));
            properties.insert(
                "link".into(),
                json!(filing_link(cik, accession, primary_document)),
            );
            properties.insert("newsCategory".into(), json!("sec-filing"));
            properties.insert("eventType".into(), json!(match form {
                "8-K" => "material-corporate-event",
                "10-Q" => "quarterly-results",
                "10-K" => "annual-results",
                "4" => "insider-transaction",
                "SC 13D" | "SC 13G" => "ownership-disclosure",
                _ => "corporate-disclosure",
            }));
            properties.insert(
                "correlationKeys".to_string(),
                json!([
                    format!("ticker:{ticker}"),
                    format!("sec-form:{form}"),
                    format!("theme:{}", context.theme),
                    format!("asset-class:{}", context.asset_class),
                ]),
            );
            properties.insert("isEventLocation".into(), json!(false));
            properties.insert("geographicMeaning".into(), json!(
                "Entities are anchored to the issuer headquarters/market anchor; filing events are corporate disclosures rather than physical incidents at that coordinate."
            ));
            entity.properties = properties;
            entity
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn context() -> SourceContext {
        SourceContext {
            latitude: 37.334,
            longitude: -122.009,
            anchor_label: "Apple headquarters".into(),
            theme: "equities".into(),
            asset_class: "single-stock".into(),
            keywords: vec!["AAPL".into()],
            related_layers: vec![],
        }
    }

    #[test]
    fn parses_recent_sec_filings() {
        let payload = json!({
            "cik": 320193,
            "name": "Apple Inc.",
            "tickers": ["AAPL"],
            "filings": {"recent": {
                "accessionNumber": ["0000320193-26-000001"],
                "filingDate": ["2026-11-20"],
                "acceptanceDateTime": ["2026-11-20T17:00:00.000Z"],
                "reportDate": ["2026-09-27"],
                "form": ["10-K"],
                "items": [""],
                "primaryDocument": ["aapl-20260927.htm"]
            }}
        });
        let entities = parse_sec_company_filings(&payload, "test.sec", &context(), 10);
        assert_eq!(entities.len(), 1);
        assert_eq!(entities[0].properties["formType"], json!("10-K"));
        assert_eq!(entities[0].properties["eventType"], json!("annual-results"));
        assert!(entities[0].properties["link"]
            .as_str()
            .unwrap()
            .contains("320193"));
        assert!(entities[0].properties["correlationKeys"]
            .as_array()
            .unwrap()
            .iter()
            .any(|key| key == "ticker:AAPL"));
    }
}
