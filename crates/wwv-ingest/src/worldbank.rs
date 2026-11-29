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

#[derive(Debug, Clone)]
pub struct WorldBankIndicatorSpec {
    pub code: String,
    pub name: String,
    pub unit: String,
}

pub fn parse_worldbank_indicators(
    payload: &Value,
    plugin_id: &str,
    context: &SourceContext,
    spec: &WorldBankIndicatorSpec,
    limit: usize,
) -> Vec<GeoEntity> {
    let Some(records) = payload.get(1).and_then(Value::as_array) else {
        return vec![];
    };
    let mut by_country = std::collections::HashMap::<String, Vec<&Value>>::new();
    for record in records {
        let Some(iso3) = text(record.get("countryiso3code")) else {
            continue;
        };
        if record.get("value").is_none_or(Value::is_null) {
            continue;
        }
        by_country.entry(iso3).or_default().push(record);
    }
    let mut entities = Vec::new();
    for (iso3, mut observations) in by_country {
        observations.sort_by(|left, right| {
            text(right.get("date"))
                .unwrap_or_default()
                .cmp(&text(left.get("date")).unwrap_or_default())
        });
        let Some(latest) = observations.first().copied() else {
            continue;
        };
        let country = latest
            .get("country")
            .and_then(|country| text(country.get("value")))
            .unwrap_or_else(|| iso3.clone());
        let Some(location) = infer_locations(&country).into_iter().next() else {
            continue;
        };
        let Some(year) = text(latest.get("date")).and_then(|value| value.parse::<i32>().ok())
        else {
            continue;
        };
        let Some(value) = latest.get("value").and_then(Value::as_f64) else {
            continue;
        };
        let timestamp = chrono::NaiveDate::from_ymd_opt(year, 12, 31)
            .and_then(|date| date.and_hms_opt(0, 0, 0))
            .map(|time| chrono::DateTime::<Utc>::from_naive_utc_and_offset(time, Utc))
            .unwrap_or_else(Utc::now);
        let label = format!("{country} {}", spec.name);
        let mut entity = entity_with_context(
            format!("{}-{}", spec.code, iso3),
            plugin_id,
            context,
            timestamp,
            label,
        );
        entity.latitude = location.latitude;
        entity.longitude = location.longitude;
        let mut properties = shared_correlation_properties(context);
        properties.insert("title".into(), json!(format!("{} {}", spec.name, year)));
        properties.insert("newsCategory".into(), json!("macro-indicator"));
        properties.insert("publisher".into(), json!("World Bank"));
        properties.insert("indicatorCode".into(), json!(spec.code));
        properties.insert("indicatorName".into(), json!(spec.name));
        properties.insert("country".into(), json!(country));
        properties.insert("countryCode".into(), json!(iso3));
        properties.insert("countryCodeAlpha2".into(), json!(location.country_code));
        properties.insert("year".into(), json!(year));
        properties.insert("value".into(), json!(value));
        properties.insert("unit".into(), json!(spec.unit));
        properties.insert("isEventLocation".into(), json!(true));
        properties.insert("geographicMeaning".into(), json!(
            "Coordinates identify the country whose annual World Bank macroeconomic observation is represented."
        ));
        properties.insert("locationName".into(), json!(location.name));
        properties.insert("locationCountry".into(), json!(location.country));
        properties.insert("locationCountryCode".into(), json!(location.country_code));
        if let Some(previous) = observations
            .get(1)
            .and_then(|row| row.get("value"))
            .and_then(Value::as_f64)
        {
            properties.insert("previousValue".into(), json!(previous));
            properties.insert("change".into(), json!(value - previous));
            if previous != 0.0 {
                properties.insert(
                    "changePercent".into(),
                    json!(((value / previous) - 1.0) * 100.0),
                );
            }
        }
        if let Some(keys) = properties
            .get("correlationKeys")
            .and_then(Value::as_array)
            .cloned()
        {
            let mut keys = keys;
            keys.push(json!(format!("indicator:{}", spec.code)));
            keys.push(json!(format!("place:{}", location.country_code)));
            keys.push(json!(format!("place:{}", iso3)));
            keys.push(json!(format!("place-name:{}", country)));
            properties.insert("correlationKeys".into(), json!(keys));
        }
        entity.properties = properties;
        entities.push(entity);
    }
    entities.sort_by(|left, right| {
        right
            .properties
            .get("year")
            .and_then(Value::as_i64)
            .cmp(&left.properties.get("year").and_then(Value::as_i64))
            .then_with(|| {
                left.properties
                    .get("country")
                    .and_then(Value::as_str)
                    .cmp(&right.properties.get("country").and_then(Value::as_str))
            })
    });
    entities.truncate(limit);
    entities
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
    #[test]
    fn parses_latest_worldbank_indicator_by_country() {
        let payload = json!([{},[{"indicator":{"id":"NY.GDP.MKTP.KD.ZG","value":"GDP growth (annual %)"},"country":{"id":"BR","value":"Brazil"},"countryiso3code":"BRA","date":"2024","value":3.4},{"indicator":{"id":"NY.GDP.MKTP.KD.ZG","value":"GDP growth (annual %)"},"country":{"id":"BR","value":"Brazil"},"countryiso3code":"BRA","date":"2023","value":2.9}]]);
        let context = SourceContext {
            latitude: 38.9,
            longitude: -77.0,
            anchor_label: "World Bank Washington DC".into(),
            theme: "development-macro".into(),
            asset_class: "macro-political-risk".into(),
            keywords: vec![],
            related_layers: vec![],
        };
        let spec = WorldBankIndicatorSpec {
            code: "NY.GDP.MKTP.KD.ZG".into(),
            name: "GDP Growth".into(),
            unit: "percent".into(),
        };
        let entities = parse_worldbank_indicators(&payload, "earth.test", &context, &spec, 10);
        assert_eq!(entities.len(), 1);
        assert_eq!(entities[0].properties["countryCode"], json!("BRA"));
        assert_eq!(entities[0].properties["value"], json!(3.4));
    }
}
