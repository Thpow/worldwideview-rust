use crate::yahoo::{entity_with_context, shared_correlation_properties, SourceContext};
use chrono::{DateTime, NaiveDate, Utc};
use serde_json::{json, Value};
use wwv_core::GeoEntity;

fn numeric(parts: &[&str], index: usize) -> Option<f64> {
    parts
        .get(index)
        .filter(|value| **value != "MM")
        .and_then(|value| value.parse::<f64>().ok())
}

fn first_numeric(rows: &[(DateTime<Utc>, Vec<Option<f64>>)], index: usize) -> Option<f64> {
    rows.iter()
        .filter_map(|(_, values)| values.get(index).copied().flatten())
        .next()
}

fn numeric_at(
    rows: &[(DateTime<Utc>, Vec<Option<f64>>)],
    row_index: usize,
    field_index: usize,
) -> Option<f64> {
    rows.get(row_index)
        .and_then(|(_, values)| values.get(field_index).copied().flatten())
        .or_else(|| {
            rows.iter()
                .skip(row_index.saturating_sub(2))
                .take(5)
                .filter_map(|(_, values)| values.get(field_index).copied().flatten())
                .next()
        })
}

pub fn parse_ndbc_realtime(
    text: &str,
    plugin_id: &str,
    context: &SourceContext,
    station_id: &str,
) -> Vec<GeoEntity> {
    let mut rows = Vec::new();
    for line in text.lines().skip(2).take(48) {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 18 {
            continue;
        }
        let Some(year) = parts[0].parse::<i32>().ok() else {
            continue;
        };
        let Some(month) = parts[1].parse::<u32>().ok() else {
            continue;
        };
        let Some(day) = parts[2].parse::<u32>().ok() else {
            continue;
        };
        let Some(hour) = parts[3].parse::<u32>().ok() else {
            continue;
        };
        let Some(minute) = parts[4].parse::<u32>().ok() else {
            continue;
        };
        let Some(timestamp) = NaiveDate::from_ymd_opt(year, month, day)
            .and_then(|date| date.and_hms_opt(hour, minute, 0))
            .map(|naive| DateTime::<Utc>::from_naive_utc_and_offset(naive, Utc))
        else {
            continue;
        };
        let values = (0..parts.len())
            .map(|index| numeric(&parts, index))
            .collect::<Vec<_>>();
        rows.push((timestamp, values));
    }
    if rows.is_empty() {
        return vec![];
    }
    let timestamp = rows[0].0;

    let wind_ms = first_numeric(&rows, 6);
    let gust_ms = first_numeric(&rows, 7);
    let wave_m = first_numeric(&rows, 8);
    let dominant_period = first_numeric(&rows, 9);
    let average_period = first_numeric(&rows, 10);
    let pressure_mb = first_numeric(&rows, 12);
    let air_temperature_c = first_numeric(&rows, 13);
    let water_temperature_c = first_numeric(&rows, 14);
    let wind_direction = first_numeric(&rows, 5);
    let wave_direction = first_numeric(&rows, 11);
    let wind_knots = wind_ms.map(|value| value * 1.94384);
    let gust_knots = gust_ms.map(|value| value * 1.94384);
    let wave_feet = wave_m.map(|value| value * 3.28084);
    let pressure_change_1h = pressure_mb
        .zip(numeric_at(&rows, 6, 12))
        .map(|(latest, prior)| latest - prior);
    let pressure_change_6h = pressure_mb
        .zip(numeric_at(&rows, 36, 12))
        .map(|(latest, prior)| latest - prior);
    let wind_change_1h = wind_knots
        .zip(numeric_at(&rows, 6, 6).map(|value| value * 1.94384))
        .map(|(latest, prior)| latest - prior);
    let wave_change_1h = wave_m
        .zip(numeric_at(&rows, 6, 8))
        .map(|(latest, prior)| latest - prior);
    let risk_state = if wind_knots.is_some_and(|value| value >= 48.0)
        || wave_m.is_some_and(|value| value >= 6.0)
    {
        "severe marine disruption"
    } else if wind_knots.is_some_and(|value| value >= 34.0)
        || wave_m.is_some_and(|value| value >= 4.0)
    {
        "high marine disruption risk"
    } else if wind_knots.is_some_and(|value| value >= 22.0)
        || wave_m.is_some_and(|value| value >= 2.5)
    {
        "elevated marine operating risk"
    } else {
        "normal marine operating conditions"
    };
    let label = format!(
        "{} buoy {}: wind {} kt, waves {}",
        context.anchor_label,
        station_id,
        wind_knots
            .map(|value| format!("{value:.1}"))
            .unwrap_or_else(|| "n/a".into()),
        wave_m
            .map(|value| format!("{value:.1} m"))
            .unwrap_or_else(|| "n/a".into())
    );
    let mut entity = entity_with_context("latest".to_owned(), plugin_id, context, timestamp, label);
    let mut properties = shared_correlation_properties(context);
    properties.insert("newsCategory".into(), json!("marine-environment"));
    properties.insert("publisher".into(), json!("NOAA National Data Buoy Center"));
    properties.insert("stationId".into(), json!(station_id));
    properties.insert("stationName".into(), json!(context.anchor_label));
    properties.insert("riskState".into(), json!(risk_state));
    properties.insert(
        "windSpeedMs".into(),
        wind_ms.map(Value::from).unwrap_or(Value::Null),
    );
    properties.insert(
        "windSpeedKnots".into(),
        wind_knots.map(Value::from).unwrap_or(Value::Null),
    );
    properties.insert(
        "windGustMs".into(),
        gust_ms.map(Value::from).unwrap_or(Value::Null),
    );
    properties.insert(
        "windGustKnots".into(),
        gust_knots.map(Value::from).unwrap_or(Value::Null),
    );
    properties.insert(
        "windDirectionDegrees".into(),
        wind_direction.map(Value::from).unwrap_or(Value::Null),
    );
    properties.insert(
        "waveHeightMeters".into(),
        wave_m.map(Value::from).unwrap_or(Value::Null),
    );
    properties.insert(
        "waveHeightFeet".into(),
        wave_feet.map(Value::from).unwrap_or(Value::Null),
    );
    properties.insert(
        "dominantWavePeriodSeconds".into(),
        dominant_period.map(Value::from).unwrap_or(Value::Null),
    );
    properties.insert(
        "averageWavePeriodSeconds".into(),
        average_period.map(Value::from).unwrap_or(Value::Null),
    );
    properties.insert(
        "waveDirectionDegrees".into(),
        wave_direction.map(Value::from).unwrap_or(Value::Null),
    );
    properties.insert(
        "pressureMb".into(),
        pressure_mb.map(Value::from).unwrap_or(Value::Null),
    );
    properties.insert(
        "airTemperatureC".into(),
        air_temperature_c.map(Value::from).unwrap_or(Value::Null),
    );
    properties.insert(
        "waterTemperatureC".into(),
        water_temperature_c.map(Value::from).unwrap_or(Value::Null),
    );
    properties.insert(
        "pressureChange1hMb".into(),
        pressure_change_1h.map(Value::from).unwrap_or(Value::Null),
    );
    properties.insert(
        "pressureChange6hMb".into(),
        pressure_change_6h.map(Value::from).unwrap_or(Value::Null),
    );
    properties.insert(
        "windChange1hKnots".into(),
        wind_change_1h.map(Value::from).unwrap_or(Value::Null),
    );
    properties.insert(
        "waveChange1hMeters".into(),
        wave_change_1h.map(Value::from).unwrap_or(Value::Null),
    );
    properties.insert("geographicMeaning".into(), json!("Exact NOAA buoy latitude/longitude for offshore energy, shipping-route, port-approach, fisheries, hurricane and marine-weather market-risk monitoring."));
    properties.insert(
        "primaryValue".into(),
        wind_knots
            .or(wave_m)
            .map(Value::from)
            .unwrap_or(Value::Null),
    );
    properties.insert(
        "primaryUnit".into(),
        json!(if wind_knots.is_some() {
            "knots"
        } else {
            "meters"
        }),
    );
    properties.insert(
        "keyLevels".into(),
        json!([
            {"name":"latest wind speed","price":wind_knots,"type":"marine-wind-observation"},
            {"name":"gale-force wind threshold","price":34.0,"type":"marine-wind-key-level"},
            {"name":"storm-force wind threshold","price":48.0,"type":"marine-wind-key-level"},
            {"name":"hurricane-force wind threshold","price":64.0,"type":"marine-wind-key-level"},
            {"name":"latest wave height","price":wave_m,"type":"sea-state-observation"},
            {"name":"rough sea threshold","price":2.5,"type":"wave-key-level-meters"},
            {"name":"very rough sea threshold","price":4.0,"type":"wave-key-level-meters"},
            {"name":"phenomenal sea threshold","price":6.0,"type":"wave-key-level-meters"}
        ]),
    );
    properties.insert("marketStructureAnalysis".into(), json!({
        "alias":"MSA",
        "method":"NOAA buoy market-structure analysis using latest wind, gust, wave, pressure and temperature observations plus one-hour and six-hour pressure/wind/wave deltas for offshore energy, shipping, insurance, fisheries, hurricane and port-disruption correlation.",
        "riskState":risk_state,
        "windKnots":wind_knots,
        "waveHeightMeters":wave_m,
        "pressureChange1hMb":pressure_change_1h,
        "pressureChange6hMb":pressure_change_6h
    }));
    if let Some(existing) = properties
        .get("correlationKeys")
        .and_then(Value::as_array)
        .cloned()
    {
        let mut keys = existing;
        keys.extend([
            json!("marine-weather"),
            json!("shipping-risk"),
            json!("offshore-energy"),
            json!("port-conditions"),
            json!("insurance-risk"),
        ]);
        keys.sort_by(|a, b| a.as_str().cmp(&b.as_str()));
        keys.dedup();
        properties.insert("correlationKeys".into(), json!(keys));
    }
    entity.properties = properties;
    vec![entity]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx() -> SourceContext {
        SourceContext {
            latitude: 25.0,
            longitude: -90.0,
            anchor_label: "Gulf test buoy".into(),
            theme: "marine".into(),
            asset_class: "shipping".into(),
            keywords: vec![],
            related_layers: vec![],
        }
    }

    #[test]
    fn parses_latest_observation() {
        let text = "#YY  MM DD hh mm WDIR WSPD GST  WVHT   DPD   APD MWD   PRES  ATMP  WTMP  DEWP  VIS PTDY  TIDE\n#yr  mo dy hr mn degT m/s  m/s     m   sec   sec degT   hPa  degC  degC  degC  nmi  hPa    ft\n2026 11 29 15 00 180  9.0 11.0   1.5    12   5.9 280 1011.1  20.0  18.4    MM   MM -0.0    MM\n";
        let rows = parse_ndbc_realtime(text, "earth.test", &ctx(), "42001");
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].latitude, 25.0);
        assert!(rows[0]
            .label
            .as_deref()
            .unwrap_or_default()
            .contains("wind 17.5 kt"));
    }
}
