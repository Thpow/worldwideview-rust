use crate::support::valid_coordinates;
use crate::yahoo::{entity_with_context, shared_correlation_properties, SourceContext};
use chrono::{DateTime, FixedOffset, NaiveDateTime, TimeZone, Utc};
use serde_json::{json, Value};
use std::collections::HashMap;
use wwv_core::GeoEntity;

#[derive(Clone, Copy)]
struct ReserveRow {
    timestamp: DateTime<Utc>,
    reserve_margin: f64,
    four_hour_margin: Option<f64>,
    load_forecast: Option<f64>,
    dispatch_max: Option<f64>,
    behind_the_meter: Option<f64>,
    net_scheduled_interchange: Option<f64>,
    stranded: Option<f64>,
    regulation_requirement: Option<f64>,
    spin_requirement: Option<f64>,
    supplemental_requirement: Option<f64>,
    most_severe_single_contingency: Option<f64>,
}

fn number(value: Option<&Value>) -> Option<f64> {
    match value? {
        Value::String(raw) => raw.replace(',', "").parse::<f64>().ok(),
        Value::Number(number) => number.as_f64(),
        _ => None,
    }
    .filter(|number| number.is_finite())
}

fn parse_interval_end(value: &str) -> Option<DateTime<Utc>> {
    let naive = NaiveDateTime::parse_from_str(value.trim(), "%Y-%m-%dT%H:%M:%S").ok()?;
    FixedOffset::west_opt(5 * 60 * 60)?
        .from_local_datetime(&naive)
        .single()
        .map(|timestamp| timestamp.with_timezone(&Utc))
}

fn region_reference(region: &str, context: &SourceContext) -> (f64, f64, String) {
    match region {
        "NorthCentral" => (
            44.977,
            -93.265,
            "MISO North/Central region reference".to_owned(),
        ),
        "South" => (31.200, -92.400, "MISO South region reference".to_owned()),
        _ => (
            context.latitude,
            context.longitude,
            "MISO system market reference".to_owned(),
        ),
    }
}

fn scarcity_state(reserve_pct: Option<f64>) -> &'static str {
    match reserve_pct {
        Some(pct) if pct <= 0.0 => "negative-reserve-margin",
        Some(pct) if pct < 5.0 => "tight-reserve-margin",
        Some(pct) if pct < 10.0 => "limited-reserve-margin",
        Some(_) => "adequate-reserve-margin",
        None => "reserve-margin-unavailable",
    }
}

pub fn parse_miso_reserve_margin(
    bytes: &[u8],
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
) -> Vec<GeoEntity> {
    if !valid_coordinates(context.latitude, context.longitude) || limit == 0 {
        return vec![];
    }
    let Ok(rows) = serde_json::from_slice::<Vec<Value>>(bytes) else {
        return vec![];
    };
    let now = Utc::now();
    let mut regions: HashMap<String, Vec<ReserveRow>> = HashMap::new();
    for row in rows {
        let Some(region) = row.get("region").and_then(Value::as_str) else {
            continue;
        };
        let Some(timestamp) = row
            .get("intervalEndEst")
            .and_then(Value::as_str)
            .and_then(parse_interval_end)
        else {
            continue;
        };
        if timestamp > now {
            continue;
        }
        let Some(reserve_margin) = number(row.get("reserveMargin")) else {
            continue;
        };
        regions
            .entry(region.to_owned())
            .or_default()
            .push(ReserveRow {
                timestamp,
                reserve_margin,
                four_hour_margin: number(row.get("ltEq4hrReserveMargin")),
                load_forecast: number(row.get("loadForecast")),
                dispatch_max: number(row.get("dispatchMax")),
                behind_the_meter: number(row.get("btm")),
                net_scheduled_interchange: number(row.get("nsi")),
                stranded: number(row.get("stranded")),
                regulation_requirement: number(row.get("regReq")),
                spin_requirement: number(row.get("spinReq")),
                supplemental_requirement: number(row.get("suppReq")),
                most_severe_single_contingency: number(row.get("mssgc")),
            });
    }
    let mut names = regions.keys().cloned().collect::<Vec<_>>();
    names.sort_by_key(|name| match name.as_str() {
        "System" => 0,
        "NorthCentral" => 1,
        "South" => 2,
        _ => 3,
    });
    let mut entities = Vec::new();
    for region in names {
        if entities.len() >= limit {
            break;
        }
        let Some(rows) = regions.get_mut(&region) else {
            continue;
        };
        rows.sort_by_key(|row| row.timestamp);
        rows.dedup_by_key(|row| row.timestamp);
        let Some(latest) = rows.last().copied() else {
            continue;
        };
        let latest_market_date = (latest.timestamp - chrono::Duration::hours(5)).date_naive();
        let operating_rows = rows
            .iter()
            .copied()
            .filter(|row| {
                (row.timestamp - chrono::Duration::hours(5)).date_naive() == latest_market_date
            })
            .collect::<Vec<_>>();
        let stats_rows = if operating_rows.is_empty() {
            rows.clone()
        } else {
            operating_rows
        };
        let first = stats_rows.first().copied().unwrap_or(latest);
        let values = stats_rows
            .iter()
            .map(|row| row.reserve_margin)
            .collect::<Vec<_>>();
        let low = values.iter().copied().reduce(f64::min);
        let high = values.iter().copied().reduce(f64::max);
        let midpoint = low.zip(high).map(|(low, high)| (low + high) / 2.0);
        let average =
            (!values.is_empty()).then_some(values.iter().sum::<f64>() / values.len() as f64);
        let change = latest.reserve_margin - first.reserve_margin;
        let change_pct =
            (first.reserve_margin != 0.0).then_some(change / first.reserve_margin.abs());
        let range_position = low.zip(high).and_then(|(low, high)| {
            let range = high - low;
            (range > 0.0).then_some((latest.reserve_margin - low) / range)
        });
        let reserve_pct = latest
            .load_forecast
            .filter(|load| *load != 0.0)
            .map(|load| latest.reserve_margin / load.abs() * 100.0);
        let four_hour_pct = latest
            .load_forecast
            .filter(|load| *load != 0.0)
            .zip(latest.four_hour_margin)
            .map(|(load, margin)| margin / load.abs() * 100.0);
        let state = scarcity_state(reserve_pct);
        let trend_state =
            if change < -250.0 && range_position.is_some_and(|position| position < 0.35) {
                "reserve-margin-tightening"
            } else if change > 250.0 && range_position.is_some_and(|position| position > 0.65) {
                "reserve-margin-loosening"
            } else if change < -250.0 {
                "reserve-margin-declining"
            } else if change > 250.0 {
                "reserve-margin-rising"
            } else {
                "reserve-margin-range-bound"
            };
        let five_pct_level = latest.load_forecast.map(|load| load.abs() * 0.05);
        let ten_pct_level = latest.load_forecast.map(|load| load.abs() * 0.10);
        let (latitude, longitude, reference_label) = region_reference(&region, context);
        let mut regional_context = context.clone();
        regional_context.latitude = latitude;
        regional_context.longitude = longitude;
        regional_context.anchor_label = reference_label;
        let mut entity = entity_with_context(
            format!("miso-reserve-margin-{}", region.to_ascii_lowercase()),
            plugin_id,
            &regional_context,
            latest.timestamp,
            format!("MISO {region} Reserve Margin"),
        );
        let mut properties = shared_correlation_properties(&regional_context);
        properties.insert("newsCategory".into(), json!("power-reserve-scarcity"));
        properties.insert("market".into(), json!("MISO operating reserve margin"));
        properties.insert("region".into(), json!(region));
        properties.insert("reserveMarginMw".into(), json!(latest.reserve_margin));
        properties.insert(
            "withinFourHourReserveMarginMw".into(),
            json!(latest.four_hour_margin),
        );
        properties.insert("loadForecastMw".into(), json!(latest.load_forecast));
        properties.insert("dispatchMaxMw".into(), json!(latest.dispatch_max));
        properties.insert(
            "behindTheMeterGenerationMw".into(),
            json!(latest.behind_the_meter),
        );
        properties.insert(
            "netScheduledInterchangeMw".into(),
            json!(latest.net_scheduled_interchange),
        );
        properties.insert("strandedCapacityMw".into(), json!(latest.stranded));
        properties.insert(
            "regulationRequirementMw".into(),
            json!(latest.regulation_requirement),
        );
        properties.insert("spinRequirementMw".into(), json!(latest.spin_requirement));
        properties.insert(
            "supplementalRequirementMw".into(),
            json!(latest.supplemental_requirement),
        );
        properties.insert(
            "mostSevereSingleContingencyMw".into(),
            json!(latest.most_severe_single_contingency),
        );
        properties.insert("reserveMarginPct".into(), json!(reserve_pct));
        properties.insert(
            "withinFourHourReserveMarginPct".into(),
            json!(four_hour_pct),
        );
        properties.insert("operatingDayLowReserveMarginMw".into(), json!(low));
        properties.insert("operatingDayHighReserveMarginMw".into(), json!(high));
        properties.insert("operatingDayAverageReserveMarginMw".into(), json!(average));
        properties.insert("reserveMarginChangeMw".into(), json!(change));
        properties.insert("reserveMarginChangePct".into(), json!(change_pct));
        properties.insert("operatingDayRangePosition".into(), json!(range_position));
        properties.insert("reserveScarcityState".into(), json!(state));
        properties.insert("observationCount".into(), json!(stats_rows.len()));
        properties.insert("windowObservationCount".into(), json!(rows.len()));
        properties.insert(
            "keyLevels".into(),
            json!([
                {"type":"zero-reserve-margin","label":"No spare reserve margin","value":0.0,"unit":"MW"},
                {"type":"tight-margin-reference","label":"Analytical 5% tight-margin reference","value":five_pct_level,"unit":"MW"},
                {"type":"limited-margin-reference","label":"Analytical 10% limited-margin reference","value":ten_pct_level,"unit":"MW"},
                {"type":"operating-day-low","label":"Operating-day low reserve margin","value":low,"unit":"MW"},
                {"type":"operating-day-midpoint","label":"Operating-day midpoint reserve margin","value":midpoint,"unit":"MW"},
                {"type":"operating-day-high","label":"Operating-day high reserve margin","value":high,"unit":"MW"},
                {"type":"latest-margin","label":"Latest reserve margin","value":latest.reserve_margin,"unit":"MW"}
            ]),
        );
        properties.insert(
            "marketStructureAnalysis".into(),
            json!({
                "alias":"MSA",
                "scope":"MISO current-day regional real-time reserve margin",
                "trendState":trend_state,
                "supportLevel":low,
                "resistanceLevel":high,
                "midpointLevel":midpoint,
                "rangePosition":range_position,
                "reserveMarginPct":reserve_pct,
                "withinFourHourReserveMarginPct":four_hour_pct,
                "interpretation":"Falling reserve margin signals tighter supply-demand balance and greater power-price volatility, scarcity-pricing, and ancillary-value risk. The 5% and 10% levels are analytical references, not official MISO emergency thresholds."
            }),
        );
        properties.insert(
            "timestampMeaning".into(),
            json!("MISO reserve-margin intervalEndEst timestamps are labelled EST and interpreted as fixed Eastern Standard Time, converted to UTC."),
        );
        properties.insert("locationName".into(), json!(regional_context.anchor_label));
        properties.insert("locationType".into(), json!("power-reserve-margin-region"));
        properties.insert("isEventLocation".into(), json!(false));
        properties.insert(
            "geographicMeaning".into(),
            json!("Coordinates are broad market-region reference points because reserve margin is a zonal/system aggregate rather than a power-plant asset location."),
        );
        if let Some(keys) = properties
            .get("correlationKeys")
            .and_then(Value::as_array)
            .cloned()
        {
            let mut keys = keys;
            keys.push(json!("energy:miso-power"));
            keys.push(json!("power-reserves:miso"));
            keys.push(json!("market:us-energy"));
            keys.push(json!("commodity:natural-gas"));
            keys.push(json!("theme:grid-stress"));
            properties.insert("correlationKeys".into(), json!(keys));
        }
        entity.properties = properties;
        entities.push(entity);
    }
    entities
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx() -> SourceContext {
        SourceContext {
            latitude: 39.978,
            longitude: -86.118,
            anchor_label: "MISO system".into(),
            theme: "power-markets".into(),
            asset_class: "energy".into(),
            keywords: vec![],
            related_layers: vec![],
        }
    }

    #[test]
    fn parses_regional_reserve_margin_series() {
        let payload = br#"[
            {"intervalEndEst":"2026-06-30T23:45:00","region":"System","loadForecast":68000,"reserveMargin":1000,"ltEq4hrReserveMargin":1100},
            {"intervalEndEst":"2026-07-01T14:45:00","region":"System","regReq":900,"spinReq":850,"suppReq":1000,"loadForecast":68000,"dispatchMax":82000,"btm":1100,"nsi":-2000,"stranded":800,"reserveMargin":15000,"ltEq4hrReserveMargin":16000},
            {"intervalEndEst":"2026-07-01T15:00:00","region":"System","regReq":900,"spinReq":850,"suppReq":1000,"loadForecast":68000,"dispatchMax":82000,"btm":1100,"nsi":-2000,"stranded":800,"reserveMargin":14000,"ltEq4hrReserveMargin":15500},
            {"intervalEndEst":"2099-01-01T15:00:00","region":"System","loadForecast":68000,"reserveMargin":100,"ltEq4hrReserveMargin":100},
            {"intervalEndEst":"2026-07-01T15:00:00","region":"South","loadForecast":19000,"dispatchMax":26000,"btm":100,"nsi":20,"stranded":300,"mssgc":1400,"reserveMargin":5000,"ltEq4hrReserveMargin":5200}
        ]"#;
        let entities = parse_miso_reserve_margin(payload, "test", &ctx(), 3);
        assert_eq!(entities.len(), 2);
        let system = entities
            .iter()
            .find(|entity| entity.properties["region"] == json!("System"))
            .unwrap();
        assert_eq!(system.properties["reserveMarginMw"], json!(14000.0));
        assert_eq!(system.properties["reserveMarginChangeMw"], json!(-1000.0));
        assert_eq!(
            system.properties["operatingDayLowReserveMarginMw"],
            json!(14000.0)
        );
        assert_eq!(
            system.properties["marketStructureAnalysis"]["trendState"],
            json!("reserve-margin-tightening")
        );
        assert_eq!(system.timestamp.to_rfc3339(), "2026-07-01T20:00:00+00:00");
        let south = entities
            .iter()
            .find(|entity| entity.properties["region"] == json!("South"))
            .unwrap();
        assert_eq!(south.latitude, 31.2);
    }
}
