use crate::support::{as_f64, as_string, parse_timestamp_str};
use crate::yahoo::{entity_with_context, shared_correlation_properties, SourceContext};
use chrono::Utc;
use serde_json::{json, Value};
use wwv_core::GeoEntity;

fn temperature_f(row: &Value) -> Option<f64> {
    let value = as_f64(row.get("temperature"))?;
    let unit = as_string(row.get("temperatureUnit")).unwrap_or_else(|| "F".into());
    Some(if unit.eq_ignore_ascii_case("C") {
        value * 9.0 / 5.0 + 32.0
    } else {
        value
    })
}

pub fn parse_nws_weather(
    payload: &Value,
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
) -> Vec<GeoEntity> {
    let Some(rows) = payload
        .get("properties")
        .and_then(|p| p.get("periods"))
        .and_then(Value::as_array)
    else {
        return vec![];
    };
    rows.iter().take(limit).filter_map(|row| {
        let timestamp = as_string(row.get("startTime")).and_then(|v| parse_timestamp_str(&v)).unwrap_or_else(Utc::now);
        let temp = temperature_f(row);
        let name = as_string(row.get("name")).unwrap_or_else(|| "forecast period".into());
        let short = as_string(row.get("shortForecast")).unwrap_or_default();
        let detail = as_string(row.get("detailedForecast")).unwrap_or_default();
        let probability = row.get("probabilityOfPrecipitation").and_then(|v| v.get("value")).and_then(|v| as_f64(Some(v)));
        let wind = as_string(row.get("windSpeed"));
        let text = format!("{} {}", short, detail).to_lowercase();
        let heat_stress = temp.map(|v| v >= 95.0).unwrap_or(false) || text.contains("excessive heat");
        let freeze = temp.map(|v| v <= 32.0).unwrap_or(false) || text.contains("freeze") || text.contains("frost");
        let storm = text.contains("thunderstorm") || text.contains("hurricane") || text.contains("tornado") || text.contains("severe");
        let flood = text.contains("flood") || text.contains("heavy rain");
        let risk = if storm && flood { "severe storm and flood risk" } else if heat_stress { "heat stress / cooling demand" } else if freeze { "freeze or crop-damage risk" } else if flood { "heavy precipitation/flood risk" } else if storm { "storm disruption risk" } else { "normal forecast range" };
        let mut entity = entity_with_context(
            format!("period-{}", as_f64(row.get("number")).map(|v| v as u64).unwrap_or(timestamp.timestamp() as u64)),
            plugin_id, context, timestamp,
            format!("{} {}: {}{} — {}", context.anchor_label, name, temp.map(|v| format!("{v:.0}")).unwrap_or_else(|| "n/a".into()), if temp.is_some(){"°F"}else{""}, risk),
        );
        entity.latitude = context.latitude;
        entity.longitude = context.longitude;
        let mut properties = shared_correlation_properties(context);
        properties.insert("newsCategory".into(), json!("commodity-weather-forecast"));
        properties.insert("publisher".into(), json!("US National Weather Service"));
        properties.insert("periodName".into(), json!(name));
        properties.insert("temperatureF".into(), temp.map(Value::from).unwrap_or(Value::Null));
        properties.insert("shortForecast".into(), json!(short));
        properties.insert("detailedForecast".into(), json!(detail));
        properties.insert("precipitationProbability".into(), probability.map(Value::from).unwrap_or(Value::Null));
        properties.insert("windSpeed".into(), wind.map(Value::from).unwrap_or(Value::Null));
        properties.insert("isDaytime".into(), row.get("isDaytime").cloned().unwrap_or(Value::Null));
        properties.insert("weatherRisk".into(), json!(risk));
        properties.insert("geographicMeaning".into(), json!("Exact latitude/longitude selected as the representative US crop-production or power-demand hub for this NWS forecast layer."));
        properties.insert("primaryValue".into(), temp.map(Value::from).unwrap_or(Value::Null));
        properties.insert("primaryUnit".into(), json!("°F"));
        properties.insert("keyLevels".into(), json!([
            {"name":"forecast temperature","price":temp,"type":"weather-observation"},
            {"name":"heat stress / cooling demand threshold","price":95.0,"type":"energy-crop-threshold"},
            {"name":"freeze threshold","price":32.0,"type":"crop/heating-demand-threshold"},
            {"name":"high precipitation probability threshold","price":60.0,"type":"storm-risk-threshold"}
        ]));
        properties.insert("marketStructureAnalysis".into(), json!({
            "alias":"MSA","method":"NWS seven-day commodity/power weather analysis using forecast temperature, precipitation probability, wind, heat/freeze/storm/flood language, crop-production exposure, and heating/cooling-demand implications.",
            "temperatureF":temp,"precipitationProbability":probability,"weatherRisk":risk
        }));
        if let Some(existing) = properties.get("correlationKeys").and_then(Value::as_array).cloned() {
            let mut keys = existing;
            keys.extend([json!("weather-risk"), json!("commodity-forecast"), json!("energy-demand")]);
            keys.sort_by(|a,b| a.as_str().cmp(&b.as_str()));keys.dedup();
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
            latitude: 41.5,
            longitude: -93.6,
            anchor_label: "US Corn Belt".into(),
            theme: "crop-weather".into(),
            asset_class: "agricultural-commodity".into(),
            keywords: vec![],
            related_layers: vec![],
        }
    }
    #[test]
    fn parses_nws_periods() {
        let payload = json!({"properties":{"periods":[{"number":1,"name":"Today","startTime":"2026-11-29T12:00:00-06:00","temperature":98,"temperatureUnit":"F","shortForecast":"Excessive heat","detailedForecast":"Hot","probabilityOfPrecipitation":{"value":10}}]}});
        let rows = parse_nws_weather(&payload, "earth.test", &ctx(), 10);
        assert_eq!(rows.len(), 1);
        assert_eq!(
            rows[0].properties["weatherRisk"],
            json!("heat stress / cooling demand")
        );
    }
}
