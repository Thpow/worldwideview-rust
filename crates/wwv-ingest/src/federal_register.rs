use crate::support::{as_f64, as_string, parse_timestamp_str};
use crate::yahoo::{entity_with_context, shared_correlation_properties, SourceContext};
use chrono::Utc;
use serde_json::{json, Value};
use wwv_core::GeoEntity;

fn string_array(value: Option<&Value>) -> Vec<String> {
    value
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter_map(|row| {
                    row.as_str()
                        .map(str::to_owned)
                        .or_else(|| row.get("name").and_then(Value::as_str).map(str::to_owned))
                })
                .collect()
        })
        .unwrap_or_default()
}

pub fn parse_federal_register(
    payload: &Value,
    plugin_id: &str,
    context: &SourceContext,
    agency_focus: &str,
    limit: usize,
) -> Vec<GeoEntity> {
    let Some(rows) = payload.get("results").and_then(Value::as_array) else {
        return vec![];
    };
    rows.iter().take(limit).filter_map(|row| {
        let title = as_string(row.get("title"))?;
        let document_number = as_string(row.get("document_number"))
            .unwrap_or_else(|| format!("document-{}", title.len()));
        let publication_date = as_string(row.get("publication_date")).unwrap_or_default();
        let timestamp = parse_timestamp_str(&publication_date).unwrap_or_else(Utc::now);
        let document_type = as_string(row.get("type")).unwrap_or_else(|| "Document".into());
        let label = format!("Federal Register {agency_focus}: {title}");
        let mut entity = entity_with_context(document_number.clone(), plugin_id, context, timestamp, label);
        let agencies = string_array(row.get("agencies"));
        let regulation_ids = string_array(row.get("regulation_id_numbers"));
        let cfr_references = row.get("cfr_references").cloned().unwrap_or(Value::Null);
        let significant = row.get("significant").and_then(Value::as_bool);
        let abstract_text = as_string(row.get("abstract"));
        let action = as_string(row.get("action"));
        let dates = as_string(row.get("dates"));
        let mut properties = shared_correlation_properties(context);
        properties.insert("newsCategory".into(), json!("official-regulatory-document"));
        properties.insert("newsItemKey".into(), json!(document_number));
        properties.insert("publisher".into(), json!("US Federal Register"));
        properties.insert("title".into(), json!(title));
        properties.insert("headline".into(), json!(title));
        properties.insert("documentType".into(), json!(document_type.clone()));
        properties.insert("documentNumber".into(), json!(document_number));
        properties.insert("agencyFocus".into(), json!(agency_focus));
        properties.insert("agencies".into(), json!(agencies.clone()));
        properties.insert("significant".into(), significant.map(Value::from).unwrap_or(Value::Null));
        properties.insert("abstract".into(), abstract_text.map(Value::from).unwrap_or(Value::Null));
        properties.insert("action".into(), action.map(Value::from).unwrap_or(Value::Null));
        properties.insert("dates".into(), dates.map(Value::from).unwrap_or(Value::Null));
        properties.insert("citation".into(), as_string(row.get("citation")).map(Value::from).unwrap_or(Value::Null));
        properties.insert("startPage".into(), as_f64(row.get("start_page")).map(Value::from).unwrap_or(Value::Null));
        properties.insert("endPage".into(), as_f64(row.get("end_page")).map(Value::from).unwrap_or(Value::Null));
        properties.insert("regulationIdNumbers".into(), json!(regulation_ids));
        properties.insert("cfrReferences".into(), cfr_references);
        properties.insert("commentsCloseOn".into(), as_string(row.get("comments_close_on")).map(Value::from).unwrap_or(Value::Null));
        properties.insert("effectiveOn".into(), as_string(row.get("effective_on")).map(Value::from).unwrap_or(Value::Null));
        properties.insert("htmlUrl".into(), as_string(row.get("html_url")).map(Value::from).unwrap_or(Value::Null));
        properties.insert("pdfUrl".into(), as_string(row.get("pdf_url")).map(Value::from).unwrap_or(Value::Null));
        properties.insert("rawTextUrl".into(), as_string(row.get("raw_text_url")).map(Value::from).unwrap_or(Value::Null));
        properties.insert("url".into(), as_string(row.get("html_url")).map(Value::from).unwrap_or(Value::Null));
        properties.insert("geographicMeaning".into(), json!("Washington DC regulatory-publication anchor; document impact is national or market-wide rather than a precise physical event location."));
        properties.insert("marketStructureAnalysis".into(), json!({
            "alias":"MSA",
            "method":"Federal Register regulatory-impact analysis using document type, agency, significance, rulemaking action, comments/effective dates and affected market/regulatory domains for trading-risk correlation.",
            "documentType":document_type,
            "agencyFocus":agency_focus,
            "significant":significant,
            "effectiveOn":as_string(row.get("effective_on")),
            "commentsCloseOn":as_string(row.get("comments_close_on"))
        }));
        if let Some(existing) = properties.get("correlationKeys").and_then(Value::as_array).cloned() {
            let mut keys = existing;
            keys.extend([json!("regulation"), json!("official-documents"), json!(format!("agency:{agency_focus}"))]);
            keys.extend(agencies.iter().map(|agency| json!(format!("regulator:{}", agency.to_ascii_lowercase().replace(' ', "-")))));
            keys.sort_by(|a, b| a.as_str().cmp(&b.as_str()));
            keys.dedup();
            properties.insert("correlationKeys".into(), json!(keys));
        }
        entity.properties = properties;
        Some(entity)
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx() -> SourceContext {
        SourceContext {
            latitude: 38.897,
            longitude: -77.036,
            anchor_label: "Washington DC".into(),
            theme: "regulation".into(),
            asset_class: "multi-asset".into(),
            keywords: vec![],
            related_layers: vec![],
        }
    }

    #[test]
    fn parses_documents() {
        let payload = json!({"results":[{"title":"Test rule","type":"Rule","publication_date":"2026-11-30","document_number":"2026-1","html_url":"https://example.com","agencies":[{"name":"SEC"}]}]});
        let rows = parse_federal_register(&payload, "earth.test", &ctx(), "securities", 10);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].properties["documentNumber"], json!("2026-1"));
    }
}
