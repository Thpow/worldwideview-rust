use crate::yahoo::{entity_with_context, shared_correlation_properties, SourceContext};
use chrono::{DateTime, Utc};
use serde_json::{json, Value};
use wwv_core::GeoEntity;

fn as_f64(value: Option<&Value>) -> Option<f64> {
    value.and_then(|value| value.as_f64().or_else(|| value.as_str()?.parse().ok()))
}

fn as_string(value: Option<&Value>) -> Option<String> {
    value.and_then(|value| {
        value
            .as_str()
            .map(str::to_owned)
            .or_else(|| value.as_f64().map(|number| number.to_string()))
    })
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

fn timestamp(row: &Value) -> chrono::DateTime<Utc> {
    as_string(row.get("date"))
        .and_then(|value| DateTime::parse_from_rfc3339(&value).ok())
        .map(|value| value.with_timezone(&Utc))
        .unwrap_or_else(Utc::now)
}

/// Parse TradingView's public economic-calendar JSON.
///
/// This is a calendar aggregation source, not the official statistical agency
/// release itself. It is valuable because it exposes scheduled time,
/// consensus, prior, actual, units/scaling, source attribution, and reference
/// period in one machine-readable feed. Consumers should verify market-moving
/// actuals against official sources when available.
pub fn parse_tradingview_economic_calendar(
    payload: &Value,
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
) -> Vec<GeoEntity> {
    let mut entities = Vec::new();
    for row in payload
        .get("result")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        if entities.len() >= limit {
            break;
        }
        let Some(title) = as_string(row.get("title")) else {
            continue;
        };
        let country = as_string(row.get("country")).unwrap_or_else(|| "Global".into());
        let source_id = as_string(row.get("id")).unwrap_or_else(|| slug(&title));
        let event_time = timestamp(row);
        let actual = as_f64(row.get("actual"));
        let forecast = as_f64(row.get("forecast"));
        let previous = as_f64(row.get("previous"));
        let actual_raw = as_f64(row.get("actualRaw"));
        let forecast_raw = as_f64(row.get("forecastRaw"));
        let previous_raw = as_f64(row.get("previousRaw"));
        let surprise_pct = match (actual_raw.or(actual), forecast_raw.or(forecast)) {
            (Some(actual), Some(forecast)) if forecast != 0.0 => {
                Some(((actual - forecast) / forecast.abs()) * 100.0)
            }
            _ => None,
        };
        let surprise_direction = match (actual_raw.or(actual), forecast_raw.or(forecast)) {
            (Some(actual), Some(forecast)) if actual > forecast => "above-forecast",
            (Some(actual), Some(forecast)) if actual < forecast => "below-forecast",
            (Some(_), Some(_)) => "in-line-with-forecast",
            (Some(_), None) => "released-without-forecast-baseline",
            _ => "no-actual-yet",
        };
        let importance = as_f64(row.get("importance")).unwrap_or_default();
        let importance_label = if importance >= 1.0 {
            "high"
        } else if importance >= 0.0 {
            "medium"
        } else {
            "low"
        };
        let id = format!(
            "{}-{}-{}-{}",
            slug(&country),
            slug(&source_id),
            slug(&title),
            event_time.format("%Y%m%dT%H%M%SZ")
        );
        let label = format!("{country} {title}");
        let mut entity = entity_with_context(id, plugin_id, context, event_time, label);
        let mut properties = shared_correlation_properties(context);
        properties.insert("newsCategory".into(), json!("macro-economic-calendar"));
        properties.insert("publisher".into(), json!("TradingView economic calendar"));
        properties.insert("eventTitle".into(), json!(title));
        properties.insert("country".into(), json!(country));
        for (key, value) in [
            ("indicator", as_string(row.get("indicator"))),
            ("ticker", as_string(row.get("ticker"))),
            ("category", as_string(row.get("category"))),
            ("period", as_string(row.get("period"))),
            ("referencePeriod", as_string(row.get("referencePeriod"))),
            ("source", as_string(row.get("source"))),
            ("sourceUrl", as_string(row.get("source_url"))),
            ("unit", as_string(row.get("unit"))),
            ("scale", as_string(row.get("scale"))),
            ("currency", as_string(row.get("currency"))),
        ] {
            if let Some(value) = value {
                properties.insert(key.into(), json!(value));
            }
        }
        for (key, scaled, raw) in [
            ("actual", actual, actual_raw),
            ("forecast", forecast, forecast_raw),
            ("previous", previous, previous_raw),
        ] {
            if let Some(value) = scaled {
                properties.insert(format!("{key}Value"), json!(value));
            }
            if let Some(value) = raw {
                properties.insert(format!("{key}Raw"), json!(value));
            }
        }
        properties.insert("importance".into(), json!(importance_label));
        properties.insert("importanceScore".into(), json!(importance));
        if let Some(value) = surprise_pct {
            properties.insert(
                "surpriseVsForecastPct".into(),
                json!((value * 100.0).round() / 100.0),
            );
        }
        properties.insert("dataSemantics".into(), json!(
            "TradingView public economic-calendar event. Values are scaled display numbers plus raw units when supplied; for example payrolls may be 90 with scale K and 90000 raw. Timestamp is the scheduled UTC release time. Actual is null until the calendar publisher populates the release; verify market-moving values against official statistical sources when available. Surprise direction is actual relative to forecast and carries no asset-direction interpretation."
        ));
        properties.insert("timestampMeaning".into(), json!(
            "Timestamp is the scheduled UTC release time supplied by TradingView, not the data ingestion time."
        ));
        properties.insert("marketStructureAnalysis".into(), json!({
            "alias": "MSA",
            "method": "Scheduled macro catalyst with normalized consensus/actual surprise. Direction compares actual with forecast only; asset interpretation belongs to the consumer.",
            "releaseState": if actual.is_some() { "released" } else { "scheduled" },
            "importance": importance_label,
            "surpriseDirection": surprise_direction,
            "surpriseVsForecastPct": surprise_pct,
        }));
        if let Some(keys) = properties
            .get_mut("correlationKeys")
            .and_then(Value::as_array_mut)
        {
            keys.push(json!(format!("country:{}", slug(&country))));
            keys.push(json!(format!("macro-event:{}", slug(&title))));
            if let Some(category) = as_string(row.get("category")) {
                keys.push(json!(format!("macro-category:{}", slug(&category))));
            }
        }
        entity.properties = properties;
        entities.push(entity);
    }
    entities
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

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

    #[test]
    fn parses_calendar_event_and_surprise() {
        let payload = json!({"result":[{
            "id":"100","title":"Non Farm Payrolls","country":"US","indicator":"Non-Farm Payrolls",
            "ticker":"ECONOMICS:USNFP","category":"lbr","period":"Nov. 2026","referencePeriod":"Nov 2026",
            "source":"Bureau of Labour Statistics","source_url":"https://www.bls.gov","actual":120.0,
            "previous":165.0,"forecast":90.0,"actualRaw":120000.0,"previousRaw":165000.0,"forecastRaw":90000.0,
            "currency":"USD","scale":"K","importance":1,"date":"2026-12-04T13:30:00.000Z"
        }]});
        let entities = parse_tradingview_economic_calendar(&payload, "earth.test", &context(), 10);
        assert_eq!(entities.len(), 1);
        let props = &entities[0].properties;
        assert_eq!(
            props.get("actualValue").and_then(Value::as_f64),
            Some(120.0)
        );
        assert_eq!(
            props.get("actualRaw").and_then(Value::as_f64),
            Some(120000.0)
        );
        let surprise = props
            .get("surpriseVsForecastPct")
            .and_then(Value::as_f64)
            .unwrap();
        assert!((surprise - 33.33).abs() < 0.1);
        assert_eq!(
            props
                .get("marketStructureAnalysis")
                .and_then(|msa| msa.get("surpriseDirection"))
                .and_then(Value::as_str),
            Some("above-forecast")
        );
    }
}
