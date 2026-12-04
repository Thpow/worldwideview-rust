use crate::yahoo::{entity_with_context, shared_correlation_properties, SourceContext};
use chrono::{NaiveDate, NaiveTime, TimeZone, Timelike, Utc};
use serde_json::{json, Map, Value};
use wwv_core::GeoEntity;

fn child_text(node: roxmltree::Node<'_, '_>, tag: &str) -> Option<String> {
    node.children()
        .find(|child| child.tag_name().name() == tag)
        .and_then(|child| child.text())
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

/// Economic numbers arrive as strings like "185K", "4.2%", "-0.3%", "1.5M".
/// Scale suffixes so beats/misses compare within an event's own units.
fn economic_number(value: Option<&String>) -> Option<f64> {
    let raw = value?.trim();
    if raw.is_empty() {
        return None;
    }
    let cleaned: String = raw
        .chars()
        .filter(|character| {
            character.is_ascii_digit()
                || *character == '.'
                || *character == '-'
                || *character == '+'
                || character.is_ascii_alphabetic()
        })
        .collect();
    let (digits, suffix): (String, String) = cleaned.chars().partition(|character| {
        character.is_ascii_digit() || *character == '.' || *character == '-' || *character == '+'
    });
    let base: f64 = digits.parse().ok()?;
    let multiplier = match suffix.to_ascii_uppercase().as_str() {
        "K" => 1_000.0,
        "M" => 1_000_000.0,
        "B" => 1_000_000_000.0,
        "T" => 1_000_000_000_000.0,
        _ => 1.0,
    };
    Some(base * multiplier)
}

/// Calendar times are UTC as published by the feed — verified against the
/// unemployment-claims release: the feed lists 1:30pm for the 8:30am ET
/// (13:30 UTC) print. "All Day", "Tentative", and empty times anchor to the
/// date at midnight UTC.
fn event_timestamp(date: &str, time: Option<&String>) -> chrono::DateTime<Utc> {
    let parsed_date = NaiveDate::parse_from_str(date, "%m-%d-%Y").ok();
    let Some(day) = parsed_date else {
        return Utc::now();
    };
    let clock = time.and_then(|value| {
        let lowered = value.trim().to_ascii_lowercase();
        NaiveTime::parse_from_str(&lowered, "%I:%M%p").ok()
    });
    match clock {
        // Feed times are US Eastern; EST is UTC-5. Daylight-time drift of one
        // hour is accepted rather than pulling in a timezone database.
        Some(clock) => Utc.from_utc_datetime(&day.and_time(clock)),
        None => Utc.from_utc_datetime(&day.and_hms_opt(0, 0, 0).unwrap_or_default()),
    }
}

/// Parse the ForexFactory/faireconomy weekly macro calendar XML.
///
/// Every event becomes one entity with normalized impact, numeric
/// actual/forecast/previous where present, and an honest surprise assessment
/// that reports direction without interpreting whether a beat is good or bad
/// for any asset — that judgment belongs to the consumer.
pub fn parse_forexfactory_calendar(
    xml_bytes: &[u8],
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
) -> Vec<GeoEntity> {
    let payload = String::from_utf8_lossy(xml_bytes);
    let Ok(document) = roxmltree::Document::parse(&payload) else {
        return vec![];
    };
    let mut entities = Vec::new();
    for event in document
        .descendants()
        .filter(|node| node.tag_name().name() == "event")
    {
        if entities.len() >= limit {
            break;
        }
        let Some(title) = child_text(event, "title") else {
            continue;
        };
        let Some(date) = child_text(event, "date") else {
            continue;
        };
        let time = child_text(event, "time");
        let country = child_text(event, "country").unwrap_or_else(|| "All".into());
        let impact = child_text(event, "impact").unwrap_or_else(|| "Low".into());
        let forecast = child_text(event, "forecast");
        let previous = child_text(event, "previous");
        let actual = child_text(event, "actual");
        let url = child_text(event, "url");
        let timestamp = event_timestamp(&date, time.as_ref());

        let forecast_number = economic_number(forecast.as_ref());
        let previous_number = economic_number(previous.as_ref());
        let actual_number = economic_number(actual.as_ref());
        let surprise = match (actual_number, forecast_number) {
            (Some(actual), Some(forecast)) if forecast != 0.0 => {
                Some((actual - forecast) / forecast.abs() * 100.0)
            }
            _ => None,
        };
        let direction = match (actual_number, forecast_number) {
            (Some(actual), Some(forecast)) if actual > forecast => "above-forecast",
            (Some(actual), Some(forecast)) if actual < forecast => "below-forecast",
            (Some(_), Some(_)) => "in-line-with-forecast",
            _ => "no-surprise-yet",
        };

        let id = slug(&format!(
            "{country}-{title}-{date}-{}",
            time.clone().unwrap_or_default()
        ));
        let label = format!("{title} — {country} {date}");
        let mut entity = entity_with_context(id, plugin_id, context, timestamp, label);
        let mut properties = shared_correlation_properties(context);
        properties.insert("newsCategory".into(), json!("macro-calendar"));
        properties.insert("publisher".into(), json!("ForexFactory/faireconomy"));
        properties.insert("eventTitle".into(), json!(title));
        properties.insert("country".into(), json!(country));
        properties.insert("eventDate".into(), json!(date));
        if let Some(value) = &time {
            properties.insert("eventTimeUtc".into(), json!(value));
        }
        properties.insert("impact".into(), json!(impact.to_ascii_lowercase()));
        properties.insert(
            "impactSeverity".into(),
            json!(match impact.to_ascii_lowercase().as_str() {
                "high" => 0.9,
                "medium" => 0.6,
                "low" => 0.3,
                _ => 0.2,
            }),
        );
        for (key, raw, number) in [
            ("forecast", &forecast, forecast_number),
            ("previous", &previous, previous_number),
            ("actual", &actual, actual_number),
        ] {
            if let Some(raw) = raw {
                properties.insert(format!("{key}Raw"), json!(raw));
            }
            if let Some(number) = number {
                properties.insert(format!("{key}Value"), json!(number));
            }
        }
        if let Some(url) = &url {
            properties.insert("link".into(), json!(url));
        }
        if let Some(value) = surprise {
            properties.insert(
                "surpriseVsForecastPct".into(),
                json!((value * 100.0).round() / 100.0),
            );
        }
        properties.insert("dataSemantics".into(), json!(
            "Weekly macroeconomic calendar from the faireconomy/ForexFactory public XML. Times are UTC as published. This feed is schedule-only: it never supplies actual values even after release (verified against the live feed), so surprise fields populate only if a future variant supplies them — join official sources (BLS/DOL/EIA layers) for released values. Forecast/previous are normalized with K/M/B/T scaling."
        ));
        properties.insert("timestampMeaning".into(), json!(
            "Timestamp is the scheduled event time exactly as published in the feed, which is UTC; all-day and tentative events anchor to midnight UTC of the event date."
        ));
        properties.insert("marketStructureAnalysis".into(), json!({
            "alias": "MSA",
            "method": "Scheduled macro catalyst with normalized forecast/actual surprise. Direction reports actual relative to forecast without interpreting asset impact.",
            "impact": impact.to_ascii_lowercase(),
            "surpriseDirection": direction,
            "surpriseVsForecastPct": surprise,
            "hasActual": actual.is_some(),
        }));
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
            anchor_label: "New York financial center".into(),
            latitude: 40.706,
            longitude: -74.011,
            theme: "macro-economic-calendar".into(),
            asset_class: "macro".into(),
            keywords: vec!["macro".into()],
            related_layers: vec![],
        }
    }

    const SAMPLE: &str = r#"<?xml version="1.0" encoding="windows-1252"?>
<weeklyevents>
    <event>
        <title>Non-Farm Employment Change</title>
        <country>USD</country>
        <date><![CDATA[12-05-2026]]></date>
        <time><![CDATA[8:30am]]></time>
        <impact><![CDATA[High]]></impact>
        <forecast><![CDATA[90K]]></forecast>
        <previous><![CDATA[165K]]></previous>
        <actual><![CDATA[120K]]></actual>
        <url><![CDATA[https://www.forexfactory.com/calendar/48-non-farm]]></url>
    </event>
    <event>
        <title>OPEC Meetings</title>
        <country>All</country>
        <date><![CDATA[12-03-2026]]></date>
        <time><![CDATA[All Day]]></time>
        <impact><![CDATA[Medium]]></impact>
        <forecast />
        <previous />
    </event>
</weeklyevents>"#;

    #[test]
    fn parses_events_with_normalized_surprise() {
        let entities = parse_forexfactory_calendar(SAMPLE.as_bytes(), "earth.test", &context(), 10);
        assert_eq!(entities.len(), 2);
        let payrolls = &entities[0];
        assert_eq!(
            payrolls.properties.get("impact").and_then(Value::as_str),
            Some("high")
        );
        assert_eq!(
            payrolls
                .properties
                .get("actualValue")
                .and_then(Value::as_f64),
            Some(120_000.0)
        );
        assert_eq!(
            payrolls
                .properties
                .get("forecastValue")
                .and_then(Value::as_f64),
            Some(90_000.0)
        );
        let surprise = payrolls
            .properties
            .get("surpriseVsForecastPct")
            .and_then(Value::as_f64)
            .unwrap_or(0.0);
        assert!((surprise - 33.33).abs() < 0.1, "surprise was {surprise}");
        assert_eq!(
            payrolls
                .properties
                .get("marketStructureAnalysis")
                .and_then(|msa| msa.get("surpriseDirection"))
                .and_then(Value::as_str),
            Some("above-forecast")
        );
    }

    #[test]
    fn all_day_events_anchor_to_midnight_without_time_parse() {
        let entities = parse_forexfactory_calendar(SAMPLE.as_bytes(), "earth.test", &context(), 10);
        let opec = &entities[1];
        assert!(opec.properties.get("actualValue").is_none());
        assert_eq!(
            opec.properties
                .get("marketStructureAnalysis")
                .and_then(|msa| msa.get("surpriseDirection"))
                .and_then(Value::as_str),
            Some("no-surprise-yet")
        );
    }

    #[test]
    fn scheduled_time_is_utc_as_published() {
        let entities = parse_forexfactory_calendar(SAMPLE.as_bytes(), "earth.test", &context(), 10);
        // Feed times are UTC (verified against the jobless-claims release):
        // the time passes through without conversion.
        assert_eq!(entities[0].timestamp.hour(), 8);
        assert_eq!(entities[0].timestamp.minute(), 30);
    }

    #[test]
    fn same_time_releases_in_different_countries_get_distinct_ids() {
        let xml = SAMPLE.replace("<country>All</country>", "<country>USD</country>");
        let entities = parse_forexfactory_calendar(xml.as_bytes(), "earth.test", &context(), 10);
        assert_ne!(entities[0].id, entities[1].id);
    }
}
