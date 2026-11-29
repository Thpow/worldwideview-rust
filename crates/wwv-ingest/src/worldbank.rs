use crate::news_geo::infer_locations;
use crate::support::{as_string, parse_timestamp_str};
use crate::yahoo::{entity_with_context, shared_correlation_properties, SourceContext};
use chrono::Utc;
use serde_json::{json, Value};
use wwv_core::GeoEntity;

fn cdata(value: Option<&Value>) -> Option<String> {
    value.and_then(|value| {
        value
            .get("cdata!")
            .and_then(Value::as_str)
            .or_else(|| value.as_str())
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned)
    })
}

fn text(value: Option<&Value>) -> Option<String> {
    value
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}

fn csv_values(value: Option<&Value>) -> Vec<String> {
    text(value)
        .map(|value| {
            value
                .split(',')
                .map(str::trim)
                .filter(|part| !part.is_empty())
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

pub fn parse_worldbank_news(
    payload: &Value,
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
) -> Vec<GeoEntity> {
    let Some(documents) = payload.get("documents").and_then(Value::as_object) else {
        return vec![];
    };
    let mut items = documents
        .values()
        .filter(|item| cdata(item.get("title")).is_some() && text(item.get("id")).is_some())
        .collect::<Vec<_>>();
    items.sort_by(|left, right| {
        let left_time = text(left.get("lnchdt")).unwrap_or_default();
        let right_time = text(right.get("lnchdt")).unwrap_or_default();
        right_time.cmp(&left_time)
    });

    items
        .into_iter()
        .take(limit)
        .filter_map(|item| {
            let title = cdata(item.get("title"))?;
            let id = text(item.get("id"))?;
            let summary = cdata(item.get("descr")).unwrap_or_default();
            let country_text = text(item.get("country")).unwrap_or_default();
            let region_text = text(item.get("admreg")).unwrap_or_default();
            let topic_text = text(item.get("topic")).unwrap_or_default();
            let location_text = format!("{title} {summary} {country_text} {region_text}");
            let locations = infer_locations(&location_text);
            let primary = locations.first();
            let timestamp = text(item.get("lnchdt"))
                .and_then(|value| parse_timestamp_str(&value))
                .unwrap_or_else(Utc::now);
            let mut entity = entity_with_context(id, plugin_id, context, timestamp, title.clone());
            if let Some(location) = primary {
                entity.latitude = location.latitude;
                entity.longitude = location.longitude;
            }
            let mut properties = shared_correlation_properties(context);
            properties.insert("title".into(), json!(title));
            properties.insert("newsCategory".into(), json!("development-macro-news"));
            properties.insert("publisher".into(), json!("World Bank"));
            properties.insert("link".into(), text(item.get("url")).map(Value::from).unwrap_or(Value::Null));
            properties.insert("summary".into(), json!(summary));
            properties.insert("contentType".into(), text(item.get("displayconttype")).map(Value::from).unwrap_or(Value::Null));
            properties.insert("countries".into(), json!(csv_values(item.get("country"))));
            properties.insert("countryCodes".into(), json!(csv_values(item.get("countcode"))));
            properties.insert("region".into(), text(item.get("admreg")).map(Value::from).unwrap_or(Value::Null));
            properties.insert("topics".into(), json!(csv_values(item.get("topic"))));
            properties.insert("keywordsText".into(), json!(topic_text));
            let precise_event_location = primary.is_some_and(|location| location.kind == "city");
            properties.insert("isEventLocation".into(), json!(precise_event_location));
            properties.insert("geographicMeaning".into(), json!(if primary.is_some() {
                "Coordinates are inferred from explicit country/city mentions and World Bank regional metadata."
            } else {
                "No explicit place was confidently detected; the item is anchored to the configured institution hub."
            }));
            if let Some(location) = primary {
                properties.insert("locationName".into(), json!(location.name));
                properties.insert("locationCountry".into(), json!(location.country));
                properties.insert("locationCountryCode".into(), json!(location.country_code));
                properties.insert("locationConfidence".into(), json!(location.confidence));
                properties.insert("locationMatchedTerm".into(), json!(location.matched_term));
            }
            if let Some(keys) = properties
                .get("correlationKeys")
                .and_then(Value::as_array)
                .cloned()
            {
                let mut keys = keys;
                for location in &locations {
                    keys.push(json!(format!("place:{}", location.country_code)));
                    keys.push(json!(format!("place-name:{}", location.name)));
                }
                for country_code in csv_values(item.get("countcode")) {
                    keys.push(json!(format!("place:{}", country_code)));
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
    fn parses_worldbank_documents_and_infers_country() {
        let payload = json!({"documents":{"a":{"id":"a","url":"https://example.test","lnchdt":"2026-09-21T10:30:40Z","title":{"cdata!":"Tanzania Economic Update"},"descr":{"cdata!":"Growth and jobs in Tanzania."},"displayconttype":"Publication","country":"Tanzania","countcode":"TZ","admreg":"Africa","topic":"Economic Growth,Trade"}}});
        let context = SourceContext {
            latitude: 38.9,
            longitude: -77.0,
            anchor_label: "World Bank Washington DC".into(),
            theme: "development-macro".into(),
            asset_class: "macro-political-risk".into(),
            keywords: vec!["World-Bank".into()],
            related_layers: vec![],
        };
        let entities = parse_worldbank_news(&payload, "earth.test", &context, 10);
        assert_eq!(entities.len(), 1);
        assert_eq!(entities[0].properties["locationCountryCode"], json!("TZ"));
        assert!(entities[0].properties["correlationKeys"]
            .to_string()
            .contains("place:TZ"));
    }
}
