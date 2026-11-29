use crate::support::{as_f64, as_string, parse_timestamp_str};
use crate::yahoo::{entity_with_context, shared_correlation_properties, SourceContext};
use chrono::Utc;
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use wwv_core::GeoEntity;

fn text(value: Option<&Value>) -> Option<String> {
    as_string(value)
}
fn number(row: &Value, key: &str) -> Option<f64> {
    as_f64(row.get(key))
}
fn ts(value: Option<&Value>) -> Option<chrono::DateTime<Utc>> {
    text(value).and_then(|v| parse_timestamp_str(&v))
}

fn keys(properties: &mut Map<String, Value>, extra: &[&str]) {
    if let Some(existing) = properties
        .get("correlationKeys")
        .and_then(Value::as_array)
        .cloned()
    {
        let mut existing = existing;
        existing.extend(extra.iter().map(|key| json!(key)));
        existing.sort_by(|a, b| a.as_str().cmp(&b.as_str()));
        existing.dedup();
        properties.insert("correlationKeys".into(), json!(existing));
    }
}

fn finish(properties: &mut Map<String, Value>, value: Option<f64>, unit: &str, method: &str) {
    properties.insert(
        "primaryValue".into(),
        value.map(Value::from).unwrap_or(Value::Null),
    );
    properties.insert("primaryUnit".into(), json!(unit));
    properties.insert(
        "keyLevels".into(),
        json!([
            {"name":"observed space-weather value","price":value,"type":"observation"},
            {"name":"NOAA G1 minor storm threshold","price":5.0,"type":"geomagnetic-threshold"},
            {"name":"M-class solar flare threshold","price":0.00005,"type":"xray-flare-threshold"},
            {"name":"X-class solar flare threshold","price":0.0001,"type":"xray-flare-threshold"}
        ]),
    );
    properties.insert(
        "marketStructureAnalysis".into(),
        json!({
            "alias":"MSA","method":method,"primaryValue":value,"primaryUnit":unit
        }),
    );
}

fn flare_class(flux: f64) -> &'static str {
    if flux >= 1e-4 {
        "X-class"
    } else if flux >= 1e-5 {
        "M-class"
    } else if flux >= 1e-6 {
        "C-class"
    } else if flux >= 1e-7 {
        "B-class"
    } else {
        "A-class/background"
    }
}

fn parse_xray(payload: &Value, plugin_id: &str, context: &SourceContext) -> Vec<GeoEntity> {
    let Some(rows) = payload.as_array() else {
        return vec![];
    };
    let mut grouped: BTreeMap<String, Vec<&Value>> = BTreeMap::new();
    for row in rows {
        if let Some(energy) = text(row.get("energy")) {
            grouped.entry(energy).or_default().push(row);
        }
    }
    grouped.into_iter().filter_map(|(energy, values)| {
        let latest = values.last()?;
        let flux = number(latest, "flux")?;
        let timestamp = ts(latest.get("time_tag")).unwrap_or_else(Utc::now);
        let max_flux = values.iter().filter_map(|row| number(row, "flux")).reduce(f64::max);
        let satellite = number(latest, "satellite");
        let mut entity = entity_with_context(
            format!("xray-{}", energy.replace(['.', '-'], "")),
            plugin_id, context, timestamp,
            format!("GOES X-ray flux {energy} — {}", flare_class(flux)),
        );
        let mut properties = shared_correlation_properties(context);
        properties.insert("newsCategory".into(), json!("space-weather-infrastructure-risk"));
        properties.insert("publisher".into(), json!("NOAA Space Weather Prediction Center"));
        properties.insert("energyBand".into(), json!(energy));
        properties.insert("flux".into(), json!(flux));
        properties.insert("max7DayFlux".into(), max_flux.map(Value::from).unwrap_or(Value::Null));
        properties.insert("satellite".into(), satellite.map(Value::from).unwrap_or(Value::Null));
        properties.insert("flareClass".into(), json!(flare_class(flux)));
        properties.insert("geographicMeaning".into(), json!("Geospace measurement anchored to NOAA Boulder; impacts are global rather than a surface point."));
        finish(&mut properties, Some(flux), "W/m²", "GOES X-ray flux flare-class analysis using current flux, seven-day maximum, satellite power-grid/radio blackout exposure, and energy-infrastructure correlations.");
        keys(&mut properties, &["space-weather", "solar-flare", "power-grid-risk"]);
        entity.properties = properties;
        Some(entity)
    }).collect()
}

fn parse_kp(payload: &Value, plugin_id: &str, context: &SourceContext) -> Vec<GeoEntity> {
    let rows = payload.as_array().cloned().unwrap_or_default();
    let Some(latest) = rows.last() else {
        return vec![];
    };
    let kp = number(latest, "kp_index")
        .or_else(|| number(latest, "estimated_kp"))
        .unwrap_or_default();
    let timestamp = ts(latest.get("time_tag")).unwrap_or_else(Utc::now);
    let max24 = rows
        .iter()
        .rev()
        .take(1440)
        .filter_map(|row| number(row, "kp_index").or_else(|| number(row, "estimated_kp")))
        .reduce(f64::max);
    let storm = if kp >= 9.0 {
        "G5 extreme"
    } else if kp >= 8.0 {
        "G4 severe"
    } else if kp >= 7.0 {
        "G3 strong"
    } else if kp >= 6.0 {
        "G2 moderate"
    } else if kp >= 5.0 {
        "G1 minor"
    } else {
        "quiet/active"
    };
    let mut entity = entity_with_context(
        "latest-kp".into(),
        plugin_id,
        context,
        timestamp,
        format!("Planetary K-index {kp:.2} — {storm}"),
    );
    let mut properties = shared_correlation_properties(context);
    properties.insert(
        "newsCategory".into(),
        json!("space-weather-infrastructure-risk"),
    );
    properties.insert(
        "publisher".into(),
        json!("NOAA Space Weather Prediction Center"),
    );
    properties.insert("kpIndex".into(), json!(kp));
    properties.insert(
        "estimatedKp".into(),
        number(latest, "estimated_kp")
            .map(Value::from)
            .unwrap_or(Value::Null),
    );
    properties.insert(
        "max24hKp".into(),
        max24.map(Value::from).unwrap_or(Value::Null),
    );
    properties.insert("stormLevel".into(), json!(storm));
    finish(&mut properties, Some(kp), "Kp index", "Planetary K-index geomagnetic-storm analysis using current/estimated Kp, 24-hour maximum, power-grid and satellite-drag exposure, and auroral-zone correlations.");
    keys(
        &mut properties,
        &["space-weather", "geomagnetic-storm", "power-grid-risk"],
    );
    entity.properties = properties;
    vec![entity]
}

fn parse_alerts(
    payload: &Value,
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
) -> Vec<GeoEntity> {
    let Some(rows) = payload.as_array() else {
        return vec![];
    };
    rows.iter().take(limit).filter_map(|row| {
        let product = text(row.get("product_id"))?;
        let message = text(row.get("message")).unwrap_or_default();
        let timestamp = ts(row.get("issue_datetime")).unwrap_or_else(Utc::now);
        let title = message.lines().find(|line| line.contains("ALERT") || line.contains("WARNING") || line.contains("WATCH")).unwrap_or("Space weather alert").trim().to_owned();
        let mut entity = entity_with_context(format!("alert-{}-{}", product, timestamp.timestamp()), plugin_id, context, timestamp, title.clone());
        let mut properties = shared_correlation_properties(context);
        properties.insert("newsCategory".into(), json!("space-weather-alert"));
        properties.insert("publisher".into(), json!("NOAA Space Weather Prediction Center"));
        properties.insert("productId".into(), json!(product));
        properties.insert("title".into(), json!(title));
        properties.insert("message".into(), json!(message));
        finish(&mut properties, None, "alert", "NOAA space-weather alert triage using product type, threshold crossings, timing, power-grid/satellite/aviation exposure, and infrastructure correlations.");
        keys(&mut properties, &["space-weather", "swpc-alert", "critical-infrastructure"]);
        entity.properties = properties;
        Some(entity)
    }).collect()
}

pub fn parse_space_weather(
    payload: &Value,
    plugin_id: &str,
    context: &SourceContext,
    dataset_kind: &str,
    limit: usize,
) -> Vec<GeoEntity> {
    match dataset_kind {
        "xray-flux" => parse_xray(payload, plugin_id, context),
        "kp-index" => parse_kp(payload, plugin_id, context),
        "alerts" => parse_alerts(payload, plugin_id, context, limit),
        _ => vec![],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ctx() -> SourceContext {
        SourceContext {
            latitude: 40.0,
            longitude: -105.3,
            anchor_label: "NOAA Boulder".into(),
            theme: "space-weather".into(),
            asset_class: "critical-infrastructure".into(),
            keywords: vec![],
            related_layers: vec![],
        }
    }
    #[test]
    fn parses_xray_groups() {
        let payload = json!([{"time_tag":"2026-11-29T14:00:00Z","energy":"0.1-0.8nm","flux":0.00002,"satellite":18}]);
        let rows = parse_space_weather(&payload, "earth.test", &ctx(), "xray-flux", 10);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].properties["flareClass"], json!("M-class"));
    }
}
