use crate::support::valid_coordinates;
use crate::yahoo::{entity_with_context, shared_correlation_properties, SourceContext};
use chrono::{DateTime, FixedOffset, NaiveDateTime, TimeZone, Utc};
use serde_json::{json, Value};
use std::collections::HashMap;
use wwv_core::GeoEntity;

fn number(value: Option<&Value>) -> Option<f64> {
    match value? {
        Value::String(raw) => raw.replace(',', "").parse::<f64>().ok(),
        Value::Number(number) => number.as_f64(),
        _ => None,
    }
    .filter(|number| number.is_finite())
}

fn slug(value: &str) -> String {
    value
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect::<String>()
        .split('-')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("-")
        .to_ascii_lowercase()
}

fn parse_interval(value: &str) -> Option<DateTime<Utc>> {
    let naive = NaiveDateTime::parse_from_str(value, "%Y-%m-%d %l:%M:%S %p")
        .or_else(|_| NaiveDateTime::parse_from_str(value, "%Y-%m-%d %I:%M:%S %p"))
        .ok()?;
    let eastern_standard = FixedOffset::west_opt(5 * 60 * 60)?;
    eastern_standard
        .from_local_datetime(&naive)
        .single()
        .map(|timestamp| timestamp.with_timezone(&Utc))
}

fn operating_state(category: &str, generation: f64) -> &'static str {
    if category == "Battery Storage" {
        if generation > 0.0 {
            "discharging"
        } else if generation < 0.0 {
            "charging"
        } else {
            "idle"
        }
    } else if category == "Imports" {
        if generation > 0.0 {
            "importing"
        } else if generation < 0.0 {
            "exporting"
        } else {
            "no-flow"
        }
    } else if generation > 0.0 {
        "generating"
    } else if generation < 0.0 {
        "net-consuming"
    } else {
        "no-output"
    }
}

pub fn parse_miso_generation_mix(
    bytes: &[u8],
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
) -> Vec<GeoEntity> {
    if !valid_coordinates(context.latitude, context.longitude) {
        return vec![];
    }
    let Ok(payload) = serde_json::from_slice::<Value>(bytes) else {
        return vec![];
    };
    let rows = payload
        .get("Fuel")
        .and_then(|fuel| fuel.get("Type"))
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut fuels: HashMap<String, Vec<(DateTime<Utc>, f64)>> = HashMap::new();
    let mut total_by_time: HashMap<DateTime<Utc>, f64> = HashMap::new();
    for row in rows {
        let Some(category) = row.get("CATEGORY").and_then(Value::as_str) else {
            continue;
        };
        let Some(generation) = number(row.get("ACT")) else {
            continue;
        };
        let Some(timestamp) = row
            .get("INTERVALEST")
            .and_then(Value::as_str)
            .and_then(parse_interval)
        else {
            continue;
        };
        *total_by_time.entry(timestamp).or_insert(0.0) += generation;
        fuels
            .entry(category.to_owned())
            .or_default()
            .push((timestamp, generation));
    }
    let mut categories = fuels.keys().cloned().collect::<Vec<_>>();
    categories.sort();
    let mut entities = Vec::new();
    for category in categories {
        let Some(rows) = fuels.get_mut(&category) else {
            continue;
        };
        rows.sort_by_key(|(timestamp, _)| *timestamp);
        rows.dedup_by_key(|(timestamp, _)| *timestamp);
        let Some((latest_timestamp, latest_generation)) = rows.last().copied() else {
            continue;
        };
        let first_generation = rows
            .first()
            .map(|(_, generation)| *generation)
            .unwrap_or(latest_generation);
        let values = rows
            .iter()
            .map(|(_, generation)| *generation)
            .collect::<Vec<_>>();
        let day_low = values.iter().copied().reduce(f64::min);
        let day_high = values.iter().copied().reduce(f64::max);
        let day_midpoint = day_low.zip(day_high).map(|(low, high)| (low + high) / 2.0);
        let day_range = day_low.zip(day_high).map(|(low, high)| high - low);
        let day_average =
            (!values.is_empty()).then_some(values.iter().sum::<f64>() / values.len() as f64);
        let range_position = day_low
            .zip(day_range)
            .and_then(|(low, range)| (range > 0.0).then_some((latest_generation - low) / range));
        let generation_change = latest_generation - first_generation;
        let generation_change_pct =
            (first_generation != 0.0).then_some(generation_change / first_generation.abs());
        let trend_state = if rows.len() < 3 {
            "insufficient-history"
        } else if range_position.is_some_and(|position| position > 0.75) && generation_change > 0.0
        {
            "output-strengthening"
        } else if range_position.is_some_and(|position| position < 0.25) && generation_change < 0.0
        {
            "output-weakening"
        } else if day_range.is_some_and(|range| generation_change.abs() <= range * 0.15) {
            "range-bound"
        } else if generation_change > 0.0 {
            "output-recovering"
        } else {
            "output-fading"
        };
        let total_generation = total_by_time.get(&latest_timestamp).copied();
        let share_pct = total_generation
            .and_then(|total| (total != 0.0).then_some(latest_generation / total * 100.0));
        let mut entity = entity_with_context(
            slug(&category),
            plugin_id,
            context,
            latest_timestamp,
            format!("MISO {category} Generation"),
        );
        let mut properties = shared_correlation_properties(context);
        properties.insert("newsCategory".into(), json!("power-generation-mix"));
        properties.insert("market".into(), json!("MISO electricity generation mix"));
        properties.insert("fuelCategory".into(), json!(category));
        properties.insert(
            "operatingState".into(),
            json!(operating_state(&category, latest_generation)),
        );
        properties.insert("currentGenerationMw".into(), json!(latest_generation));
        properties.insert("generationUnit".into(), json!("MW"));
        properties.insert("totalGenerationMw".into(), json!(total_generation));
        properties.insert("shareOfGenerationPct".into(), json!(share_pct));
        properties.insert(
            "operatingDayOpenGenerationMw".into(),
            json!(first_generation),
        );
        properties.insert("operatingDayLowGenerationMw".into(), json!(day_low));
        properties.insert("operatingDayHighGenerationMw".into(), json!(day_high));
        properties.insert("operatingDayAverageGenerationMw".into(), json!(day_average));
        properties.insert("generationChangeMw".into(), json!(generation_change));
        properties.insert("generationChangePct".into(), json!(generation_change_pct));
        properties.insert("operatingDayRangePosition".into(), json!(range_position));
        properties.insert("observationCount".into(), json!(rows.len()));
        properties.insert(
            "keyLevels".into(),
            json!([
                {"type":"operating-day-low","label":"Operating-day low generation","value":day_low,"unit":"MW"},
                {"type":"operating-day-midpoint","label":"Operating-day midpoint generation","value":day_midpoint,"unit":"MW"},
                {"type":"operating-day-average","label":"Operating-day average generation","value":day_average,"unit":"MW"},
                {"type":"latest-generation","label":"Latest generation","value":latest_generation,"unit":"MW"},
                {"type":"operating-day-high","label":"Operating-day high generation","value":day_high,"unit":"MW"}
            ]),
        );
        properties.insert(
            "marketStructureAnalysis".into(),
            json!({
                "alias":"MSA",
                "scope":"MISO current-day fuel-mix generation",
                "trendState":trend_state,
                "supportLevel":day_low,
                "resistanceLevel":day_high,
                "midpointLevel":day_midpoint,
                "rangePosition":range_position,
                "generationChangeMw":generation_change,
                "generationChangePct":generation_change_pct,
                "interpretation":"MISO fuel mix exposes gas/coal generation demand, renewable output stress, imports, and battery dispatch that drive power prices and energy-market news correlation."
            }),
        );
        properties.insert(
            "timestampMeaning".into(),
            json!("MISO fuel-mix interval time labelled EST and interpreted as fixed Eastern Standard Time, converted to UTC."),
        );
        properties.insert("locationName".into(), json!(context.anchor_label));
        properties.insert("locationType".into(), json!("power-generation-fleet"));
        properties.insert("isEventLocation".into(), json!(false));
        properties.insert(
            "geographicMeaning".into(),
            json!("Entities are anchored to the MISO Midwest market centroid; generation is system-aggregated by fuel category rather than plant-level geography."),
        );
        if let Some(keys) = properties
            .get("correlationKeys")
            .and_then(Value::as_array)
            .cloned()
        {
            let mut keys = keys;
            keys.push(json!("energy:miso-generation"));
            keys.push(json!(format!("power-fuel:{}", slug(&category))));
            keys.push(json!("market:us-energy"));
            if category == "Natural Gas" {
                keys.push(json!("commodity:natural-gas"));
            }
            properties.insert("correlationKeys".into(), json!(keys));
        }
        entity.properties = properties;
        entities.push(entity);
    }
    entities.truncate(limit);
    entities
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx() -> SourceContext {
        SourceContext {
            latitude: 41.878,
            longitude: -87.630,
            anchor_label: "MISO Midwest".into(),
            theme: "power-markets".into(),
            asset_class: "energy".into(),
            keywords: vec![],
            related_layers: vec![],
        }
    }

    #[test]
    fn parses_fuel_mix_levels_states_and_fixed_est() {
        let data = br#"{"Fuel":{"Type":[
            {"INTERVALEST":"2026-11-28 12:00:00 AM","CATEGORY":"Natural Gas","ACT":"100"},
            {"INTERVALEST":"2026-11-28 1:45:00 PM","CATEGORY":"Natural Gas","ACT":"130"},
            {"INTERVALEST":"2026-11-28 12:00:00 AM","CATEGORY":"Battery Storage","ACT":"-10"},
            {"INTERVALEST":"2026-11-28 1:45:00 PM","CATEGORY":"Battery Storage","ACT":"20"}
        ]}}"#;
        let entities = parse_miso_generation_mix(data, "test", &ctx(), 10);
        assert_eq!(entities.len(), 2);
        let gas = entities
            .iter()
            .find(|entity| entity.properties["fuelCategory"] == json!("Natural Gas"))
            .unwrap();
        assert_eq!(gas.properties["currentGenerationMw"], json!(130.0));
        assert_eq!(gas.properties["operatingDayLowGenerationMw"], json!(100.0));
        assert_eq!(
            gas.properties["shareOfGenerationPct"],
            json!(130.0 / 150.0 * 100.0)
        );
        assert_eq!(gas.timestamp.to_rfc3339(), "2026-11-28T18:45:00+00:00");
        let battery = entities
            .iter()
            .find(|entity| entity.properties["fuelCategory"] == json!("Battery Storage"))
            .unwrap();
        assert_eq!(battery.properties["operatingState"], json!("discharging"));
    }
}
