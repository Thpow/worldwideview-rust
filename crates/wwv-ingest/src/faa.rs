use crate::support::{as_f64, as_string, parse_timestamp_str};
use crate::yahoo::{entity_with_context, shared_correlation_properties, SourceContext};
use chrono::Utc;
use serde_json::{json, Map, Value};
use wwv_core::GeoEntity;

fn text(value: Option<&Value>) -> Option<String> {
    as_string(value)
}

fn number(row: &Value, key: &str) -> Option<f64> {
    as_f64(row.get(key))
}

fn insert_text(properties: &mut Map<String, Value>, row: &Value, source: &str, target: &str) {
    if let Some(value) = text(row.get(source)) {
        properties.insert(target.into(), json!(value));
    }
}

fn insert_number(properties: &mut Map<String, Value>, row: &Value, source: &str, target: &str) {
    if let Some(value) = number(row, source) {
        properties.insert(target.into(), json!(value));
    }
}

fn add_keys(properties: &mut Map<String, Value>, extra: &[String]) {
    if let Some(keys) = properties
        .get("correlationKeys")
        .and_then(Value::as_array)
        .cloned()
    {
        let mut keys = keys;
        keys.extend(extra.iter().map(|key| json!(key)));
        keys.sort_by(|a, b| a.as_str().cmp(&b.as_str()));
        keys.dedup();
        properties.insert("correlationKeys".into(), json!(keys));
    }
}

fn event_parts(kind: &str) -> &'static str {
    match kind {
        "ground-stops" => "groundStop",
        "ground-delays" => "groundDelay",
        "airport-closures" => "airportClosure",
        "arrival-delays" => "arrivalDelay",
        "departure-delays" => "departureDelay",
        "deicing" => "deicing",
        "runway-config" => "airportConfig",
        "freeform-notams" => "freeForm",
        _ => "all",
    }
}

fn event_time(event: &Value) -> Option<chrono::DateTime<Utc>> {
    for key in [
        "updatedAt",
        "updateTime",
        "sourceTimeStamp",
        "eventTime",
        "createdAt",
        "issuedDate",
        "startTime",
    ] {
        if let Some(timestamp) = text(event.get(key)).and_then(|value| parse_timestamp_str(&value))
        {
            return Some(timestamp);
        }
    }
    None
}

fn event_type_name(field: &str) -> &'static str {
    match field {
        "groundStop" => "ground stop",
        "groundDelay" => "ground delay program",
        "airportClosure" => "airport closure",
        "arrivalDelay" => "arrival delay",
        "departureDelay" => "departure delay",
        "deicing" => "deicing operations",
        "airportConfig" => "runway configuration",
        "freeForm" => "free-form NOTAM",
        _ => "airport event",
    }
}

pub fn parse_faa_airport_events(
    payload: &Value,
    plugin_id: &str,
    context: &SourceContext,
    event_kind: &str,
    limit: usize,
) -> Vec<GeoEntity> {
    let Some(airports) = payload.as_array() else {
        return vec![];
    };
    let wanted = event_parts(event_kind);
    let mut entities = Vec::new();
    for airport in airports {
        let fields: Vec<&str> = if wanted == "all" {
            vec![
                "groundStop",
                "groundDelay",
                "airportClosure",
                "arrivalDelay",
                "departureDelay",
                "deicing",
                "freeForm",
                "airportConfig",
            ]
        } else {
            vec![wanted]
        };
        for field in fields {
            let Some(event) = airport.get(field).filter(|value| !value.is_null()) else {
                continue;
            };
            let airport_id = text(airport.get("airportId")).unwrap_or_else(|| "UNK".into());
            let airport_name =
                text(airport.get("airportLongName")).unwrap_or_else(|| airport_id.clone());
            let Some(latitude) =
                text(airport.get("latitude")).and_then(|value| value.parse::<f64>().ok())
            else {
                continue;
            };
            let Some(longitude) =
                text(airport.get("longitude")).and_then(|value| value.parse::<f64>().ok())
            else {
                continue;
            };
            let event_name = event_type_name(field);
            let event_id = text(event.get("id")).unwrap_or_else(|| format!("{airport_id}-{field}"));
            let timestamp = event_time(event).unwrap_or_else(Utc::now);
            let mut entity = entity_with_context(
                format!("{airport_id}-{field}-{event_id}"),
                plugin_id,
                context,
                timestamp,
                format!("{airport_id} {event_name} — {airport_name}"),
            );
            entity.latitude = latitude;
            entity.longitude = longitude;
            let mut properties = shared_correlation_properties(context);
            properties.insert("newsCategory".into(), json!("aviation-flow-disruption"));
            properties.insert(
                "publisher".into(),
                json!("Federal Aviation Administration NAS Status"),
            );
            properties.insert("airportId".into(), json!(airport_id));
            properties.insert("airportName".into(), json!(airport_name));
            properties.insert("eventType".into(), json!(event_name));
            insert_text(&mut properties, event, "reason", "reason");
            insert_text(
                &mut properties,
                event,
                "impactingCondition",
                "impactingCondition",
            );
            insert_text(&mut properties, event, "simpleText", "notamText");
            insert_text(&mut properties, event, "text", "restrictionText");
            insert_text(&mut properties, event, "startTime", "startTime");
            insert_text(&mut properties, event, "endTime", "endTime");
            insert_text(&mut properties, event, "advisoryUrl", "link");
            insert_text(&mut properties, event, "center", "atcCenter");
            insert_text(
                &mut properties,
                event,
                "arrivalRunwayConfig",
                "arrivalRunwayConfig",
            );
            insert_text(
                &mut properties,
                event,
                "departureRunwayConfig",
                "departureRunwayConfig",
            );
            insert_number(&mut properties, event, "avgDelay", "averageDelayMinutes");
            insert_number(&mut properties, event, "maxDelay", "maximumDelayMinutes");
            insert_number(
                &mut properties,
                event,
                "averageDelay",
                "averageDelayMinutes",
            );
            insert_number(&mut properties, event, "arrivalRate", "arrivalRate");
            if let Some(delay) = event.get("arrivalDeparture") {
                insert_text(&mut properties, delay, "type", "delayDirection");
                insert_text(&mut properties, delay, "min", "minimumDelay");
                insert_text(&mut properties, delay, "max", "maximumDelay");
                insert_text(&mut properties, delay, "trend", "delayTrend");
            }
            if let Some(facilities) = event.get("includedFacilities").and_then(Value::as_array) {
                properties.insert("includedFacilities".into(), json!(facilities));
                properties.insert("includedFacilityCount".into(), json!(facilities.len()));
            }
            let primary = number(event, "avgDelay")
                .or_else(|| number(event, "averageDelay"))
                .or_else(|| number(event, "maxDelay"))
                .or_else(|| number(event, "arrivalRate"));
            let unit = if field == "airportConfig" {
                "arrivals per hour"
            } else {
                "minutes"
            };
            properties.insert(
                "primaryValue".into(),
                primary.map(Value::from).unwrap_or(Value::Null),
            );
            properties.insert("primaryUnit".into(), json!(unit));
            properties.insert("keyLevels".into(), json!([
                {"name": "observed airport-flow value", "price": primary, "type": "observation"},
                {"name": "15-minute minor delay threshold", "price": 15.0, "type": "delay-threshold"},
                {"name": "45-minute significant delay threshold", "price": 45.0, "type": "delay-threshold"},
                {"name": "90-minute severe delay threshold", "price": 90.0, "type": "delay-threshold"}
            ]));
            properties.insert("marketStructureAnalysis".into(), json!({
                "alias": "MSA",
                "method": "Airport-flow disruption analysis using event type, delay minutes/trend, runway configuration, arrival rate, facility scope, NOTAM restrictions, and air-cargo/passenger logistics correlations.",
                "eventType": event_name,
                "primaryValue": primary,
                "primaryUnit": unit
            }));
            add_keys(
                &mut properties,
                &[
                    "aviation-logistics".into(),
                    format!("airport:{}", airport_id.to_ascii_lowercase()),
                    format!("event:{}", field.to_ascii_lowercase()),
                ],
            );
            entity.properties = properties;
            entities.push(entity);
            if entities.len() >= limit {
                return entities;
            }
        }
    }
    entities
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_ground_delay_program() {
        let payload = json!([{
            "airportId":"SFO","airportLongName":"San Francisco International","latitude":"37.6190","longitude":"-122.3748",
            "groundDelay":{"id":"abc","updatedAt":"2026-11-29T14:10:14Z","impactingCondition":"wind","avgDelay":96.0,"maxDelay":213}
        }]);
        let context = SourceContext {
            latitude: 37.6,
            longitude: -122.4,
            anchor_label: "US airspace".into(),
            theme: "aviation-logistics".into(),
            asset_class: "transportation".into(),
            keywords: vec![],
            related_layers: vec![],
        };
        let rows = parse_faa_airport_events(&payload, "earth.test", &context, "ground-delays", 10);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].properties["averageDelayMinutes"], json!(96.0));
    }
}
