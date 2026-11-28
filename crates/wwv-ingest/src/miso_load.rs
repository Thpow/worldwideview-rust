use crate::support::valid_coordinates;
use crate::yahoo::{entity_with_context, shared_correlation_properties, SourceContext};
use chrono::{DateTime, FixedOffset, NaiveDate, NaiveTime, TimeZone, Timelike, Utc};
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

fn parse_reference_date(ref_id: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(ref_id.split(" - Interval ").next()?, "%d-%b-%Y").ok()
}

fn parse_fixed_est(date: NaiveDate, time: &str) -> Option<DateTime<Utc>> {
    let time = NaiveTime::parse_from_str(time, "%H:%M").ok()?;
    FixedOffset::west_opt(5 * 60 * 60)?
        .from_local_datetime(&date.and_time(time))
        .single()
        .map(|timestamp| timestamp.with_timezone(&Utc))
}

fn nested_number(row: &Value, outer: &str, field: &str) -> Option<f64> {
    number(row.get(outer).and_then(|nested| nested.get(field)))
}

fn nested_string<'a>(row: &'a Value, outer: &str, field: &str) -> Option<&'a str> {
    row.get(outer)
        .and_then(|nested| nested.get(field))
        .and_then(Value::as_str)
}

pub fn parse_miso_realtime_load(
    bytes: &[u8],
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
) -> Vec<GeoEntity> {
    if !valid_coordinates(context.latitude, context.longitude) || limit == 0 {
        return vec![];
    }
    let Ok(payload) = serde_json::from_slice::<Value>(bytes) else {
        return vec![];
    };
    let Some(load_info) = payload.get("LoadInfo") else {
        return vec![];
    };
    let Some(date) = load_info
        .get("RefId")
        .and_then(Value::as_str)
        .and_then(parse_reference_date)
    else {
        return vec![];
    };
    let mut series = load_info
        .get("FiveMinTotalLoad")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
        .iter()
        .filter_map(|row| {
            let load = nested_number(row, "Load", "Value")?;
            let timestamp =
                nested_string(row, "Load", "Time").and_then(|time| parse_fixed_est(date, time))?;
            Some((timestamp, load))
        })
        .collect::<Vec<_>>();
    series.sort_by_key(|(timestamp, _)| *timestamp);
    series.dedup_by_key(|(timestamp, _)| *timestamp);
    let Some((latest_timestamp, latest_load)) = series.last().copied() else {
        return vec![];
    };
    let values = series.iter().map(|(_, load)| *load).collect::<Vec<_>>();
    let first = values.first().copied().unwrap_or(latest_load);
    let low = values.iter().copied().reduce(f64::min);
    let high = values.iter().copied().reduce(f64::max);
    let midpoint = low.zip(high).map(|(low, high)| (low + high) / 2.0);
    let average = (!values.is_empty()).then_some(values.iter().sum::<f64>() / values.len() as f64);
    let range_position = low.zip(high).and_then(|(low, high)| {
        let range = high - low;
        (range > 0.0).then_some((latest_load - low) / range)
    });
    let change = latest_load - first;
    let change_pct = (first != 0.0).then_some(change / first.abs());
    let value_minutes_ago = |minutes: i64| {
        series
            .iter()
            .rev()
            .find(|(timestamp, _)| {
                *timestamp <= latest_timestamp - chrono::Duration::minutes(minutes)
            })
            .map(|(_, load)| *load)
    };
    let change_15m = value_minutes_ago(15).map(|prior| latest_load - prior);
    let change_60m = value_minutes_ago(60).map(|prior| latest_load - prior);
    let ramp_rate_60m_mwh = change_60m;
    let operating_day_elapsed = series
        .first()
        .map(|(first_timestamp, _)| latest_timestamp - *first_timestamp);
    let directional_change = change_60m.or_else(|| {
        operating_day_elapsed
            .filter(|elapsed| *elapsed < chrono::Duration::hours(1))
            .map(|_| change)
    });
    let trend_state = if range_position.is_some_and(|position| position > 0.75)
        && directional_change.is_some_and(|delta| delta > 0.0)
    {
        "demand-strengthening"
    } else if range_position.is_some_and(|position| position < 0.25)
        && directional_change.is_some_and(|delta| delta < 0.0)
    {
        "demand-weakening"
    } else if directional_change.is_some_and(|delta| delta > 500.0) {
        "demand-ramping-up"
    } else if directional_change.is_some_and(|delta| delta < -500.0) {
        "demand-ramping-down"
    } else {
        "range-bound"
    };

    let latest_est = latest_timestamp - chrono::Duration::hours(5);
    let hour_ending = (latest_est.hour() + 1).to_string();
    let forecast = load_info
        .get("MediumTermLoadForecast")
        .and_then(Value::as_array)
        .and_then(|rows| {
            rows.iter().find_map(|row| {
                let forecast = row.get("Forecast")?;
                let hour = forecast.get("HourEnding").and_then(Value::as_str)?;
                let value = number(forecast.get("LoadForecast"))?;
                (hour == hour_ending).then_some((hour.to_owned(), value))
            })
        });
    let cleared = load_info
        .get("ClearedMW")
        .and_then(Value::as_array)
        .and_then(|rows| {
            rows.iter().find_map(|row| {
                let cleared = row.get("ClearedMWHourly")?;
                let hour = cleared.get("Hour").and_then(Value::as_str)?;
                let value = number(cleared.get("Value"))?;
                (hour == hour_ending).then_some((hour.to_owned(), value))
            })
        });
    let forecast_error = forecast
        .as_ref()
        .map(|(_, forecast)| latest_load - forecast);
    let cleared_error = cleared.as_ref().map(|(_, cleared)| latest_load - cleared);
    let demand_state = match range_position {
        Some(position) if position > 0.85 => "near-operating-day-high-demand",
        Some(position) if position > 0.65 => "elevated-demand",
        Some(position) if position < 0.15 => "near-operating-day-low-demand",
        Some(position) if position < 0.35 => "low-demand",
        _ => "midrange-demand",
    };

    let mut entity = entity_with_context(
        "miso-system-load".to_owned(),
        plugin_id,
        context,
        latest_timestamp,
        "MISO Real-Time System Load".to_owned(),
    );
    let mut properties = shared_correlation_properties(context);
    properties.insert("newsCategory".into(), json!("power-system-demand"));
    properties.insert("market".into(), json!("MISO electricity demand"));
    properties.insert("currentLoadMw".into(), json!(latest_load));
    properties.insert("loadUnit".into(), json!("MW"));
    properties.insert("operatingDayOpenLoadMw".into(), json!(first));
    properties.insert("operatingDayLowLoadMw".into(), json!(low));
    properties.insert("operatingDayHighLoadMw".into(), json!(high));
    properties.insert("operatingDayAverageLoadMw".into(), json!(average));
    properties.insert("loadChangeMw".into(), json!(change));
    properties.insert("loadChangePct".into(), json!(change_pct));
    properties.insert("loadChange15mMw".into(), json!(change_15m));
    properties.insert("loadChange60mMw".into(), json!(change_60m));
    properties.insert("rampRate60mMwPerHour".into(), json!(ramp_rate_60m_mwh));
    properties.insert("operatingDayRangePosition".into(), json!(range_position));
    properties.insert("demandState".into(), json!(demand_state));
    properties.insert(
        "forecastHourEnding".into(),
        json!(forecast.as_ref().map(|(hour, _)| hour)),
    );
    properties.insert(
        "mediumTermLoadForecastMw".into(),
        json!(forecast.as_ref().map(|(_, value)| *value)),
    );
    properties.insert("loadForecastErrorMw".into(), json!(forecast_error));
    properties.insert(
        "clearedHour".into(),
        json!(cleared.as_ref().map(|(hour, _)| hour)),
    );
    properties.insert(
        "clearedMw".into(),
        json!(cleared.as_ref().map(|(_, value)| *value)),
    );
    properties.insert("actualMinusClearedMw".into(), json!(cleared_error));
    properties.insert("observationCount".into(), json!(series.len()));
    properties.insert(
        "keyLevels".into(),
        json!([
            {"type":"operating-day-low","label":"Operating-day low load","value":low,"unit":"MW"},
            {"type":"operating-day-midpoint","label":"Operating-day midpoint load","value":midpoint,"unit":"MW"},
            {"type":"operating-day-average","label":"Operating-day average load","value":average,"unit":"MW"},
            {"type":"latest-load","label":"Latest five-minute load","value":latest_load,"unit":"MW"},
            {"type":"operating-day-high","label":"Operating-day high load","value":high,"unit":"MW"}
        ]),
    );
    properties.insert(
        "marketStructureAnalysis".into(),
        json!({
            "alias":"MSA",
            "scope":"MISO current-day five-minute system load",
            "trendState":trend_state,
            "supportLevel":low,
            "resistanceLevel":high,
            "midpointLevel":midpoint,
            "rangePosition":range_position,
            "loadChange15mMw":change_15m,
            "loadChange60mMw":change_60m,
            "forecastErrorMw":forecast_error,
            "interpretation":"System load drives MISO marginal energy cost, gas-fired generation demand, ancillary reserve scarcity, and power-price volatility. Demand above forecast can tighten supply-demand balance even before prices fully adjust."
        }),
    );
    properties.insert(
        "timestampMeaning".into(),
        json!("MISO five-minute load interval timestamp labelled EST and interpreted as fixed Eastern Standard Time, converted to UTC."),
    );
    properties.insert("locationName".into(), json!(context.anchor_label));
    properties.insert("locationType".into(), json!("power-system-demand"));
    properties.insert("isEventLocation".into(), json!(false));
    properties.insert(
        "geographicMeaning".into(),
        json!("Entity is anchored to the MISO market centroid because system load is market-aggregated rather than tied to one substation."),
    );
    if let Some(keys) = properties
        .get("correlationKeys")
        .and_then(Value::as_array)
        .cloned()
    {
        let mut keys = keys;
        keys.push(json!("energy:miso-power"));
        keys.push(json!("power-demand:miso"));
        keys.push(json!("market:us-energy"));
        keys.push(json!("commodity:natural-gas"));
        properties.insert("correlationKeys".into(), json!(keys));
    }
    entity.properties = properties;
    vec![entity]
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Timelike;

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
    fn parses_load_levels_forecast_error_and_fixed_est() {
        let mut rows = String::new();
        for minute in [0, 5, 10, 15, 20, 25, 30, 35, 40, 45, 50] {
            rows.push_str(&format!(
                r#"{{"Load":{{"Time":"14:{minute:02}","Value":"{}"}}}},"#,
                70000 + minute * 3
            ));
        }
        rows.pop();
        let data = format!(
            r#"{{"LoadInfo":{{"RefId":"01-Jul-2026 - Interval 14:50 EST","ClearedMW":[{{"ClearedMWHourly":{{"Hour":"15","Value":"69000"}}}}],"MediumTermLoadForecast":[{{"Forecast":{{"HourEnding":"15","LoadForecast":"70500"}}}}],"FiveMinTotalLoad":[{rows}]}}}}"#
        );
        let entities = parse_miso_realtime_load(data.as_bytes(), "test", &ctx(), 10);
        assert_eq!(entities.len(), 1);
        let entity = &entities[0];
        assert_eq!(entity.properties["currentLoadMw"], json!(70150.0));
        assert_eq!(entity.properties["loadForecastErrorMw"], json!(-350.0));
        assert_eq!(entity.properties["actualMinusClearedMw"], json!(1150.0));
        assert_eq!(entity.timestamp.to_rfc3339(), "2026-07-01T19:50:00+00:00");
        assert_eq!(hour_ending_for_test(entity.timestamp), 15);
    }

    #[test]
    fn early_operating_day_uses_since_midnight_direction() {
        let payload =
            br#"{"LoadInfo":{"RefId":"28-Nov-2026 - Interval 00:30 EST","FiveMinTotalLoad":[
            {"Load":{"Time":"00:00","Value":"1000"}},
            {"Load":{"Time":"00:30","Value":"1800"}}
        ]}}"#;
        let entities = parse_miso_realtime_load(payload, "test", &ctx(), 1);
        assert_eq!(
            entities[0].properties["marketStructureAnalysis"]["trendState"],
            json!("demand-strengthening")
        );
    }

    fn hour_ending_for_test(timestamp: DateTime<Utc>) -> u32 {
        (timestamp - chrono::Duration::hours(5)).hour() + 1
    }
}
