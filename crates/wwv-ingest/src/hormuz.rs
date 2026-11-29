use crate::support::{as_f64, parse_timestamp_str};
use crate::yahoo::{entity_with_context, shared_correlation_properties, SourceContext};
use chrono::Utc;
use serde_json::{json, Value};
use wwv_core::GeoEntity;

fn text(value: Option<&Value>) -> Option<String> {
    value
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}

fn slug(value: &str) -> String {
    value
        .to_ascii_lowercase()
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() {
                character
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

pub fn parse_hormuz_crossings(
    payload: &Value,
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
) -> Vec<GeoEntity> {
    let Some(crossings) = payload.as_array() else {
        return vec![];
    };
    crossings
        .iter()
        .take(limit)
        .filter_map(|crossing| {
            let crossing_id = as_f64(crossing.get("crossing_id"))? as u64;
            let ship_name = text(crossing.get("ship_name")).unwrap_or_else(|| "Unknown vessel".into());
            let direction = text(crossing.get("direction")).unwrap_or_else(|| "unknown".into());
            let timestamp = text(crossing.get("detected_at"))
                .and_then(|value| parse_timestamp_str(&value))
                .unwrap_or_else(Utc::now);
            let id = format!("crossing-{crossing_id}");
            let label = format!("{ship_name} — {direction} Hormuz transit");
            let mut entity = entity_with_context(id, plugin_id, context, timestamp, label);
            let (latitude, longitude, chokepoint_side) = match direction.as_str() {
                "inbound" => (26.72, 56.38, "Persian Gulf side"),
                "outbound" => (25.96, 56.93, "Gulf of Oman side"),
                _ => (26.566, 56.25, "central chokepoint"),
            };
            entity.latitude = latitude;
            entity.longitude = longitude;

            let ship_category = text(crossing.get("ship_category")).unwrap_or_else(|| "unknown".into());
            let flag = text(crossing.get("flag")).unwrap_or_default();
            let destination = text(crossing.get("destination")).unwrap_or_default();
            let transit_path = text(crossing.get("transit_path")).unwrap_or_else(|| "unidentified".into());
            let first_seen_zone = text(crossing.get("first_seen_zone")).unwrap_or_default();
            let last_seen_zone = text(crossing.get("last_seen_zone")).unwrap_or_default();
            let gap_hours = as_f64(crossing.get("gap_hours"));
            let dwt = as_f64(crossing.get("dwt"));
            let length = as_f64(crossing.get("length"));

            let mut properties = shared_correlation_properties(context);
            properties.insert("newsCategory".into(), json!("maritime-chokepoint-transit"));
            properties.insert("publisher".into(), json!("Strait of Hormuz Ship Monitor"));
            properties.insert("eventType".into(), json!("strait-transit-crossing"));
            properties.insert("crossingId".into(), json!(crossing_id));
            properties.insert("shipName".into(), json!(ship_name));
            properties.insert("mmsi".into(), text(crossing.get("mmsi")).map(Value::from).unwrap_or(Value::Null));
            properties.insert("aisMmsi".into(), text(crossing.get("ais_mmsi")).map(Value::from).unwrap_or(Value::Null));
            properties.insert("direction".into(), json!(direction));
            properties.insert("flowSignal".into(), json!(if direction == "inbound" { "into Persian Gulf" } else if direction == "outbound" { "toward Gulf of Oman" } else { "unclassified" }));
            properties.insert("firstSeenZone".into(), json!(first_seen_zone));
            properties.insert("lastSeenZone".into(), json!(last_seen_zone));
            properties.insert("gapHours".into(), gap_hours.map(Value::from).unwrap_or(Value::Null));
            properties.insert("deadweightTonnage".into(), dwt.map(Value::from).unwrap_or(Value::Null));
            properties.insert("vesselLengthMeters".into(), length.map(Value::from).unwrap_or(Value::Null));
            properties.insert("flag".into(), json!(flag));
            properties.insert("destination".into(), json!(destination));
            properties.insert("shipCategory".into(), json!(ship_category));
            properties.insert("shipType".into(), as_f64(crossing.get("ship_type")).map(Value::from).unwrap_or(Value::Null));
            properties.insert("transitPath".into(), json!(transit_path));
            properties.insert("isEventLocation".into(), json!(false));
            properties.insert("geographicMeaning".into(), json!(format!(
                "Approximate {chokepoint_side} anchor inferred from the crossing direction and zone sequence; this is a transit event, not a live AIS position."
            )));
            properties.insert("keyLevels".into(), json!([
                {"name": "observed deadweight tonnage", "price": dwt, "type": "vessel-capacity"},
                {"name": "observed vessel length", "price": length, "type": "vessel-size"},
                {"name": "zone-transition gap hours", "price": gap_hours, "type": "flow-timing"},
                {"name": "12-hour transit monitoring threshold", "price": 12.0, "type": "flow-timing-threshold"},
                {"name": "24-hour disruption escalation threshold", "price": 24.0, "type": "flow-risk-threshold"}
            ]));
            properties.insert("marketStructureAnalysis".into(), json!({
                "alias": "MSA",
                "method": "Directional Hormuz transit event analysis using zone sequence, crossing gap, vessel class, tonnage, destination, and chokepoint energy-logistics correlations.",
                "direction": direction,
                "gapHours": gap_hours,
                "deadweightTonnage": dwt,
                "shipCategory": ship_category,
                "transitPath": transit_path
            }));
            if let Some(keys) = properties.get("correlationKeys").and_then(Value::as_array).cloned() {
                let mut keys = keys;
                keys.push(json!("hormuz-transit"));
                keys.push(json!("maritime-chokepoint"));
                keys.push(json!(format!("direction:{}", slug(&direction))));
                if !flag.is_empty() {
                    keys.push(json!(format!("flag:{}", flag.to_ascii_lowercase())));
                }
                if ship_category != "unknown" {
                    keys.push(json!(format!("vessel-category:{}", slug(&ship_category))));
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
    fn parses_directional_crossing_event() {
        let payload = json!([{
            "crossing_id": 10060,
            "ship_name": "MUSTAFA J",
            "direction": "inbound",
            "detected_at": "2026-11-29T12:31:19.535366+00:00",
            "first_seen_zone": "gulf_of_oman",
            "last_seen_zone": "persian_gulf",
            "gap_hours": 11.0,
            "dwt": 26467.0,
            "length": 168.0,
            "ship_category": "Bulk Carrier",
            "flag": "PW",
            "destination": "SADMM"
        }]);
        let context = SourceContext {
            latitude: 26.566,
            longitude: 56.25,
            anchor_label: "Strait of Hormuz".into(),
            theme: "maritime-chokepoints".into(),
            asset_class: "energy-logistics".into(),
            keywords: vec![],
            related_layers: vec![],
        };
        let entities = parse_hormuz_crossings(&payload, "earth.test", &context, 10);
        assert_eq!(entities.len(), 1);
        assert_eq!(entities[0].latitude, 26.72);
        assert_eq!(entities[0].properties["direction"], json!("inbound"));
        assert_eq!(entities[0].properties["deadweightTonnage"], json!(26467.0));
    }
}
