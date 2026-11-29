use crate::yahoo::{entity_with_context, shared_correlation_properties, SourceContext};
use chrono::{DateTime, Duration, NaiveDate, Utc};
use serde_json::{json, Value};
use wwv_core::GeoEntity;

fn numeric(parts: &[&str], index: usize) -> Option<f64> {
    parts
        .get(index)
        .filter(|value| **value != "MM")
        .and_then(|value| value.parse::<f64>().ok())
}

fn first_numeric_with_time(
    rows: &[(DateTime<Utc>, Vec<Option<f64>>)],
    index: usize,
) -> Option<(DateTime<Utc>, f64)> {
    rows.iter().find_map(|(timestamp, values)| {
        values
            .get(index)
            .copied()
            .flatten()
            .map(|value| (*timestamp, value))
    })
}

fn first_numeric(rows: &[(DateTime<Utc>, Vec<Option<f64>>)], index: usize) -> Option<f64> {
    first_numeric_with_time(rows, index).map(|(_, value)| value)
}

fn sample_interval_seconds(rows: &[(DateTime<Utc>, Vec<Option<f64>>)]) -> i64 {
    let mut deltas = rows
        .windows(2)
        .filter_map(|window| {
            let delta = (window[0].0 - window[1].0).num_seconds();
            (delta > 0).then_some(delta)
        })
        .collect::<Vec<_>>();
    deltas.sort_unstable();
    deltas.get(deltas.len() / 2).copied().unwrap_or(600).max(60)
}

fn numeric_near_time(
    rows: &[(DateTime<Utc>, Vec<Option<f64>>)],
    field_index: usize,
    seconds_ago: i64,
    reference_time: DateTime<Utc>,
) -> Option<f64> {
    let target = reference_time - Duration::seconds(seconds_ago);
    let field_rows = rows
        .iter()
        .filter(|(_, values)| values.get(field_index).copied().flatten().is_some())
        .cloned()
        .collect::<Vec<_>>();
    let interval = sample_interval_seconds(&field_rows);
    let tolerance = (interval / 2).max(300);
    rows.iter()
        .filter_map(|(timestamp, values)| {
            if *timestamp >= reference_time {
                return None;
            }
            let distance = (*timestamp - target).num_seconds().abs();
            if distance > tolerance {
                return None;
            }
            values
                .get(field_index)
                .copied()
                .flatten()
                .map(|value| (distance, value))
        })
        .min_by_key(|(distance, _)| *distance)
        .map(|(_, value)| value)
}

fn numeric_change_near_time(
    rows: &[(DateTime<Utc>, Vec<Option<f64>>)],
    field_index: usize,
    seconds_ago: i64,
) -> Option<f64> {
    let (reference_time, latest) = first_numeric_with_time(rows, field_index)?;
    numeric_near_time(rows, field_index, seconds_ago, reference_time)
        .map(|baseline| latest - baseline)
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

    let wind_observed_at = first_numeric_with_time(&rows, 6).map(|(time, _)| time.to_rfc3339());
    let wave_observed_at = first_numeric_with_time(&rows, 8).map(|(time, _)| time.to_rfc3339());
    let pressure_observed_at =
        first_numeric_with_time(&rows, 12).map(|(time, _)| time.to_rfc3339());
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
    let pressure_change_1h = numeric_change_near_time(&rows, 12, 3600);
    let pressure_change_6h = numeric_change_near_time(&rows, 12, 21600);
    let wind_change_1h = numeric_change_near_time(&rows, 6, 3600).map(|value| value * 1.94384);
    let wave_change_1h = numeric_change_near_time(&rows, 8, 3600);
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
    properties.insert(
        "windObservedAt".into(),
        wind_observed_at.map(Value::from).unwrap_or(Value::Null),
    );
    properties.insert(
        "waveObservedAt".into(),
        wave_observed_at.map(Value::from).unwrap_or(Value::Null),
    );
    properties.insert(
        "pressureObservedAt".into(),
        pressure_observed_at.map(Value::from).unwrap_or(Value::Null),
    );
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

    #[test]
    fn hourly_rows_use_elapsed_time_for_trends() {
        let mut lines = vec![
            "#YY  MM DD hh mm WDIR WSPD GST  WVHT   DPD   APD MWD   PRES  ATMP  WTMP  DEWP  VIS PTDY  TIDE".to_owned(),
            "#yr  mo dy hr mn degT m/s  m/s     m   sec   sec degT   hPa  degC  degC  degC  nmi  hPa    ft".to_owned(),
        ];
        for hour in (0..=8).rev() {
            let pressure = 1000.0 + hour as f64;
            lines.push(format!(
                "2026 11 29 {hour:02} 00 180  9.0 11.0   1.5    12   5.9 280 {pressure:.1}  20.0  18.4    MM   MM -0.0    MM"
            ));
        }
        let rows = parse_ndbc_realtime(&lines.join("\n"), "earth.test", &ctx(), "41038");
        assert_eq!(rows[0].properties["pressureChange1hMb"], json!(1.0));
        assert_eq!(rows[0].properties["pressureChange6hMb"], json!(6.0));
    }
}
