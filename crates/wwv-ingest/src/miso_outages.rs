use crate::support::valid_coordinates;
use crate::yahoo::{entity_with_context, shared_correlation_properties, SourceContext};
use chrono::{DateTime, FixedOffset, NaiveDate, NaiveDateTime, TimeZone, Utc};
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

fn parse_est_midnight(value: &str) -> Option<DateTime<Utc>> {
    let naive = NaiveDateTime::parse_from_str(value.trim(), "%Y-%m-%d %l:%M:%S %p")
        .or_else(|_| NaiveDateTime::parse_from_str(value.trim(), "%Y-%m-%d %I:%M:%S %p"))
        .ok()?;
    FixedOffset::west_opt(5 * 60 * 60)?
        .from_local_datetime(&naive)
        .single()
        .map(|timestamp| timestamp.with_timezone(&Utc))
}

fn parse_ref_date(value: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(value.split(" - ").next()?, "%d-%b-%Y").ok()
}

fn parse_ref_total(value: &str) -> Option<f64> {
    value
        .split("Total Outage Megawatts:")
        .nth(1)?
        .trim()
        .replace(',', "")
        .parse::<f64>()
        .ok()
        .filter(|number| number.is_finite())
}

fn outage_state(range_position: Option<f64>) -> &'static str {
    match range_position {
        Some(position) if position >= 0.8 => "very-high-outage-volume-for-window",
        Some(position) if position >= 0.6 => "elevated-outage-volume-for-window",
        Some(position) if position <= 0.2 => "very-low-outage-volume-for-window",
        Some(position) if position <= 0.4 => "low-outage-volume-for-window",
        Some(_) => "midrange-outage-volume-for-window",
        None => "outage-volume-unavailable",
    }
}

pub fn parse_miso_generation_outages(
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
    let ref_id = payload.get("RefId").and_then(Value::as_str).unwrap_or("");
    let Some(current_date) = parse_ref_date(ref_id) else {
        return vec![];
    };
    let mut days = payload
        .get("Days")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .filter_map(|row| {
            let timestamp = row
                .get("OutageDate")
                .and_then(Value::as_str)
                .and_then(parse_est_midnight)?;
            let unplanned = number(row.get("Unplanned"));
            let planned = number(row.get("Planned"));
            let forced = number(row.get("Forced"));
            let derated = number(row.get("Derated"));
            let total = [unplanned, planned, forced, derated]
                .into_iter()
                .flatten()
                .sum::<f64>();
            Some((timestamp, unplanned, planned, forced, derated, total, row))
        })
        .collect::<Vec<_>>();
    days.sort_by_key(|(timestamp, _, _, _, _, _, _)| *timestamp);
    let Some(index) = days
        .iter()
        .position(|(timestamp, _, _, _, _, _, _)| timestamp.date_naive() == current_date)
    else {
        return vec![];
    };
    let current = days[index].clone();
    let totals = days
        .iter()
        .map(|(_, _, _, _, _, total, _)| *total)
        .collect::<Vec<_>>();
    let low = totals.iter().copied().reduce(f64::min);
    let high = totals.iter().copied().reduce(f64::max);
    let midpoint = low.zip(high).map(|(low, high)| (low + high) / 2.0);
    let average = (!totals.is_empty()).then_some(totals.iter().sum::<f64>() / totals.len() as f64);
    let range_position = low.zip(high).and_then(|(low, high)| {
        let range = high - low;
        (range > 0.0).then_some((current.5 - low) / range)
    });
    let prior_change = index
        .checked_sub(1)
        .and_then(|prior| days.get(prior))
        .map(|prior| current.5 - prior.5);
    let next_day_change = days.get(index + 1).map(|next| next.5 - current.5);
    let ref_total = parse_ref_total(ref_id);
    let state = outage_state(range_position);
    let daily_series = days
        .iter()
        .map(
            |(timestamp, unplanned, planned, forced, derated, total, row)| {
                json!({
                    "date":timestamp.date_naive().to_string(),
                    "timestamp":timestamp.to_rfc3339(),
                    "label":row.get("OutageMonthDay").and_then(Value::as_str),
                    "unplannedMw":unplanned,
                    "plannedMw":planned,
                    "forcedMw":forced,
                    "deratedMw":derated,
                    "reportedCategoryTotalMw":total
                })
            },
        )
        .collect::<Vec<_>>();

    let mut entity = entity_with_context(
        "miso-generation-outages".to_owned(),
        plugin_id,
        context,
        current.0,
        "MISO Generation Outages".to_owned(),
    );
    let mut properties = shared_correlation_properties(context);
    properties.insert("newsCategory".into(), json!("power-generation-outages"));
    properties.insert("market".into(), json!("MISO generation outage volume"));
    properties.insert("currentDate".into(), json!(current_date.to_string()));
    properties.insert(
        "totalOutageMw".into(),
        json!(ref_total.unwrap_or(current.5)),
    );
    properties.insert("reportedCategoryTotalMw".into(), json!(current.5));
    properties.insert("unplannedOutageMw".into(), json!(current.1));
    properties.insert("plannedOutageMw".into(), json!(current.2));
    properties.insert("forcedOutageMw".into(), json!(current.3));
    properties.insert("deratedCapacityMw".into(), json!(current.4));
    properties.insert("outageChangeVsPriorDayMw".into(), json!(prior_change));
    properties.insert("outageChangeIntoNextDayMw".into(), json!(next_day_change));
    properties.insert("windowLowOutageMw".into(), json!(low));
    properties.insert("windowHighOutageMw".into(), json!(high));
    properties.insert("windowAverageOutageMw".into(), json!(average));
    properties.insert("windowRangePosition".into(), json!(range_position));
    properties.insert("outageState".into(), json!(state));
    properties.insert("dailyOutageSeries".into(), json!(daily_series));
    properties.insert("observationCount".into(), json!(days.len()));
    properties.insert(
        "keyLevels".into(),
        json!([
            {"type":"window-low","label":"Eleven-day outage low","value":low,"unit":"MW"},
            {"type":"window-midpoint","label":"Eleven-day outage midpoint","value":midpoint,"unit":"MW"},
            {"type":"window-average","label":"Eleven-day outage average","value":average,"unit":"MW"},
            {"type":"current-total","label":"Current-day outage volume","value":ref_total.unwrap_or(current.5),"unit":"MW"},
            {"type":"window-high","label":"Eleven-day outage high","value":high,"unit":"MW"}
        ]),
    );
    properties.insert(
        "marketStructureAnalysis".into(),
        json!({
            "alias":"MSA",
            "scope":"MISO generation outage volume five days before through five days after the current day",
            "trendState":state,
            "supportLevel":low,
            "resistanceLevel":high,
            "midpointLevel":midpoint,
            "rangePosition":range_position,
            "changeVsPriorDayMw":prior_change,
            "changeIntoNextDayMw":next_day_change,
            "interpretation":"Rising outage volume tightens effective power supply and can lift scarcity pricing, reserve value, natural-gas burn, and power volatility. Category fields are reported as supplied by MISO and may represent overlapping operational classifications; use the reported total/category total rather than assuming a mutually exclusive breakdown."
        }),
    );
    properties.insert(
        "timestampMeaning".into(),
        json!("MISO outage dates are midnight market dates labelled EST and interpreted as fixed Eastern Standard Time, converted to UTC."),
    );
    properties.insert("locationName".into(), json!(context.anchor_label));
    properties.insert(
        "locationType".into(),
        json!("power-generation-outage-monitor"),
    );
    properties.insert("isEventLocation".into(), json!(false));
    properties.insert(
        "geographicMeaning".into(),
        json!("Entity is anchored to the MISO market operations area because outage volume is system-aggregated and the public API does not identify individual plant locations."),
    );
    if let Some(keys) = properties
        .get("correlationKeys")
        .and_then(Value::as_array)
        .cloned()
    {
        let mut keys = keys;
        keys.push(json!("energy:miso-power"));
        keys.push(json!("power-outages:miso"));
        keys.push(json!("market:us-energy"));
        keys.push(json!("commodity:natural-gas"));
        keys.push(json!("theme:grid-stress"));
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
            latitude: 39.978,
            longitude: -86.118,
            anchor_label: "MISO market operations".into(),
            theme: "power-markets".into(),
            asset_class: "energy".into(),
            keywords: vec![],
            related_layers: vec![],
        }
    }

    #[test]
    fn parses_current_and_forward_outage_levels() {
        let payload = br#"{"RefId":"28-Nov-2026 - Total Outage Megawatts: 45,286","Days":[
            {"OutageDate":"2026-11-27 12:00:00 AM","OutageMonthDay":"Nov-27","Unplanned":10000,"Planned":15000,"Forced":11000,"Derated":6000},
            {"OutageDate":"2026-11-28 12:00:00 AM","OutageMonthDay":"Nov-28","Unplanned":11575,"Planned":16529,"Forced":10505,"Derated":6677},
            {"OutageDate":"2026-11-29 12:00:00 AM","OutageMonthDay":"Nov-29","Unplanned":11000,"Planned":16000,"Forced":10000,"Derated":6500}
        ]}"#;
        let entities = parse_miso_generation_outages(payload, "test", &ctx(), 1);
        assert_eq!(entities.len(), 1);
        let entity = &entities[0];
        assert_eq!(entity.properties["totalOutageMw"], json!(45286.0));
        assert_eq!(entity.properties["outageChangeVsPriorDayMw"], json!(3286.0));
        assert_eq!(
            entity.properties["outageChangeIntoNextDayMw"],
            json!(-1786.0)
        );
        assert_eq!(entity.timestamp.to_rfc3339(), "2026-11-28T05:00:00+00:00");
    }
}
