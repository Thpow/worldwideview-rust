use crate::support::valid_coordinates;
use crate::yahoo::{entity_with_context, shared_correlation_properties, SourceContext};
use chrono::{DateTime, Duration, FixedOffset, NaiveDateTime, TimeZone, Utc};
use serde_json::{json, Value};
use wwv_core::GeoEntity;

fn number(value: Option<&Value>) -> Option<f64> {
    match value? {
        Value::String(raw) => raw.replace(',', "").parse::<f64>().ok(),
        Value::Number(number) => number.as_f64(),
        _ => None,
    }
    .filter(|number| number.is_finite())
}

fn parse_hour_ending(date_time: &str, hour: u32) -> Option<DateTime<Utc>> {
    if !(1..=24).contains(&hour) {
        return None;
    }
    let naive_date = NaiveDateTime::parse_from_str(date_time, "%Y-%m-%d %l:%M:%S %p")
        .or_else(|_| NaiveDateTime::parse_from_str(date_time, "%Y-%m-%d %I:%M:%S %p"))
        .ok()?
        .date();
    let ending = naive_date.and_hms_opt(0, 0, 0)? + Duration::hours(i64::from(hour));
    FixedOffset::west_opt(5 * 60 * 60)?
        .from_local_datetime(&ending)
        .single()
        .map(|timestamp| timestamp.with_timezone(&Utc))
}

fn series_state(
    latest: f64,
    low: Option<f64>,
    high: Option<f64>,
    first: f64,
) -> (&'static str, Option<f64>) {
    let range_position = low.zip(high).and_then(|(low, high)| {
        let range = high - low;
        (range > 0.0).then_some((latest - low) / range)
    });
    let state = if range_position.is_some_and(|position| position > 0.75) && latest >= first {
        "output-strengthening"
    } else if range_position.is_some_and(|position| position < 0.25) && latest <= first {
        "output-weakening"
    } else if latest > first {
        "output-recovering"
    } else if latest < first {
        "output-fading"
    } else {
        "range-bound"
    };
    (state, range_position)
}

pub fn parse_miso_renewables(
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
        .get("instance")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut wind = Vec::new();
    let mut solar = Vec::new();
    let mut wind_forecasts = Vec::new();
    let mut solar_forecasts = Vec::new();
    for row in rows {
        let actual_hour = row
            .get("ActualHourEndingEST")
            .and_then(Value::as_str)
            .and_then(|value| value.parse::<u32>().ok());
        let actual_timestamp = row
            .get("ActualDateTimeEST")
            .and_then(Value::as_str)
            .zip(actual_hour)
            .and_then(|(date_time, hour)| parse_hour_ending(date_time, hour));
        if let Some(timestamp) = actual_timestamp {
            if let Some(actual) = number(row.get("ActualWindValue")) {
                wind.push((timestamp, actual, number(row.get("ForecastWindValue"))));
            }
            if let Some(actual) = number(row.get("ActualSolarValue")) {
                solar.push((timestamp, actual, number(row.get("ForecastSolarValue"))));
            }
        }
        let forecast_hour = row
            .get("ForecastHourEndingEST")
            .and_then(Value::as_str)
            .and_then(|value| value.parse::<u32>().ok());
        let forecast_timestamp = row
            .get("ForecastDateTimeEST")
            .and_then(Value::as_str)
            .zip(forecast_hour)
            .and_then(|(date_time, hour)| parse_hour_ending(date_time, hour));
        if let Some(timestamp) = forecast_timestamp {
            if let Some(forecast) = number(row.get("ForecastWindValue")) {
                wind_forecasts.push((timestamp, forecast));
            }
            if let Some(forecast) = number(row.get("ForecastSolarValue")) {
                solar_forecasts.push((timestamp, forecast));
            }
        }
    }

    let mut entities = Vec::new();
    for (name, mut series, mut forecast_series) in [
        ("wind", wind, wind_forecasts),
        ("solar", solar, solar_forecasts),
    ] {
        forecast_series.sort_by_key(|(timestamp, _)| *timestamp);
        forecast_series.dedup_by_key(|(timestamp, _)| *timestamp);
        series.sort_by_key(|(timestamp, _, _)| *timestamp);
        series.dedup_by_key(|(timestamp, _, _)| *timestamp);
        let Some((latest_timestamp, latest_actual, latest_forecast)) = series.last().copied()
        else {
            continue;
        };
        let values = series
            .iter()
            .map(|(_, actual, _)| *actual)
            .collect::<Vec<_>>();
        let first = values.first().copied().unwrap_or(latest_actual);
        let low = values.iter().copied().reduce(f64::min);
        let high = values.iter().copied().reduce(f64::max);
        let midpoint = low.zip(high).map(|(low, high)| (low + high) / 2.0);
        let average =
            (!values.is_empty()).then_some(values.iter().sum::<f64>() / values.len() as f64);
        let change = latest_actual - first;
        let change_pct = (first != 0.0).then_some(change / first.abs());
        let (trend_state, range_position) = series_state(latest_actual, low, high, first);
        let forecast_error = latest_forecast.map(|forecast| latest_actual - forecast);
        let forecast_error_pct = latest_forecast.and_then(|forecast| {
            (forecast != 0.0).then_some((latest_actual - forecast) / forecast.abs())
        });
        let upcoming_forecasts = forecast_series
            .iter()
            .filter(|(timestamp, _)| *timestamp > latest_timestamp)
            .take(6)
            .copied()
            .collect::<Vec<_>>();
        let next_hour_forecast = upcoming_forecasts.first().map(|(_, forecast)| *forecast);
        let upcoming_forecast_values = upcoming_forecasts
            .iter()
            .map(|(_, forecast)| *forecast)
            .collect::<Vec<_>>();
        let upcoming_forecast_low = upcoming_forecast_values.iter().copied().reduce(f64::min);
        let upcoming_forecast_high = upcoming_forecast_values.iter().copied().reduce(f64::max);
        let upcoming_forecast_average = (!upcoming_forecast_values.is_empty()).then_some(
            upcoming_forecast_values.iter().sum::<f64>() / upcoming_forecast_values.len() as f64,
        );
        let upcoming_forecast_json = upcoming_forecasts
            .iter()
            .map(|(timestamp, forecast)| {
                json!({"timestamp":timestamp.to_rfc3339(),"forecastMw":forecast,"unit":"MW"})
            })
            .collect::<Vec<_>>();
        let mut entity = entity_with_context(
            name.to_owned(),
            plugin_id,
            context,
            latest_timestamp,
            format!("MISO {} Renewable Generation", name),
        );
        let mut properties = shared_correlation_properties(context);
        properties.insert("newsCategory".into(), json!("power-renewable-generation"));
        properties.insert(
            "market".into(),
            json!("MISO electricity renewable generation"),
        );
        properties.insert("fuelCategory".into(), json!(name));
        properties.insert("currentActualMw".into(), json!(latest_actual));
        properties.insert("currentForecastMw".into(), json!(latest_forecast));
        properties.insert("forecastErrorMw".into(), json!(forecast_error));
        properties.insert("forecastErrorPct".into(), json!(forecast_error_pct));
        properties.insert("nextHourForecastMw".into(), json!(next_hour_forecast));
        properties.insert("upcomingForecastLowMw".into(), json!(upcoming_forecast_low));
        properties.insert(
            "upcomingForecastHighMw".into(),
            json!(upcoming_forecast_high),
        );
        properties.insert(
            "upcomingForecastAverageMw".into(),
            json!(upcoming_forecast_average),
        );
        properties.insert("upcomingForecasts".into(), json!(upcoming_forecast_json));
        properties.insert("generationUnit".into(), json!("MW"));
        properties.insert("operatingDayOpenGenerationMw".into(), json!(first));
        properties.insert("operatingDayLowGenerationMw".into(), json!(low));
        properties.insert("operatingDayHighGenerationMw".into(), json!(high));
        properties.insert("operatingDayAverageGenerationMw".into(), json!(average));
        properties.insert("generationChangeMw".into(), json!(change));
        properties.insert("generationChangePct".into(), json!(change_pct));
        properties.insert("observationCount".into(), json!(series.len()));
        properties.insert(
            "keyLevels".into(),
            json!([
                {"type":"operating-day-low","label":"Operating-day low output","value":low,"unit":"MW"},
                {"type":"operating-day-midpoint","label":"Operating-day midpoint output","value":midpoint,"unit":"MW"},
                {"type":"operating-day-average","label":"Operating-day average output","value":average,"unit":"MW"},
                {"type":"latest-output","label":"Latest actual output","value":latest_actual,"unit":"MW"},
                {"type":"operating-day-high","label":"Operating-day high output","value":high,"unit":"MW"}
            ]),
        );
        properties.insert(
            "marketStructureAnalysis".into(),
            json!({
                "alias":"MSA",
                "scope":format!("MISO current-day {name} actual versus forecast generation"),
                "trendState":trend_state,
                "supportLevel":low,
                "resistanceLevel":high,
                "midpointLevel":midpoint,
                "rangePosition":range_position,
                "generationChangeMw":change,
                "generationChangePct":change_pct,
                "forecastErrorMw":forecast_error,
                "forecastErrorPct":forecast_error_pct,
                "interpretation":"Renewable actual-versus-forecast errors drive real-time power price volatility, reserve demand, natural-gas dispatch, and negative-price congestion risk across MISO."
            }),
        );
        properties.insert(
            "timestampMeaning".into(),
            json!("End of the MISO hour-ending interval labelled EST and interpreted as fixed Eastern Standard Time, converted to UTC."),
        );
        properties.insert("locationName".into(), json!(context.anchor_label));
        properties.insert("locationType".into(), json!("renewable-generation-fleet"));
        properties.insert("isEventLocation".into(), json!(false));
        properties.insert(
            "geographicMeaning".into(),
            json!("Entities are anchored to the MISO market centroid because generation is system-aggregated rather than plant-level geography."),
        );
        if let Some(keys) = properties
            .get("correlationKeys")
            .and_then(Value::as_array)
            .cloned()
        {
            let mut keys = keys;
            keys.push(json!("energy:miso-power"));
            keys.push(json!("energy:miso-generation"));
            keys.push(json!(format!("power-fuel:{name}")));
            keys.push(json!("market:us-energy"));
            keys.push(json!("commodity:natural-gas"));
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
    fn parses_actual_forecast_levels_and_fixed_est_hour_ending() {
        let data = br#"{"instance":[
          {"ForecastDateTimeEST":"2026-07-01 12:00:00 AM","ForecastHourEndingEST":"1","ForecastWindValue":"1000.0","ForecastSolarValue":"0.0","ActualDateTimeEST":"2026-07-01 12:00:00 AM","ActualHourEndingEST":"1","ActualWindValue":"900.0","ActualSolarValue":"0.0"},
          {"ForecastDateTimeEST":"2026-07-01 1:00:00 AM","ForecastHourEndingEST":"2","ForecastWindValue":"1100.0","ForecastSolarValue":"10.0","ActualDateTimeEST":"2026-07-01 1:00:00 AM","ActualHourEndingEST":"2","ActualWindValue":"1200.0","ActualSolarValue":"8.0"},
          {"ForecastDateTimeEST":"2026-07-01 2:00:00 AM","ForecastHourEndingEST":"3","ForecastWindValue":"1300.0","ForecastSolarValue":"20.0"}
        ]}"#;
        let entities = parse_miso_renewables(data, "test", &ctx(), 10);
        assert_eq!(entities.len(), 2);
        let wind = entities
            .iter()
            .find(|entity| entity.properties["fuelCategory"] == json!("wind"))
            .unwrap();
        assert_eq!(wind.properties["currentActualMw"], json!(1200.0));
        assert_eq!(wind.properties["forecastErrorMw"], json!(100.0));
        assert_eq!(wind.properties["nextHourForecastMw"], json!(1300.0));
        assert_eq!(
            wind.properties["upcomingForecasts"][0]["timestamp"],
            json!("2026-07-01T08:00:00+00:00")
        );
        assert_eq!(wind.timestamp.to_rfc3339(), "2026-07-01T07:00:00+00:00");
    }
}
