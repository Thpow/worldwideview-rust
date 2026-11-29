use crate::support::valid_coordinates;
use crate::yahoo::{entity_with_context, shared_correlation_properties, SourceContext};
use chrono::{DateTime, FixedOffset, TimeZone, Utc};
use serde_json::{json, Value};
use std::collections::HashMap;
use wwv_core::GeoEntity;

fn number(row: &csv::StringRecord, index: usize) -> Option<f64> {
    row.get(index)?
        .trim()
        .parse::<f64>()
        .ok()
        .filter(|value| value.is_finite())
}

fn text(row: &csv::StringRecord, index: usize) -> Option<String> {
    row.get(index)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}

fn nem_timestamp(value: Option<String>) -> Option<DateTime<Utc>> {
    let naive = chrono::NaiveDateTime::parse_from_str(&value?, "%Y/%m/%d %H:%M:%S").ok()?;
    let nem_time = FixedOffset::east_opt(10 * 60 * 60)?;
    Some(
        nem_time
            .from_local_datetime(&naive)
            .single()?
            .with_timezone(&Utc),
    )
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

fn region_profile(region: &str) -> (&'static str, f64, f64) {
    match region {
        "NSW1" => ("New South Wales / Sydney", -33.8688, 151.2093),
        "QLD1" => ("Queensland / Brisbane", -27.4698, 153.0251),
        "SA1" => ("South Australia / Adelaide", -34.9285, 138.6007),
        "TAS1" => ("Tasmania / Hobart", -42.8821, 147.3272),
        "VIC1" => ("Victoria / Melbourne", -37.8136, 144.9631),
        _ => ("National Electricity Market", -35.2809, 149.1300),
    }
}

fn interconnector_profile(id: &str) -> (&'static str, f64, f64) {
    match id {
        "N-Q-MNSP1" => ("Queensland-NSW MNSP interconnector", -28.8, 152.8),
        "NSW1-QLD1" => ("Queensland-NSW interconnector", -29.6, 152.0),
        "NSW1-SA1" => ("South Australia-NSW interconnector", -32.0, 146.5),
        "T-V-MNSP1" => ("Basslink Tasmania-Victoria interconnector", -40.0, 145.8),
        "V-S-MNSP1" => ("Victoria-South Australia MNSP interconnector", -36.5, 140.6),
        "V-SA" => ("Victoria-South Australia interconnector", -36.2, 140.8),
        "VIC1-NSW1" => ("Victoria-NSW interconnector", -36.1, 147.4),
        _ => ("NEM interconnector", -35.2809, 149.1300),
    }
}

fn insert_power_correlations(properties: &mut serde_json::Map<String, Value>, extra: &str) {
    if let Some(keys) = properties
        .get("correlationKeys")
        .and_then(Value::as_array)
        .cloned()
    {
        let mut keys = keys;
        keys.push(json!("energy:australia-power"));
        keys.push(json!("market:australia-energy"));
        keys.push(json!("theme:power-scarcity"));
        keys.push(json!(extra));
        properties.insert("correlationKeys".into(), json!(keys));
    }
}

pub fn parse_aemo_tradingis(
    bytes: &[u8],
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
) -> Vec<GeoEntity> {
    if !valid_coordinates(context.latitude, context.longitude) || limit == 0 {
        return vec![];
    }
    let mut reader = csv::ReaderBuilder::new()
        .has_headers(false)
        .flexible(true)
        .from_reader(bytes);
    let mut prices: HashMap<String, csv::StringRecord> = HashMap::new();
    let mut interconnectors: HashMap<String, csv::StringRecord> = HashMap::new();
    for row in reader.records().map_while(Result::ok) {
        if row.get(0) != Some("D") || row.get(1) != Some("TRADING") {
            continue;
        }
        match row.get(2) {
            Some("PRICE") => {
                if let Some(region) = text(&row, 6) {
                    prices.insert(region, row);
                }
            }
            Some("INTERCONNECTORRES") => {
                if let Some(id) = text(&row, 6) {
                    interconnectors.insert(id, row);
                }
            }
            _ => {}
        }
    }

    let mut entities = Vec::new();
    let mut regions = prices.into_iter().collect::<Vec<_>>();
    regions.sort_by(|(left, _), (right, _)| left.cmp(right));
    for (region, row) in regions {
        if entities.len() >= limit {
            break;
        }
        let Some(price) = number(&row, 8) else {
            continue;
        };
        let timestamp = nem_timestamp(text(&row, 4)).unwrap_or_else(Utc::now);
        let invalid = number(&row, 10).unwrap_or(0.0) != 0.0;
        let price_status = text(&row, 33).unwrap_or_else(|| "UNKNOWN".into());
        let raise_reg = number(&row, 19);
        let lower_reg = number(&row, 27);
        let raise_5min = number(&row, 17);
        let lower_5min = number(&row, 25);
        let state = if invalid {
            "invalid-price"
        } else if price < 0.0 {
            "negative-power-price"
        } else if price >= 1000.0 {
            "extreme-scarcity-pricing"
        } else if price >= 300.0 {
            "scarcity-pricing"
        } else if price >= 100.0 {
            "elevated-power-price"
        } else {
            "normal-power-price"
        };
        let (location, lat, lon) = region_profile(&region);
        let mut entity = entity_with_context(
            format!("aemo-nem-price-{}", slug(&region)),
            plugin_id,
            context,
            timestamp,
            format!("AEMO {region} Power Price"),
        );
        entity.latitude = lat;
        entity.longitude = lon;
        let mut properties = shared_correlation_properties(context);
        properties.insert("newsCategory".into(), json!("power-markets"));
        properties.insert(
            "market".into(),
            json!("AEMO NEM five-minute regional power price"),
        );
        properties.insert("regionId".into(), json!(region));
        properties.insert("locationName".into(), json!(location));
        properties.insert("regionalReferencePriceAudMwh".into(), json!(price));
        properties.insert("priceStatus".into(), json!(price_status));
        properties.insert("raiseRegulationPriceAudMwh".into(), json!(raise_reg));
        properties.insert("lowerRegulationPriceAudMwh".into(), json!(lower_reg));
        properties.insert("raise5MinPriceAudMwh".into(), json!(raise_5min));
        properties.insert("lower5MinPriceAudMwh".into(), json!(lower_5min));
        properties.insert("priceState".into(), json!(state));
        properties.insert("keyLevels".into(), json!([{"type":"negative-price-boundary","label":"Negative price boundary","value":0.0,"unit":"AUD/MWh"},{"type":"current-energy-price","label":"Current regional energy price","value":price,"unit":"AUD/MWh"},{"type":"raise-regulation-price","label":"Raise regulation ancillary price","value":raise_reg,"unit":"AUD/MWh"},{"type":"scarcity-threshold","label":"Scarcity pricing threshold","value":300.0,"unit":"AUD/MWh"}]));
        properties.insert("marketStructureAnalysis".into(), json!({"alias":"MSA","scope":"AEMO five-minute regional power and ancillary-service prices","trendState":state,"supportLevel":0.0,"resistanceLevel":300.0,"currentPrice":price,"raiseRegulationPrice":raise_reg,"lowerRegulationPrice":lower_reg,"interpretation":"NEM regional prices and frequency-control ancillary prices expose real-time scarcity, renewable curtailment pressure, gas generation incentives, and inter-regional power-arbitrage opportunities."}));
        properties.insert("timestampMeaning".into(), json!("AEMO settlement timestamps use fixed National Electricity Market time (UTC+10) and are converted to UTC."));
        properties.insert("locationType".into(), json!("power-market-price"));
        properties.insert("isEventLocation".into(), json!(false));
        insert_power_correlations(&mut properties, &format!("region:{}", slug(&region)));
        entity.properties = properties;
        entities.push(entity);
    }

    let mut links = interconnectors.into_iter().collect::<Vec<_>>();
    links.sort_by(|(left, _), (right, _)| left.cmp(right));
    for (id, row) in links {
        if entities.len() >= limit {
            break;
        }
        let metered_flow = number(&row, 8);
        let calculated_flow = number(&row, 9);
        let Some(flow) = metered_flow.or(calculated_flow) else {
            continue;
        };
        let timestamp = nem_timestamp(text(&row, 4)).unwrap_or_else(Utc::now);
        let losses = number(&row, 10);
        let state = if flow < 0.0 {
            "reverse-interconnector-flow"
        } else if flow > 0.0 {
            "forward-interconnector-flow"
        } else {
            "no-interconnector-flow"
        };
        let (location, lat, lon) = interconnector_profile(&id);
        let mut entity = entity_with_context(
            format!("aemo-nem-interconnector-{}", slug(&id)),
            plugin_id,
            context,
            timestamp,
            format!("AEMO {id} Interconnector Flow"),
        );
        entity.latitude = lat;
        entity.longitude = lon;
        let mut properties = shared_correlation_properties(context);
        properties.insert("newsCategory".into(), json!("power-markets"));
        properties.insert("market".into(), json!("AEMO NEM interconnector flows"));
        properties.insert("interconnectorId".into(), json!(id));
        properties.insert("locationName".into(), json!(location));
        properties.insert("meteredMwFlow".into(), json!(metered_flow));
        properties.insert("mwFlow".into(), json!(calculated_flow));
        properties.insert("currentFlowMw".into(), json!(flow));
        properties.insert("mwLosses".into(), json!(losses));
        properties.insert("flowState".into(), json!(state));
        properties.insert("keyLevels".into(), json!([{"type":"zero-flow","label":"Zero-flow boundary","value":0.0,"unit":"MW"},{"type":"current-flow","label":"Current signed interconnector flow","value":flow,"unit":"MW"},{"type":"losses","label":"Interconnector losses","value":losses,"unit":"MW"}]));
        properties.insert("marketStructureAnalysis".into(), json!({"alias":"MSA","scope":"AEMO five-minute interconnector flows","trendState":state,"supportLevel":0.0,"currentFlowMw":flow,"lossesMw":losses,"interpretation":"Signed NEM interconnector flows show which regions are importing or exporting power, helping agents connect regional price spreads, transmission constraints, fuel stress, and power-arbitrage opportunities. Positive direction follows AEMO's published interconnector convention."}));
        properties.insert("timestampMeaning".into(), json!("AEMO settlement timestamps use fixed National Electricity Market time (UTC+10) and are converted to UTC."));
        properties.insert("locationType".into(), json!("power-interconnector-flow"));
        properties.insert("isEventLocation".into(), json!(false));
        insert_power_correlations(&mut properties, &format!("interconnector:{}", slug(&id)));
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
            latitude: -33.8688,
            longitude: 151.2093,
            anchor_label: "Sydney".into(),
            theme: "power-markets".into(),
            asset_class: "energy".into(),
            keywords: vec![],
            related_layers: vec![],
        }
    }

    #[test]
    fn parses_aemo_prices_interconnectors_and_fixed_nem_time() {
        let data = br#"D,TRADING,INTERCONNECTORRES,2,"2026/11/29 11:00:00",1,NSW1-QLD1,132,-62,114.25,4.08,"2026/11/29 10:55:12"
D,TRADING,PRICE,3,"2026/11/29 11:00:00",1,NSW1,132,350,0,0,"2026/11/29 10:55:12",350,0,0,0,0,0,0,12,12,0,0,0,0,0,0,0,0,0,0,0,0,FIRM
"#;
        let entities = parse_aemo_tradingis(data, "test", &ctx(), 10);
        assert_eq!(entities.len(), 2);
        let price = entities
            .iter()
            .find(|entity| entity.properties.get("regionId") == Some(&json!("NSW1")))
            .unwrap();
        assert_eq!(price.timestamp.to_rfc3339(), "2026-11-29T01:00:00+00:00");
        assert_eq!(price.properties["priceState"], json!("scarcity-pricing"));
        let link = entities
            .iter()
            .find(|entity| entity.properties.get("interconnectorId") == Some(&json!("NSW1-QLD1")))
            .unwrap();
        assert_eq!(link.properties["mwFlow"], json!(114.25));
        assert_eq!(link.properties["currentFlowMw"], json!(-62.0));
        assert_eq!(
            link.properties["flowState"],
            json!("forward-interconnector-flow")
        );
    }
}
