use crate::support::{as_f64, as_string, parse_timestamp_str};
use crate::yahoo::{entity_with_context, shared_correlation_properties, SourceContext};
use chrono::Utc;
use serde_json::{json, Value};
use wwv_core::GeoEntity;

pub fn parse_noaa_coops(
    payload: &Value,
    plugin_id: &str,
    context: &SourceContext,
    dataset_kind: &str,
    limit: usize,
    flood_review_threshold: Option<f64>,
) -> Vec<GeoEntity> {
    let Some(rows) = payload.get("data").and_then(Value::as_array) else {
        return vec![];
    };
    let metadata = payload.get("metadata").cloned().unwrap_or(Value::Null);
    let lat = as_f64(metadata.get("lat")).unwrap_or(context.latitude);
    let lon = as_f64(metadata.get("lon")).unwrap_or(context.longitude);
    let station = as_string(metadata.get("name")).unwrap_or_else(|| context.anchor_label.clone());
    rows.iter().rev().take(limit).filter_map(|row|{
      let time=as_string(row.get("t"))?;let timestamp=parse_timestamp_str(&time).unwrap_or_else(Utc::now);
      let value=as_f64(row.get("v")).or_else(||as_f64(row.get("s")));
      let quality=as_string(row.get("q"));let flags=as_string(row.get("f"));
      let speed=as_f64(row.get("s"));let direction=as_f64(row.get("d"));let gust=as_f64(row.get("g"));let sigma=as_f64(row.get("s")).filter(|_|dataset_kind=="water-level");
      let unit=match dataset_kind{"water-level"=>"ft MLLW","water-temperature"=>"°F","air-temperature"=>"°F","wind"=>"knots","air-pressure"=>"mb","currents"=>"knots",_=>"observation"};
      let label=format!("{} {}: {}{}",station,dataset_kind.replace('-'," "),value.map(|v|format!("{v:.2}")).unwrap_or_else(||"n/a".into()),if value.is_some(){format!(" {unit}")}else{"".into()});
      let mut entity=entity_with_context(format!("{}-{}",dataset_kind,time.replace([' ',':'],"-")),plugin_id,context,timestamp,label);
      entity.latitude=lat;entity.longitude=lon;
      let mut properties=shared_correlation_properties(context);
      properties.insert("newsCategory".into(),json!("port-water-environment"));
      properties.insert("publisher".into(),json!("NOAA Center for Operational Oceanographic Products and Services"));
      properties.insert("stationId".into(),as_string(metadata.get("id")).map(Value::from).unwrap_or(Value::Null));
      properties.insert("stationName".into(),json!(station));
      properties.insert("datasetKind".into(),json!(dataset_kind));
      properties.insert("observedValue".into(),value.map(Value::from).unwrap_or(Value::Null));
      properties.insert("observedUnit".into(),json!(unit));
      properties.insert("quality".into(),quality.map(Value::from).unwrap_or(Value::Null));
      properties.insert("flags".into(),flags.map(Value::from).unwrap_or(Value::Null));
      properties.insert("sigma".into(),sigma.map(Value::from).unwrap_or(Value::Null));
      properties.insert("speed".into(),speed.map(Value::from).unwrap_or(Value::Null));
      properties.insert("directionDegrees".into(),direction.map(Value::from).unwrap_or(Value::Null));
      properties.insert("gust".into(),gust.map(Value::from).unwrap_or(Value::Null));
      properties.insert("geographicMeaning".into(),json!("Exact NOAA station latitude/longitude for port, coastal-infrastructure, shipping, flood and maritime-logistics environmental monitoring."));
      properties.insert("primaryValue".into(),value.map(Value::from).unwrap_or(Value::Null));
      properties.insert("primaryUnit".into(),json!(unit));
      let mut key_levels=vec![json!({"name":"latest observed value","price":value,"type":"environmental-observation"})];
      if dataset_kind=="water-level" {
        if let Some(threshold)=flood_review_threshold {
          key_levels.push(json!({"name":"station-specific flood review threshold","price":threshold,"type":"port-flood-threshold"}));
        }
      }
      key_levels.extend([
        json!({"name":"gale wind threshold","price":34.0,"type":"marine-wind-threshold"}),
        json!({"name":"storm-force wind threshold","price":48.0,"type":"marine-wind-threshold"})
      ]);
      properties.insert("keyLevels".into(),json!(key_levels));
      properties.insert("marketStructureAnalysis".into(),json!({"alias":"MSA","method":"NOAA port/coastal environmental analysis using latest observed water/marine conditions, station quality flags, port-access disruption, coastal flood exposure, shipping delays and weather correlations.","datasetKind":dataset_kind,"observedValue":value,"station":station}));
      if let Some(existing)=properties.get("correlationKeys").and_then(Value::as_array).cloned(){let mut keys=existing;keys.extend([json!("port-conditions"),json!("shipping-risk"),json!("coastal-infrastructure")]);keys.sort_by(|a,b|a.as_str().cmp(&b.as_str()));keys.dedup();properties.insert("correlationKeys".into(),json!(keys));}
      entity.properties=properties;Some(entity)
    }).collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    fn ctx() -> SourceContext {
        SourceContext {
            latitude: 0.0,
            longitude: 0.0,
            anchor_label: "Port".into(),
            theme: "port-water".into(),
            asset_class: "shipping".into(),
            keywords: vec![],
            related_layers: vec![],
        }
    }
    #[test]
    fn parses() {
        let p = json!({"metadata":{"id":"1","name":"Test","lat":"1.0","lon":"2.0"},"data":[{"t":"2026-11-29 15:06","v":"4.7","s":"0.1","q":"p"}]});
        let rows = parse_noaa_coops(&p, "earth.test", &ctx(), "water-level", 10, Some(7.0));
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].latitude, 1.0);
        assert_eq!(rows[0].timestamp.to_rfc3339(), "2026-11-29T15:06:00+00:00");
    }
}
