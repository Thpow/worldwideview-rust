use crate::news_geo::infer_locations;
use crate::support::parse_timestamp_str;
use crate::yahoo::{entity_with_context, shared_correlation_properties, SourceContext};
use chrono::{DateTime, Utc};
use serde_json::{json, Value};
use wwv_core::GeoEntity;

fn child_text(node: roxmltree::Node<'_, '_>, names: &[&str]) -> Option<String> {
    node.children()
        .find(|child| child.is_element() && names.contains(&child.tag_name().name()))
        .and_then(|child| {
            if child.tag_name().name() == "link" && child.text().is_none() {
                child.attribute("href").map(str::to_owned)
            } else {
                child.text().map(str::to_owned)
            }
        })
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
}

fn strip_markup(raw: &str) -> String {
    let mut output = String::new();
    let mut in_tag = false;
    for character in raw.chars() {
        match character {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => output.push(character),
            _ => {}
        }
    }
    output
        .replace("&nbsp;", " ")
        .replace("&amp;", "&")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn timestamp(raw: Option<String>) -> DateTime<Utc> {
    raw.and_then(|value| {
        DateTime::parse_from_rfc2822(&value)
            .map(|timestamp| timestamp.with_timezone(&Utc))
            .ok()
            .or_else(|| parse_timestamp_str(&value))
    })
    .unwrap_or_else(Utc::now)
}

pub fn parse_news_rss(
    xml: &str,
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
) -> Vec<GeoEntity> {
    let Ok(document) = roxmltree::Document::parse(xml) else {
        return vec![];
    };
    let mut entities = Vec::new();
    for item in document
        .descendants()
        .filter(|node| node.is_element() && matches!(node.tag_name().name(), "item" | "entry"))
    {
        if entities.len() >= limit {
            break;
        }
        let Some(title) = child_text(item, &["title"]) else {
            continue;
        };
        let link = child_text(item, &["link"]);
        let summary = child_text(item, &["description", "summary", "content"])
            .map(|value| strip_markup(&value))
            .unwrap_or_default();
        let source = child_text(item, &["source", "author"]);
        let location_text = format!("{title} {summary}");
        let locations = infer_locations(&location_text);
        let primary = locations.first();
        let (latitude, longitude, inferred) = primary
            .map(|location| (location.latitude, location.longitude, true))
            .unwrap_or((context.latitude, context.longitude, false));
        let id = child_text(item, &["guid", "id"])
            .or_else(|| link.clone())
            .unwrap_or_else(|| entities.len().to_string());
        let mut entity = entity_with_context(
            id,
            plugin_id,
            context,
            timestamp(child_text(
                item,
                &["pubDate", "published", "updated", "date"],
            )),
            title.clone(),
        );
        entity.latitude = latitude;
        entity.longitude = longitude;
        let mut properties = shared_correlation_properties(context);
        properties.insert("title".into(), json!(title));
        properties.insert("newsCategory".into(), json!("world-news-headline"));
        properties.insert("link".into(), link.map(Value::from).unwrap_or(Value::Null));
        properties.insert(
            "publisher".into(),
            source.map(Value::from).unwrap_or(Value::Null),
        );
        properties.insert("summary".into(), json!(summary));
        let precise_event_location =
            inferred && primary.is_some_and(|location| location.kind == "city");
        properties.insert("isEventLocation".into(), json!(precise_event_location));
        properties.insert("geographicMeaning".into(), json!(if inferred {
            "Coordinates are inferred from explicit city/country mentions in the headline or summary."
        } else {
            "No explicit place was confidently detected; the item is anchored to the configured market/topic hub."
        }));
        properties.insert(
            "locations".into(),
            json!(locations
                .iter()
                .map(|location| json!({
                    "kind": location.kind,
                    "name": location.name,
                    "latitude": location.latitude,
                    "longitude": location.longitude,
                    "country": location.country,
                    "countryCode": location.country_code,
                    "admin1": location.admin1,
                    "matchedTerm": location.matched_term,
                    "confidence": location.confidence,
                }))
                .collect::<Vec<_>>()),
        );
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
            properties.insert("correlationKeys".into(), json!(keys));
        }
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
            latitude: 40.7,
            longitude: -74.0,
            anchor_label: "New York".into(),
            theme: "commodities".into(),
            asset_class: "commodity".into(),
            keywords: vec!["oil".into()],
            related_layers: vec!["earth.digitraffic-ais-vessels".into()],
        }
    }

    #[test]
    fn parses_rss_and_infers_explicit_locations() {
        let xml = r#"<rss version='2.0'><channel><item><title>Oil exports disrupted in Kyiv, Ukraine</title><link>https://example.test/a</link><pubDate>Fri, 27 Nov 2026 18:00:00 GMT</pubDate><description>Port and energy traders watch Ukraine.</description><source>Example News</source></item></channel></rss>"#;
        let entities = parse_news_rss(xml, "test.news", &context(), 10);
        assert_eq!(entities.len(), 1);
        assert_eq!(entities[0].properties["isEventLocation"], json!(true));
        assert!(entities[0].latitude > 45.0);
    }
}
