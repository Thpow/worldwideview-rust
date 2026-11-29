use crate::support::{as_string, parse_timestamp_str};
use crate::yahoo::{entity_with_context, shared_correlation_properties, SourceContext};
use chrono::{DateTime, NaiveDate, Utc};
use serde_json::{json, Value};
use wwv_core::GeoEntity;

fn fda_date(raw: Option<String>) -> Option<DateTime<Utc>> {
    let raw = raw?;
    if let Ok(date) = NaiveDate::parse_from_str(&raw, "%Y%m%d") {
        return date
            .and_hms_opt(12, 0, 0)
            .map(|n| DateTime::from_naive_utc_and_offset(n, Utc));
    }
    parse_timestamp_str(&raw)
}

pub fn parse_openfda_enforcement(
    payload: &Value,
    plugin_id: &str,
    context: &SourceContext,
    product_kind: &str,
    limit: usize,
) -> Vec<GeoEntity> {
    let Some(rows) = payload.get("results").and_then(Value::as_array) else {
        return vec![];
    };
    rows.iter().take(limit).filter_map(|row| {
        let recall_number = as_string(row.get("recall_number"))
            .or_else(|| as_string(row.get("event_id")))?;
        let firm = as_string(row.get("recalling_firm")).unwrap_or_else(|| "Unknown firm".into());
        let classification = as_string(row.get("classification")).unwrap_or_else(|| "Unclassified".into());
        let status = as_string(row.get("status")).unwrap_or_else(|| "Unknown".into());
        let product = as_string(row.get("product_description")).unwrap_or_else(|| product_kind.into());
        let reason = as_string(row.get("reason_for_recall"));
        let timestamp = fda_date(as_string(row.get("report_date")))
            .or_else(|| fda_date(as_string(row.get("center_classification_date"))))
            .unwrap_or_else(Utc::now);
        let label = format!("FDA {product_kind} recall {classification}: {firm}");
        let mut entity = entity_with_context(recall_number.clone(), plugin_id, context, timestamp, label);
        let severity = match classification.as_str() {
            "Class I" => "severe health risk / highest recall priority",
            "Class II" => "moderate or temporary health risk",
            "Class III" => "low health risk / regulatory compliance",
            _ => "unclassified recall risk",
        };
        let mut properties = shared_correlation_properties(context);
        properties.insert("newsCategory".into(), json!("official-product-recall"));
        properties.insert("newsItemKey".into(), json!(recall_number));
        properties.insert("publisher".into(), json!("US Food and Drug Administration openFDA"));
        properties.insert("title".into(), json!(format!("{classification} {product_kind} recall by {firm}")));
        properties.insert("recallNumber".into(), json!(recall_number));
        properties.insert("eventId".into(), as_string(row.get("event_id")).map(Value::from).unwrap_or(Value::Null));
        properties.insert("classification".into(), json!(classification));
        properties.insert("severityAssessment".into(), json!(severity));
        properties.insert("status".into(), json!(status));
        properties.insert("productKind".into(), json!(product_kind));
        properties.insert("productType".into(), as_string(row.get("product_type")).map(Value::from).unwrap_or(Value::Null));
        properties.insert("recallingFirm".into(), json!(firm));
        properties.insert("productDescription".into(), json!(product));
        properties.insert("reasonForRecall".into(), reason.map(Value::from).unwrap_or(Value::Null));
        properties.insert("distributionPattern".into(), as_string(row.get("distribution_pattern")).map(Value::from).unwrap_or(Value::Null));
        properties.insert("voluntaryMandated".into(), as_string(row.get("voluntary_mandated")).map(Value::from).unwrap_or(Value::Null));
        properties.insert("city".into(), as_string(row.get("city")).map(Value::from).unwrap_or(Value::Null));
        properties.insert("state".into(), as_string(row.get("state")).map(Value::from).unwrap_or(Value::Null));
        properties.insert("country".into(), as_string(row.get("country")).map(Value::from).unwrap_or(Value::Null));
        properties.insert("postalCode".into(), as_string(row.get("postal_code")).map(Value::from).unwrap_or(Value::Null));
        properties.insert("productQuantity".into(), as_string(row.get("product_quantity")).map(Value::from).unwrap_or(Value::Null));
        properties.insert("codeInfo".into(), as_string(row.get("code_info")).map(Value::from).unwrap_or(Value::Null));
        properties.insert("recallInitiationDate".into(), as_string(row.get("recall_initiation_date")).map(Value::from).unwrap_or(Value::Null));
        properties.insert("centerClassificationDate".into(), as_string(row.get("center_classification_date")).map(Value::from).unwrap_or(Value::Null));
        properties.insert("terminationDate".into(), as_string(row.get("termination_date")).map(Value::from).unwrap_or(Value::Null));
        properties.insert("reportDate".into(), as_string(row.get("report_date")).map(Value::from).unwrap_or(Value::Null));
        properties.insert("geographicMeaning".into(), json!("United States regulatory anchor; city/state/country identify the recalling firm and distribution-pattern text describes affected geography because openFDA enforcement records do not provide coordinates."));
        properties.insert("marketStructureAnalysis".into(), json!({"alias":"MSA","method":"openFDA recall market-impact analysis using classification severity, termination status, product type, recalling firm, distribution breadth, product quantity, reason for recall and healthcare/consumer/food-safety correlations.","classification":classification,"severity":severity,"status":status,"productKind":product_kind}));
        if let Some(existing) = properties.get("correlationKeys").and_then(Value::as_array).cloned() {
            let mut keys = existing;
            keys.extend([json!("product-recalls"), json!("fda-enforcement"), json!(format!("recall-classification:{}", classification.to_ascii_lowercase().replace(' ', "-")))]);
            keys.sort_by(|a,b|a.as_str().cmp(&b.as_str()));keys.dedup();properties.insert("correlationKeys".into(),json!(keys));
        }
        entity.properties=properties;Some(entity)
    }).collect()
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
    fn parses_recall() {
        let p = json!({"results":[{"recall_number":"D-1","recalling_firm":"Firm","classification":"Class I","status":"Ongoing","report_date":"20251125","product_description":"Drug"}]});
        let rows = parse_openfda_enforcement(&p, "earth.test", &ctx(), "drug", 10);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].properties["classification"], json!("Class I"));
    }
}
