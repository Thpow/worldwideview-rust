use crate::support::valid_coordinates;
use crate::yahoo::{entity_with_context, shared_correlation_properties, SourceContext};
use chrono::{DateTime, NaiveDateTime, TimeZone, Utc};
use chrono_tz::America::New_York;
use serde_json::{json, Value};
use std::collections::HashMap;
use wwv_core::GeoEntity;

fn number(value: Option<&str>) -> Option<f64> {
    value?.trim().parse().ok()
}

fn parse_time(value: Option<&str>, occurrence: usize) -> Option<DateTime<Utc>> {
    let value = value?.trim();
    let naive = NaiveDateTime::parse_from_str(value, "%m/%d/%Y %H:%M:%S")
        .or_else(|_| NaiveDateTime::parse_from_str(value, "%m/%d/%Y %H:%M"))
        .ok()?;
    match New_York.from_local_datetime(&naive) {
        chrono::LocalResult::Single(timestamp) => Some(timestamp.with_timezone(&Utc)),
        chrono::LocalResult::Ambiguous(first, second) => {
            Some((if occurrence == 0 { first } else { second }).with_timezone(&Utc))
        }
        chrono::LocalResult::None => None,
    }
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

fn is_internal_zone(zone: &str) -> bool {
    matches!(
        zone,
        "WEST"
            | "GENESE"
            | "CENTRL"
            | "NORTH"
            | "MHK VL"
            | "CAPITL"
            | "HUD VL"
            | "MILLWD"
            | "DUNWOD"
            | "N.Y.C."
            | "LONGIL"
    )
}

fn zone_profile(zone: &str, context: &SourceContext) -> (String, String, f64, f64, bool) {
    let (display, location, latitude, longitude, internal) = match zone {
        "WEST" => (
            "West Zone",
            "Western New York power zone",
            42.88,
            -78.85,
            true,
        ),
        "GENESE" => (
            "Genesee Zone",
            "Genesee/Rochester power zone",
            43.16,
            -77.61,
            true,
        ),
        "CENTRL" => (
            "Central Zone",
            "Central New York power zone",
            43.05,
            -76.15,
            true,
        ),
        "NORTH" => (
            "North Zone",
            "Northern New York power zone",
            44.7,
            -73.45,
            true,
        ),
        "MHK VL" => (
            "Mohawk Valley Zone",
            "Mohawk Valley power zone",
            43.1,
            -75.23,
            true,
        ),
        "CAPITL" => (
            "Capital Zone",
            "Capital District power zone",
            42.65,
            -73.76,
            true,
        ),
        "HUD VL" => (
            "Hudson Valley Zone",
            "Hudson Valley power zone",
            41.7,
            -73.93,
            true,
        ),
        "MILLWD" => (
            "Millwood Zone",
            "Millwood/Westchester power zone",
            41.2,
            -73.8,
            true,
        ),
        "DUNWOD" => (
            "Dunwoodie Zone",
            "Dunwoodie power zone",
            40.96,
            -73.85,
            true,
        ),
        "N.Y.C." => (
            "New York City Zone",
            "New York City power zone",
            40.71,
            -74.0,
            true,
        ),
        "LONGIL" => (
            "Long Island Zone",
            "Long Island power zone",
            40.82,
            -73.1,
            true,
        ),
        "H Q" => (
            "Hydro-Québec Interface",
            "Hydro-Québec external interface",
            45.5,
            -73.6,
            false,
        ),
        "NPX" => (
            "New England Interface",
            "New England external interface",
            42.36,
            -71.06,
            false,
        ),
        "O H" => (
            "Ontario Interface",
            "Ontario external interface",
            43.65,
            -79.38,
            false,
        ),
        "PJM" => (
            "PJM Interface",
            "PJM external interface",
            40.0,
            -75.5,
            false,
        ),
        _ => {
            return (
                format!("NYISO {zone} Real-Time LBMP"),
                format!("{zone} NYISO pricing location"),
                context.latitude,
                context.longitude,
                false,
            )
        }
    };
    (
        format!("NYISO {display} Real-Time LBMP"),
        location.into(),
        latitude,
        longitude,
        internal,
    )
}

#[derive(Default)]
struct ZoneObservation {
    ptid: String,
    latest_time: Option<DateTime<Utc>>,
    latest_price: Option<f64>,
    loss: Option<f64>,
    congestion: Option<f64>,
    history: Vec<(DateTime<Utc>, f64)>,
}

pub fn parse_nyiso_lbmp(
    bytes: &[u8],
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
) -> Vec<GeoEntity> {
    if !valid_coordinates(context.latitude, context.longitude) {
        return vec![];
    }
    let mut reader = csv::ReaderBuilder::new().flexible(true).from_reader(bytes);
    let mut zones: HashMap<String, ZoneObservation> = HashMap::new();
    let mut local_time_occurrences: HashMap<(String, String), usize> = HashMap::new();
    for row in reader.records().flatten() {
        let occurrence_key = (
            row.get(1).unwrap_or_default().to_owned(),
            row.get(0).unwrap_or_default().to_owned(),
        );
        let occurrence = {
            let count = local_time_occurrences.entry(occurrence_key).or_insert(0);
            let occurrence = *count;
            *count += 1;
            occurrence
        };
        let timestamp = parse_time(row.get(0), occurrence);
        let zone = row.get(1).unwrap_or("").trim();
        let price = number(row.get(3));
        if zone.is_empty() {
            continue;
        }
        let (Some(timestamp), Some(price)) = (timestamp, price) else {
            continue;
        };
        let observation = zones.entry(zone.to_owned()).or_default();
        observation.ptid = row.get(2).unwrap_or_default().to_owned();
        observation.history.push((timestamp, price));
        if observation
            .latest_time
            .is_none_or(|existing| timestamp >= existing)
        {
            observation.latest_time = Some(timestamp);
            observation.latest_price = Some(price);
            observation.loss = number(row.get(4));
            observation.congestion = number(row.get(5));
        }
    }
    let system_min = nodes_min(&zones);
    let system_max = nodes_max(&zones);
    let system_spread = system_min.zip(system_max).map(|(low, high)| high - low);
    let mut zone_names = zones.keys().cloned().collect::<Vec<_>>();
    zone_names.sort();
    let mut entities = Vec::new();
    for zone in zone_names {
        let Some(observation) = zones.get_mut(&zone) else {
            continue;
        };
        let (Some(timestamp), Some(latest_price)) =
            (observation.latest_time, observation.latest_price)
        else {
            continue;
        };
        observation.history.sort_by_key(|(time, _)| *time);
        observation.history.dedup_by_key(|(time, _)| *time);
        let prices = observation
            .history
            .iter()
            .map(|(_, price)| *price)
            .collect::<Vec<_>>();
        let Some(first_price) = prices.first().copied() else {
            continue;
        };
        let day_low = prices.iter().copied().fold(f64::INFINITY, f64::min);
        let day_high = prices.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let day_average = prices.iter().sum::<f64>() / prices.len() as f64;
        let day_midpoint = (day_low + day_high) / 2.0;
        let day_range = day_high - day_low;
        let range_position = (day_range > 0.0).then_some((latest_price - day_low) / day_range);
        let price_change = latest_price - first_price;
        let price_change_pct = (first_price != 0.0).then_some(price_change / first_price);
        let trend_state = if prices.len() < 3 {
            "insufficient-history"
        } else if range_position.is_some_and(|position| position > 0.75) && price_change > 0.0 {
            "price-strengthening"
        } else if range_position.is_some_and(|position| position < 0.25) && price_change < 0.0 {
            "price-weakening"
        } else if price_change.abs() <= day_range * 0.15 {
            "range-bound"
        } else if price_change > 0.0 {
            "price-recovering"
        } else {
            "price-fading"
        };
        let congestion_state = match observation.congestion {
            Some(value) if value > 2.0 => "positive-congestion",
            Some(value) if value < -2.0 => "negative-congestion",
            Some(_) => "low-congestion",
            None => "unknown",
        };
        let implied_energy_price = observation
            .loss
            .zip(observation.congestion)
            .map(|(loss, congestion)| latest_price - loss + congestion);
        let spread_position = system_min
            .zip(system_max)
            .and_then(|(low, high)| (high > low).then_some((latest_price - low) / (high - low)));
        let (label, location_name, latitude, longitude, internal) = zone_profile(&zone, context);
        let mut entity = entity_with_context(
            format!("ptid-{}", observation.ptid),
            plugin_id,
            context,
            timestamp,
            label,
        );
        entity.latitude = latitude;
        entity.longitude = longitude;
        let local_date = timestamp.with_timezone(&New_York).date_naive().to_string();
        let mut properties = shared_correlation_properties(context);
        properties.insert("newsCategory".into(), json!("power-market-price"));
        properties.insert("market".into(), json!("NYISO real-time market"));
        properties.insert("zone".into(), json!(zone));
        properties.insert("ptid".into(), json!(observation.ptid));
        properties.insert("operatingDate".into(), json!(local_date));
        properties.insert("currentLbmp".into(), json!(latest_price));
        properties.insert("marginalLossPrice".into(), json!(observation.loss));
        properties.insert(
            "marginalCongestionPrice".into(),
            json!(observation.congestion),
        );
        properties.insert("impliedEnergyPrice".into(), json!(implied_energy_price));
        properties.insert("priceUnit".into(), json!("USD/MWh"));
        properties.insert("isInternalZone".into(), json!(internal));
        properties.insert("nyisoSystemMinLbmp".into(), json!(system_min));
        properties.insert("nyisoSystemMaxLbmp".into(), json!(system_max));
        properties.insert("nyisoSystemSpread".into(), json!(system_spread));
        properties.insert("nyisoSystemSpreadPosition".into(), json!(spread_position));
        properties.insert("easternDayOpenPrice".into(), json!(first_price));
        properties.insert("easternDayLow".into(), json!(day_low));
        properties.insert("easternDayHigh".into(), json!(day_high));
        properties.insert("easternDayAverage".into(), json!(day_average));
        properties.insert("priceChange".into(), json!(price_change));
        properties.insert("priceChangePct".into(), json!(price_change_pct));
        properties.insert("easternDayRangePosition".into(), json!(range_position));
        properties.insert("observationCount".into(), json!(prices.len()));
        properties.insert(
            "keyLevels".into(),
            json!([
                {"type":"eastern-day-low","label":"Eastern operating-day low","value":day_low,"unit":"USD/MWh"},
                {"type":"eastern-day-midpoint","label":"Eastern operating-day midpoint","value":day_midpoint,"unit":"USD/MWh"},
                {"type":"latest-lbmp","label":"Latest integrated real-time LBMP","value":latest_price,"unit":"USD/MWh"},
                {"type":"eastern-day-high","label":"Eastern operating-day high","value":day_high,"unit":"USD/MWh"}
            ]),
        );
        properties.insert(
            "marketStructureAnalysis".into(),
            json!({
                "alias":"MSA",
                "scope":"NYISO integrated hourly real-time zonal locational-based marginal prices",
                "trendState":trend_state,
                "supportLevel":day_low,
                "resistanceLevel":day_high,
                "midpointLevel":day_midpoint,
                "rangePosition":range_position,
                "momentum":price_change,
                "congestionState":congestion_state,
                "systemSpread":system_spread,
                "systemSpreadPosition":spread_position,
                "interpretation":"NYISO zonal LBMP levels, loss/congestion components, and cross-zone spreads are power-market trading inputs; congestion separates constrained zones and external interfaces from the broader system energy price."
            }),
        );
        properties.insert(
            "timestampMeaning".into(),
            json!("Beginning of the US Eastern hourly integrated real-time LBMP interval; the current hour can revise while NYISO integrates interval data."),
        );
        properties.insert("locationName".into(), json!(location_name));
        properties.insert(
            "locationType".into(),
            json!(if internal {
                "power-pricing-zone"
            } else {
                "power-market-interface"
            }),
        );
        properties.insert("isEventLocation".into(), json!(false));
        properties.insert(
            "geographicMeaning".into(),
            json!("Coordinates are representative points for broad NYISO pricing zones or neighboring market interfaces, not individual substations or power plants."),
        );
        if let Some(keys) = properties
            .get("correlationKeys")
            .and_then(Value::as_array)
            .cloned()
        {
            let mut keys = keys;
            keys.push(json!("energy:nyiso-real-time-lbmp"));
            keys.push(json!(format!("power-zone:{}", slug(&zone))));
            keys.push(json!("region:new-york"));
            properties.insert("correlationKeys".into(), json!(keys));
        }
        entity.properties = properties;
        entities.push(entity);
    }
    entities.truncate(limit);
    entities
}

fn nodes_min(zones: &HashMap<String, ZoneObservation>) -> Option<f64> {
    zones
        .iter()
        .filter(|(zone, _)| is_internal_zone(zone))
        .filter_map(|(_, observation)| observation.latest_price)
        .reduce(f64::min)
}

fn nodes_max(zones: &HashMap<String, ZoneObservation>) -> Option<f64> {
    zones
        .iter()
        .filter(|(zone, _)| is_internal_zone(zone))
        .filter_map(|(_, observation)| observation.latest_price)
        .reduce(f64::max)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx() -> SourceContext {
        SourceContext {
            latitude: 42.9,
            longitude: -75.5,
            anchor_label: "New York ISO".into(),
            theme: "power-markets".into(),
            asset_class: "energy".into(),
            keywords: vec![],
            related_layers: vec![],
        }
    }

    #[test]
    fn parses_nyiso_zonal_lbmp_and_key_levels() {
        let data = br#""Time Stamp","Name","PTID","LBMP ($/MWHr)","Marginal Cost Losses ($/MWHr)","Marginal Cost Congestion ($/MWHr)"
"11/28/2026 00:00","WEST",61752,30.0,-1.0,0.0
"11/28/2026 12:00","WEST",61752,25.0,-1.5,0.0
"11/28/2026 00:00","N.Y.C.",61761,40.0,1.0,5.0
"11/28/2026 12:00","N.Y.C.",61761,45.0,1.0,6.0
"11/28/2026 12:00","PJM",61847,20.0,-0.5,0.0
"#;
        let entities = parse_nyiso_lbmp(data, "test", &ctx(), 10);
        assert_eq!(entities.len(), 3);
        let nyc = entities
            .iter()
            .find(|entity| entity.properties["zone"] == json!("N.Y.C."))
            .unwrap();
        assert_eq!(
            nyc.label.as_deref(),
            Some("NYISO New York City Zone Real-Time LBMP")
        );
        assert_eq!(nyc.properties["currentLbmp"], json!(45.0));
        assert_eq!(nyc.properties["impliedEnergyPrice"], json!(50.0));
        assert_eq!(nyc.properties["easternDayLow"], json!(40.0));
        assert_eq!(nyc.properties["easternDayHigh"], json!(45.0));
        assert_eq!(nyc.properties["nyisoSystemMinLbmp"], json!(25.0));
        assert_eq!(nyc.properties["nyisoSystemMaxLbmp"], json!(45.0));
        assert_eq!(nyc.properties["nyisoSystemSpreadPosition"], json!(1.0));
        assert!(nyc.properties["correlationKeys"]
            .as_array()
            .unwrap()
            .contains(&json!("energy:nyiso-real-time-lbmp")));
    }

    #[test]
    fn converts_eastern_timestamps_to_utc() {
        let timestamp = parse_time(Some("11/28/2026 12:00"), 0).unwrap();
        assert_eq!(timestamp.to_rfc3339(), "2026-11-28T17:00:00+00:00");
    }

    #[test]
    fn repeated_fallback_hour_rows_keep_distinct_utc_timestamps() {
        let data = br#""Time Stamp","Name","PTID","LBMP ($/MWHr)","Marginal Cost Losses ($/MWHr)","Marginal Cost Congestion ($/MWHr)"
"11/01/2026 00:00","WEST",61752,30.0,-1.0,0.0
"11/01/2026 01:00","WEST",61752,31.0,-1.0,0.0
"11/01/2026 01:00","WEST",61752,32.0,-1.0,0.0
"#;
        let entities = parse_nyiso_lbmp(data, "test", &ctx(), 10);
        assert_eq!(entities.len(), 1);
        assert_eq!(
            entities[0].timestamp.to_rfc3339(),
            "2026-11-01T06:00:00+00:00"
        );
        assert_eq!(entities[0].properties["observationCount"], json!(3));
        assert_eq!(entities[0].properties["easternDayLow"], json!(30.0));
        assert_eq!(entities[0].properties["easternDayHigh"], json!(32.0));
    }
}
