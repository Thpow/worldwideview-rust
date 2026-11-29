use crate::support::{as_f64, as_string, parse_timestamp_str};
use crate::yahoo::{entity_with_context, shared_correlation_properties, SourceContext};
use chrono::Utc;
use serde_json::{json, Value};
use wwv_core::GeoEntity;

fn detail<'a>(row: &'a Value, key: &str) -> Option<f64> {
    row.pointer(&format!("/data/instant/details/{key}"))
        .and_then(|v| as_f64(Some(v)))
}
fn next_hour_precip(row: &Value) -> Option<f64> {
    row.pointer("/data/next_1_hours/details/precipitation_amount")
        .and_then(|v| as_f64(Some(v)))
}
fn symbol(row: &Value) -> String {
    row.pointer("/data/next_1_hours/summary/symbol_code")
        .and_then(|v| as_string(Some(v)))
        .unwrap_or_else(|| "unknown".into())
}

pub fn parse_metno_weather(
    payload: &Value,
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
) -> Vec<GeoEntity> {
    let Some(rows) = payload
        .pointer("/properties/timeseries")
        .and_then(Value::as_array)
    else {
        return vec![];
    };
    rows.iter().step_by(6).take(limit).filter_map(|row| {
        let time = as_string(row.get("time"))?;
        let timestamp = parse_timestamp_str(&time).unwrap_or_else(Utc::now);
        let temp = detail(row,"air_temperature");
        let precip = next_hour_precip(row);
        let wind = detail(row,"wind_speed");
        let humidity = detail(row,"relative_humidity");
        let pressure = detail(row,"air_pressure_at_sea_level");
        let cloud = detail(row,"cloud_area_fraction");
        let code = symbol(row);
        let heat = temp.map(|v|v>=35.0).unwrap_or(false);
        let freeze = temp.map(|v|v<=0.0).unwrap_or(false);
        let storm = code.contains("thunder") || precip.map(|v|v>=5.0).unwrap_or(false) || wind.map(|v|v>=15.0).unwrap_or(false);
        let risk=if storm&&heat{"extreme heat and storm disruption"}else if storm{"storm/heavy-precipitation disruption"}else if heat{"heat stress / cooling demand"}else if freeze{"freeze or crop-damage risk"}else{"normal forecast range"};
        let mut entity=entity_with_context(format!("forecast-{time}"),plugin_id,context,timestamp,format!("{} {time}: {}{} — {}",context.anchor_label,temp.map(|v|format!("{v:.1}")).unwrap_or_else(||"n/a".into()),if temp.is_some(){"°C"}else{""},risk));
        entity.latitude=context.latitude;entity.longitude=context.longitude;
        let mut properties=shared_correlation_properties(context);
        properties.insert("newsCategory".into(),json!("global-commodity-weather-forecast"));
        properties.insert("publisher".into(),json!("MET Norway"));
        properties.insert("forecastTime".into(),json!(time));
        properties.insert("temperatureC".into(),temp.map(Value::from).unwrap_or(Value::Null));
        properties.insert("precipitationNextHour".into(),precip.map(Value::from).unwrap_or(Value::Null));
        properties.insert("windSpeedMs".into(),wind.map(Value::from).unwrap_or(Value::Null));
        properties.insert("relativeHumidity".into(),humidity.map(Value::from).unwrap_or(Value::Null));
        properties.insert("pressureHpa".into(),pressure.map(Value::from).unwrap_or(Value::Null));
        properties.insert("cloudCoverPercent".into(),cloud.map(Value::from).unwrap_or(Value::Null));
        properties.insert("symbolCode".into(),json!(code));
        properties.insert("weatherRisk".into(),json!(risk));
        properties.insert("geographicMeaning".into(),json!("Exact latitude/longitude selected as the representative global crop-production, energy-demand, or export hub for this forecast layer."));
        properties.insert("primaryValue".into(),temp.map(Value::from).unwrap_or(Value::Null));
        properties.insert("primaryUnit".into(),json!("°C"));
        properties.insert("keyLevels".into(),json!([
          {"name":"forecast temperature","price":temp,"type":"weather-observation"},
          {"name":"heat stress threshold","price":35.0,"type":"crop/heat-demand-threshold"},
          {"name":"freeze threshold","price":0.0,"type":"crop/heating-demand-threshold"},
          {"name":"storm wind threshold","price":15.0,"type":"m/s disruption-threshold"}
        ]));
        properties.insert("marketStructureAnalysis".into(),json!({"alias":"MSA","method":"MET Norway high-frequency global weather forecast analysis using six-hour temperature, precipitation, wind, pressure, humidity, cloud-cover, crop stress, energy-demand and export-logistics exposure.","temperatureC":temp,"precipitationNextHour":precip,"windSpeedMs":wind,"weatherRisk":risk}));
        if let Some(existing)=properties.get("correlationKeys").and_then(Value::as_array).cloned(){let mut keys=existing;keys.extend([json!("weather-risk"),json!("commodity-forecast"),json!("global-production")]);keys.sort_by(|a,b|a.as_str().cmp(&b.as_str()));keys.dedup();properties.insert("correlationKeys".into(),json!(keys));}
        entity.properties=properties;Some(entity)
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ctx() -> SourceContext {
        SourceContext {
            latitude: -12.5,
            longitude: -55.7,
            anchor_label: "Brazil soy belt".into(),
            theme: "crop-weather".into(),
            asset_class: "agricultural-commodity".into(),
            keywords: vec![],
            related_layers: vec![],
        }
    }
    #[test]
    fn parses_metno() {
        let payload = json!({"properties":{"timeseries":[{"time":"2026-11-29T12:00:00Z","data":{"instant":{"details":{"air_temperature":36.0,"wind_speed":3.0}},"next_1_hours":{"summary":{"symbol_code":"clearsky"},"details":{"precipitation_amount":0.0}}}}]}});
        let rows = parse_metno_weather(&payload, "earth.test", &ctx(), 5);
        assert_eq!(rows.len(), 1);
        assert_eq!(
            rows[0].properties["weatherRisk"],
            json!("heat stress / cooling demand")
        );
    }
}
