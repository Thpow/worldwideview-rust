use crate::support::{as_string, parse_timestamp_str};
use crate::yahoo::{entity_with_context, shared_correlation_properties, SourceContext};
use chrono::{DateTime, NaiveDate, Utc};
use serde_json::{json, Value};
use wwv_core::GeoEntity;

fn date_value(raw: Option<String>) -> Option<DateTime<Utc>> {
    let raw = raw?;
    if let Ok(date) = NaiveDate::parse_from_str(&raw, "%Y%m%d") {
        return date
            .and_hms_opt(12, 0, 0)
            .map(|n| DateTime::from_naive_utc_and_offset(n, Utc));
    }
    parse_timestamp_str(&raw)
}
fn strings(value: Option<&Value>) -> Vec<String> {
    value
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}
fn first_string(value: Option<&Value>) -> Option<String> {
    value
        .and_then(Value::as_array)
        .and_then(|rows| rows.first())
        .and_then(Value::as_str)
        .map(str::to_owned)
}
fn insert_text(map: &mut serde_json::Map<String, Value>, row: &Value, key: &str, out: &str) {
    if let Some(value) = as_string(row.get(key)).filter(|v| !v.is_empty()) {
        map.insert(out.into(), json!(value));
    }
}
fn finish(
    mut entity: GeoEntity,
    context: &SourceContext,
    kind: &str,
    title: String,
    mut properties: serde_json::Map<String, Value>,
    decision: String,
    applicant: String,
    product: String,
) -> GeoEntity {
    properties.insert("newsCategory".into(), json!("official-regulatory-approval"));
    properties.insert(
        "publisher".into(),
        json!("US Food and Drug Administration openFDA"),
    );
    properties.insert("title".into(), json!(title));
    properties.insert("datasetKind".into(), json!(kind));
    properties.insert("geographicMeaning".into(),json!("United States regulatory anchor; applicant city/state/country fields describe firm geography where supplied because FDA approval records do not provide coordinates."));
    properties.insert("marketStructureAnalysis".into(),json!({"alias":"MSA","method":"openFDA regulatory-catalyst analysis using application/clearance/PMA decision status, applicant, product, review pathway, expedited-review flags, advisory committee and healthcare regulatory-risk correlations.","datasetKind":kind,"decision":decision,"applicant":applicant,"product":product}));
    if let Some(existing) = properties
        .get("correlationKeys")
        .and_then(Value::as_array)
        .cloned()
    {
        let mut keys = existing;
        keys.extend([
            json!("fda-regulatory-catalysts"),
            json!("healthcare-regulation"),
            json!(format!(
                "decision:{}",
                decision.to_ascii_lowercase().replace(' ', "-")
            )),
        ]);
        keys.sort_by(|a, b| a.as_str().cmp(&b.as_str()));
        keys.dedup();
        properties.insert("correlationKeys".into(), json!(keys));
    }
    entity.properties = properties;
    entity
}
pub fn parse_openfda_regulatory(
    payload: &Value,
    plugin_id: &str,
    context: &SourceContext,
    kind: &str,
    limit: usize,
) -> Vec<GeoEntity> {
    let Some(rows) = payload.get("results").and_then(Value::as_array) else {
        return vec![];
    };
    rows.iter()
        .take(limit)
        .filter_map(|row| {
            if kind == "drug-application" {
                let app = as_string(row.get("application_number"))?;
                let submissions = row.get("submissions").and_then(Value::as_array)?;
                let sub = submissions.iter().max_by_key(|s| {
                    as_string(s.get("submission_status_date")).unwrap_or_default()
                })?;
                let sponsor =
                    as_string(row.get("sponsor_name")).unwrap_or_else(|| "Unknown sponsor".into());
                let status =
                    as_string(sub.get("submission_status")).unwrap_or_else(|| "unknown".into());
                let date = as_string(sub.get("submission_status_date"));
                let timestamp = date_value(date.clone()).unwrap_or_else(Utc::now);
                let products = row
                    .get("products")
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default();
                let brand = products
                    .first()
                    .and_then(|p| as_string(p.get("brand_name")))
                    .or_else(|| first_string(row.get("openfda").and_then(|v| v.get("brand_name"))))
                    .unwrap_or_else(|| app.clone());
                let title = format!("FDA drug application {app}: {brand}");
                let id = format!(
                    "{app}-{}",
                    as_string(sub.get("submission_number")).unwrap_or_else(|| "latest".into())
                );
                let entity = entity_with_context(id, plugin_id, context, timestamp, title.clone());
                let mut p = shared_correlation_properties(context);
                p.insert("applicationNumber".into(), json!(app));
                p.insert("sponsorName".into(), json!(sponsor));
                p.insert("productName".into(), json!(brand));
                p.insert("submissionStatus".into(), json!(status));
                p.insert(
                    "submissionStatusDate".into(),
                    date.map(Value::from).unwrap_or(Value::Null),
                );
                p.insert(
                    "reviewPriority".into(),
                    as_string(sub.get("review_priority"))
                        .map(Value::from)
                        .unwrap_or(Value::Null),
                );
                p.insert(
                    "submissionClassCode".into(),
                    as_string(sub.get("submission_class_code"))
                        .map(Value::from)
                        .unwrap_or(Value::Null),
                );
                p.insert(
                    "submissionType".into(),
                    as_string(sub.get("submission_type"))
                        .map(Value::from)
                        .unwrap_or(Value::Null),
                );
                p.insert(
                    "brandNames".into(),
                    json!(strings(
                        row.get("openfda").and_then(|v| v.get("brand_name"))
                    )),
                );
                p.insert(
                    "genericNames".into(),
                    json!(strings(
                        row.get("openfda").and_then(|v| v.get("generic_name"))
                    )),
                );
                p.insert(
                    "manufacturerNames".into(),
                    json!(strings(
                        row.get("openfda").and_then(|v| v.get("manufacturer_name"))
                    )),
                );
                if let Some(prod) = products.first() {
                    insert_text(&mut p, prod, "dosage_form", "dosageForm");
                    insert_text(&mut p, prod, "route", "route");
                    insert_text(&mut p, prod, "marketing_status", "marketingStatus");
                    insert_text(&mut p, prod, "te_code", "therapeuticEquivalenceCode");
                }
                return Some(finish(
                    entity, context, kind, title, p, status, sponsor, brand,
                ));
            }
            let device = kind == "device-pma";
            let number = if device {
                as_string(row.get("pma_number"))?
            } else {
                as_string(row.get("k_number"))?
            };
            let applicant =
                as_string(row.get("applicant")).unwrap_or_else(|| "Unknown applicant".into());
            let product = if device {
                as_string(row.get("trade_name")).or_else(|| as_string(row.get("generic_name")))
            } else {
                as_string(row.get("device_name"))
            }
            .unwrap_or_else(|| number.clone());
            let decision = as_string(row.get("decision_description"))
                .or_else(|| as_string(row.get("decision_code")))
                .unwrap_or_else(|| "unknown".into());
            let date = as_string(row.get("decision_date"));
            let timestamp = date_value(date.clone()).unwrap_or_else(Utc::now);
            let pathway = if device { "PMA" } else { "510(k)" };
            let title = format!("FDA {pathway} {decision}: {product}");
            let suffix = if device {
                as_string(row.get("supplement_number")).unwrap_or_else(|| "original".into())
            } else {
                number.clone()
            };
            let entity = entity_with_context(
                format!("{number}-{suffix}"),
                plugin_id,
                context,
                timestamp,
                title.clone(),
            );
            let mut p = shared_correlation_properties(context);
            p.insert("applicant".into(), json!(applicant));
            p.insert("productName".into(), json!(product));
            p.insert("decisionDescription".into(), json!(decision));
            p.insert(
                "decisionDate".into(),
                date.map(Value::from).unwrap_or(Value::Null),
            );
            p.insert(
                "dateReceived".into(),
                as_string(row.get("date_received"))
                    .map(Value::from)
                    .unwrap_or(Value::Null),
            );
            p.insert(
                "decisionCode".into(),
                as_string(row.get("decision_code"))
                    .map(Value::from)
                    .unwrap_or(Value::Null),
            );
            p.insert(
                "productCode".into(),
                as_string(row.get("product_code"))
                    .map(Value::from)
                    .unwrap_or(Value::Null),
            );
            p.insert(
                "advisoryCommittee".into(),
                as_string(row.get("advisory_committee"))
                    .map(Value::from)
                    .unwrap_or(Value::Null),
            );
            p.insert(
                "advisoryCommitteeDescription".into(),
                as_string(row.get("advisory_committee_description"))
                    .map(Value::from)
                    .unwrap_or(Value::Null),
            );
            p.insert(
                "expeditedReviewFlag".into(),
                as_string(row.get("expedited_review_flag"))
                    .map(Value::from)
                    .unwrap_or(Value::Null),
            );
            insert_text(&mut p, row, "city", "city");
            insert_text(&mut p, row, "state", "state");
            insert_text(&mut p, row, "country_code", "countryCode");
            if device {
                p.insert("pmaNumber".into(), json!(number));
                insert_text(&mut p, row, "supplement_number", "supplementNumber");
                insert_text(&mut p, row, "supplement_type", "supplementType");
                insert_text(&mut p, row, "supplement_reason", "supplementReason");
                insert_text(&mut p, row, "generic_name", "genericName");
                insert_text(&mut p, row, "trade_name", "tradeName");
            } else {
                p.insert("kNumber".into(), json!(number));
                insert_text(&mut p, row, "clearance_type", "clearanceType");
                insert_text(&mut p, row, "device_name", "deviceName");
                insert_text(
                    &mut p,
                    row,
                    "review_advisory_committee",
                    "reviewAdvisoryCommittee",
                );
            }
            Some(finish(
                entity, context, kind, title, p, decision, applicant, product,
            ))
        })
        .collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    fn ctx() -> SourceContext {
        SourceContext {
            latitude: 38.9,
            longitude: -77.0,
            anchor_label: "US".into(),
            theme: "health".into(),
            asset_class: "healthcare".into(),
            keywords: vec![],
            related_layers: vec![],
        }
    }
    #[test]
    fn parses_device() {
        let p = json!({"results":[{"k_number":"K1","applicant":"A","device_name":"Device","decision_date":"2026-01-01","decision_code":"SESE"}]});
        assert_eq!(
            parse_openfda_regulatory(&p, "earth.test", &ctx(), "device-510k", 1).len(),
            1
        )
    }
}
