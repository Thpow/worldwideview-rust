use crate::support::valid_coordinates;
use crate::yahoo::{entity_with_context, shared_correlation_properties, SourceContext};
use chrono::{DateTime, FixedOffset, NaiveDateTime, TimeZone, Utc};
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

fn parse_est_naive(naive: NaiveDateTime) -> Option<DateTime<Utc>> {
    FixedOffset::west_opt(5 * 60 * 60)?
        .from_local_datetime(&naive)
        .single()
        .map(|timestamp| timestamp.with_timezone(&Utc))
}

fn parse_period(value: &str) -> Option<DateTime<Utc>> {
    NaiveDateTime::parse_from_str(value.trim(), "%Y-%m-%dT%H:%M:%S")
        .ok()
        .and_then(parse_est_naive)
}

fn parse_ref_id(value: &str) -> Option<DateTime<Utc>> {
    let (date_raw, interval_raw) = value.split_once(" - Interval ")?;
    let time_raw = interval_raw.split_whitespace().next()?;
    let naive =
        NaiveDateTime::parse_from_str(&format!("{date_raw} {time_raw}"), "%d-%b-%Y %H:%M").ok()?;
    parse_est_naive(naive)
}

fn congestion_state(max_abs_price: f64, count: usize) -> &'static str {
    if count == 0 {
        "no-current-binding-constraints"
    } else if max_abs_price >= 100.0 {
        "severe-transmission-congestion"
    } else if max_abs_price >= 25.0 {
        "elevated-transmission-congestion"
    } else {
        "active-transmission-congestion"
    }
}

pub fn parse_miso_binding_constraints(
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
    let rows = payload
        .get("Constraint")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let ref_timestamp = payload
        .get("RefId")
        .and_then(Value::as_str)
        .and_then(parse_ref_id);
    let mut constraints = rows
        .iter()
        .filter_map(|row| {
            let name = row.get("Name").and_then(Value::as_str)?.trim();
            if name.is_empty() {
                return None;
            }
            let shadow_price = number(row.get("Price"));
            let timestamp = row
                .get("Period")
                .and_then(Value::as_str)
                .and_then(parse_period);
            Some((name.to_owned(), shadow_price, timestamp, row))
        })
        .collect::<Vec<_>>();
    let latest_timestamp = constraints
        .iter()
        .filter_map(|(_, _, timestamp, _)| *timestamp)
        .max()
        .or(ref_timestamp);
    let Some(latest_timestamp) = latest_timestamp else {
        return vec![];
    };
    constraints.sort_by(|a, b| {
        b.1.map_or(0.0, f64::abs)
            .partial_cmp(&a.1.map_or(0.0, f64::abs))
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.0.cmp(&b.0))
    });
    let prices = constraints
        .iter()
        .filter_map(|(_, price, _, _)| *price)
        .collect::<Vec<_>>();
    let count = constraints.len();
    let low = prices.iter().copied().reduce(f64::min);
    let high = prices.iter().copied().reduce(f64::max);
    let midpoint = low.zip(high).map(|(low, high)| (low + high) / 2.0);
    let max_abs = prices.iter().copied().map(f64::abs).reduce(f64::max);
    let average_abs = (!prices.is_empty())
        .then_some(prices.iter().map(|price| price.abs()).sum::<f64>() / prices.len() as f64);
    let positive_count = prices.iter().filter(|price| **price > 0.0).count();
    let negative_count = prices.iter().filter(|price| **price < 0.0).count();
    let max_abs_price = max_abs.unwrap_or(0.0);
    let state = congestion_state(max_abs_price, count);
    let top_constraints = constraints
        .iter()
        .take(10)
        .map(|(name, price, timestamp, row)| {
            json!({
                "name":name,
                "shadowPrice":price,
                "absoluteShadowPrice":price.map(f64::abs),
                "timestamp":timestamp.map(|timestamp| timestamp.to_rfc3339()),
                "override":row.get("OVERRIDE").and_then(Value::as_str),
                "curveType":row.get("CURVETYPE").and_then(Value::as_str),
                "breakpoints":[
                    {"breakpoint":number(row.get("BP1")),"price":number(row.get("PC1"))},
                    {"breakpoint":number(row.get("BP2")),"price":number(row.get("PC2"))}
                ]
            })
        })
        .collect::<Vec<_>>();
    let binding_names = constraints
        .iter()
        .take(10)
        .map(|(name, _, _, _)| json!(name))
        .collect::<Vec<_>>();

    let mut entity = entity_with_context(
        "miso-binding-constraints".to_owned(),
        plugin_id,
        context,
        latest_timestamp,
        "MISO Real-Time Binding Constraints".to_owned(),
    );
    let mut properties = shared_correlation_properties(context);
    properties.insert(
        "newsCategory".into(),
        json!("power-transmission-congestion"),
    );
    properties.insert("market".into(), json!("MISO transmission congestion"));
    properties.insert("constraintCount".into(), json!(count));
    properties.insert("constraintNames".into(), json!(binding_names));
    properties.insert("topConstraints".into(), json!(top_constraints));
    properties.insert("shadowPriceLowUsdMwh".into(), json!(low));
    properties.insert("shadowPriceHighUsdMwh".into(), json!(high));
    properties.insert("shadowPriceMidpointUsdMwh".into(), json!(midpoint));
    properties.insert("maxAbsoluteShadowPriceUsdMwh".into(), json!(max_abs));
    properties.insert(
        "averageAbsoluteShadowPriceUsdMwh".into(),
        json!(average_abs),
    );
    properties.insert("positiveShadowPriceCount".into(), json!(positive_count));
    properties.insert("negativeShadowPriceCount".into(), json!(negative_count));
    properties.insert("congestionState".into(), json!(state));
    properties.insert(
        "keyLevels".into(),
        json!([
            {"type":"zero-shadow-price","label":"No congestion rent","value":0.0,"unit":"USD/MWh"},
            {"type":"signed-low","label":"Current signed shadow-price low","value":low,"unit":"USD/MWh"},
            {"type":"signed-midpoint","label":"Current signed shadow-price midpoint","value":midpoint,"unit":"USD/MWh"},
            {"type":"signed-high","label":"Current signed shadow-price high","value":high,"unit":"USD/MWh"},
            {"type":"elevated-severity","label":"Analytical elevated congestion severity","value":25.0,"unit":"USD/MWh"},
            {"type":"severe-severity","label":"Analytical severe congestion severity","value":100.0,"unit":"USD/MWh"}
        ]),
    );
    properties.insert(
        "marketStructureAnalysis".into(),
        json!({
            "alias":"MSA",
            "scope":"MISO current real-time binding transmission constraints",
            "trendState":state,
            "supportLevel":low,
            "resistanceLevel":high,
            "midpointLevel":midpoint,
            "constraintCount":count,
            "maxAbsoluteShadowPriceUsdMwh":max_abs,
            "averageAbsoluteShadowPriceUsdMwh":average_abs,
            "interpretation":"Binding constraints create locational congestion price separation and can rapidly change power-spread, volatility, and generation-dispatch economics. Sign conventions are source-native; absolute shadow price is used for severity. The 25 and 100 USD/MWh levels are analytical reference thresholds, not official MISO limits."
        }),
    );
    properties.insert(
        "timestampMeaning".into(),
        json!("MISO constraint Period/RefId timestamps are labelled EST and interpreted as fixed Eastern Standard Time, converted to UTC."),
    );
    properties.insert("locationName".into(), json!(context.anchor_label));
    properties.insert(
        "locationType".into(),
        json!("transmission-congestion-monitor"),
    );
    properties.insert("isEventLocation".into(), json!(false));
    properties.insert(
        "geographicMeaning".into(),
        json!("Entity is anchored to the MISO market operations area because the public API does not publish reliable substation or transmission-element coordinates for each named constraint."),
    );
    if let Some(keys) = properties
        .get("correlationKeys")
        .and_then(Value::as_array)
        .cloned()
    {
        let mut keys = keys;
        keys.push(json!("energy:miso-power"));
        keys.push(json!("power-congestion:miso"));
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
    fn parses_binding_constraint_market_snapshot() {
        let payload = br#"{"RefId":"28-Nov-2026 - Interval 15:00 EST","Constraint":[
            {"Name":"Alpha_Beta_345_kV","Period":"2026-11-28T15:00:00","Price":"-110.4","OVERRIDE":"","CURVETYPE":"X","BP1":"10","PC1":"20","BP2":"30","PC2":"40"},
            {"Name":"Gamma_Delta_138_kV","Period":"2026-11-28T15:00:00","Price":"30.2","OVERRIDE":"Y","CURVETYPE":"","BP1":"","PC1":"","BP2":"","PC2":""}
        ]}"#;
        let entities = parse_miso_binding_constraints(payload, "test", &ctx(), 1);
        assert_eq!(entities.len(), 1);
        let entity = &entities[0];
        assert_eq!(entity.properties["constraintCount"], json!(2));
        assert_eq!(
            entity.properties["maxAbsoluteShadowPriceUsdMwh"],
            json!(110.4)
        );
        assert_eq!(
            entity.properties["congestionState"],
            json!("severe-transmission-congestion")
        );
        assert_eq!(
            entity.properties["topConstraints"][0]["name"],
            json!("Alpha_Beta_345_kV")
        );
        assert_eq!(entity.timestamp.to_rfc3339(), "2026-11-28T20:00:00+00:00");
    }

    #[test]
    fn empty_constraint_list_is_still_a_valid_market_state() {
        let payload = br#"{"RefId":"01-Jul-2026 - Interval 15:00 EST","Constraint":[]}"#;
        let entities = parse_miso_binding_constraints(payload, "test", &ctx(), 1);
        assert_eq!(entities.len(), 1);
        assert_eq!(entities[0].properties["constraintCount"], json!(0));
        assert_eq!(
            entities[0].properties["congestionState"],
            json!("no-current-binding-constraints")
        );
        assert_eq!(
            entities[0].timestamp.to_rfc3339(),
            "2026-07-01T20:00:00+00:00"
        );
    }
}
