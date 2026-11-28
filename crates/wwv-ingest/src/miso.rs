use crate::support::valid_coordinates;
use crate::yahoo::{entity_with_context, shared_correlation_properties, SourceContext};
use chrono::{DateTime, FixedOffset, NaiveDate, NaiveTime, TimeZone, Utc};
use serde_json::{json, Value};
use wwv_core::GeoEntity;

struct HubProfile {
    node: &'static str,
    slug: &'static str,
    label: &'static str,
    region: &'static str,
    latitude: f64,
    longitude: f64,
}

const HUBS: &[HubProfile] = &[
    HubProfile {
        node: "ILLINOIS.HUB",
        slug: "illinois-hub",
        label: "Illinois Hub",
        region: "Midwest",
        latitude: 41.878,
        longitude: -87.630,
    },
    HubProfile {
        node: "INDIANA.HUB",
        slug: "indiana-hub",
        label: "Indiana Hub",
        region: "Midwest",
        latitude: 39.768,
        longitude: -86.158,
    },
    HubProfile {
        node: "MICHIGAN.HUB",
        slug: "michigan-hub",
        label: "Michigan Hub",
        region: "Midwest",
        latitude: 42.331,
        longitude: -83.045,
    },
    HubProfile {
        node: "MINN.HUB",
        slug: "minnesota-hub",
        label: "Minnesota Hub",
        region: "North",
        latitude: 44.977,
        longitude: -93.265,
    },
    HubProfile {
        node: "ARKANSAS.HUB",
        slug: "arkansas-hub",
        label: "Arkansas Hub",
        region: "South",
        latitude: 34.746,
        longitude: -92.289,
    },
    HubProfile {
        node: "LOUISIANA.HUB",
        slug: "louisiana-hub",
        label: "Louisiana Hub",
        region: "South",
        latitude: 30.451,
        longitude: -91.187,
    },
    HubProfile {
        node: "MS.HUB",
        slug: "mississippi-hub",
        label: "Mississippi Hub",
        region: "South",
        latitude: 32.298,
        longitude: -90.184,
    },
    HubProfile {
        node: "TEXAS.HUB",
        slug: "texas-hub",
        label: "MISO Texas Hub",
        region: "South",
        latitude: 30.080,
        longitude: -94.126,
    },
];

fn number(value: Option<&Value>) -> Option<f64> {
    match value? {
        Value::String(raw) => raw.parse::<f64>().ok(),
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

fn parse_reference_timestamp(ref_id: &str) -> Option<DateTime<Utc>> {
    let (date_raw, interval_raw) = ref_id.split_once(" - Interval ")?;
    let time_raw = interval_raw.split_whitespace().next()?;
    let date = NaiveDate::parse_from_str(date_raw, "%d-%b-%Y").ok()?;
    let time = NaiveTime::parse_from_str(time_raw, "%H:%M").ok()?;
    let naive = date.and_time(time);
    let eastern_standard = FixedOffset::west_opt(5 * 60 * 60)?;
    eastern_standard
        .from_local_datetime(&naive)
        .single()
        .map(|timestamp| timestamp.with_timezone(&Utc))
}

pub fn parse_miso_hub_prices(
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
    let lmp_data = payload.get("LMPData").cloned().unwrap_or(Value::Null);
    let Some(ref_id) = lmp_data.get("RefId").and_then(Value::as_str) else {
        return vec![];
    };
    let Some(timestamp) = parse_reference_timestamp(ref_id) else {
        return vec![];
    };
    let nodes = lmp_data
        .get("FiveMinLMP")
        .and_then(|five_min| five_min.get("PricingNode"))
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut hubs = Vec::new();
    for profile in HUBS {
        let Some(node) = nodes
            .iter()
            .find(|node| node.get("name").and_then(Value::as_str) == Some(profile.node))
        else {
            continue;
        };
        let Some(lmp) = number(node.get("LMP")) else {
            continue;
        };
        hubs.push((profile, node.clone(), lmp));
    }
    let latest_prices = hubs
        .iter()
        .map(|(profile, _, price)| (profile.label, *price))
        .collect::<Vec<_>>();
    let unweighted_average = (!latest_prices.is_empty()).then_some(
        latest_prices.iter().map(|(_, price)| price).sum::<f64>() / latest_prices.len() as f64,
    );
    let highest_hub = latest_prices
        .iter()
        .max_by(|(_, left), (_, right)| left.total_cmp(right));
    let lowest_hub = latest_prices
        .iter()
        .min_by(|(_, left), (_, right)| left.total_cmp(right));
    let cross_hub_spread = highest_hub
        .zip(lowest_hub)
        .map(|((_, high), (_, low))| high - low);
    let cross_hub_midpoint = highest_hub
        .zip(lowest_hub)
        .map(|((_, high), (_, low))| (high + low) / 2.0);
    let regional_averages = ["North", "Midwest", "South"]
        .iter()
        .filter_map(|region| {
            let prices = hubs
                .iter()
                .filter(|(profile, _, _)| profile.region == *region)
                .map(|(_, _, price)| *price)
                .collect::<Vec<_>>();
            (!prices.is_empty())
                .then_some((*region, prices.iter().sum::<f64>() / prices.len() as f64))
        })
        .collect::<Vec<_>>();

    let mut entities = Vec::new();
    for (profile, node, lmp) in hubs {
        let loss_component = number(node.get("MLC"));
        let congestion_component = number(node.get("MCC"));
        let implied_energy_component = loss_component
            .zip(congestion_component)
            .map(|(loss, congestion)| lmp - loss - congestion);
        let premium_to_average = unweighted_average.map(|average| lmp - average);
        let congestion_state = match congestion_component {
            Some(component) if component > 5.0 => "high-positive-congestion",
            Some(component) if component < -5.0 => "high-negative-congestion",
            Some(component) if component.abs() > 1.0 => "moderate-congestion",
            Some(_) => "low-congestion",
            None => "unknown-congestion",
        };
        let mut hub_context = context.clone();
        hub_context.latitude = profile.latitude;
        hub_context.longitude = profile.longitude;
        hub_context.anchor_label = format!("MISO {}", profile.label);
        let display_name = format!("MISO {} Real-Time Power Price", profile.label);
        let mut entity = entity_with_context(
            profile.slug.to_owned(),
            plugin_id,
            &hub_context,
            timestamp,
            display_name,
        );
        let mut properties = shared_correlation_properties(&hub_context);
        properties.insert("newsCategory".into(), json!("power-market-price"));
        properties.insert("market".into(), json!("MISO electricity market"));
        properties.insert("pricingNode".into(), json!(profile.node));
        properties.insert("hubName".into(), json!(profile.label));
        properties.insert("marketRegion".into(), json!(profile.region));
        properties.insert("currentLmp".into(), json!(lmp));
        properties.insert("priceUnit".into(), json!("USD/MWh"));
        properties.insert("lossComponent".into(), json!(loss_component));
        properties.insert("congestionComponent".into(), json!(congestion_component));
        properties.insert(
            "impliedEnergyComponent".into(),
            json!(implied_energy_component),
        );
        properties.insert("regulationMcp".into(), Value::Null);
        properties.insert("regulationMileageMcp".into(), Value::Null);
        properties.insert("spinningReserveMcp".into(), Value::Null);
        properties.insert("supplementalReserveMcp".into(), Value::Null);
        properties.insert("shortTermReserveMcp".into(), Value::Null);
        properties.insert("rampUpMcp".into(), Value::Null);
        properties.insert("rampDownMcp".into(), Value::Null);
        properties.insert("ancillaryPricesAvailable".into(), json!(false));
        properties.insert(
            "ancillaryPriceMeaning".into(),
            json!("MISO consolidated hub rows carry zero placeholders for ancillary-service MCPs because reserve prices are zonal rather than hub-specific. Null means unavailable here, not a zero reserve price; use MISO ancillary-service MCP data for zonal reserve prices."),
        );
        properties.insert(
            "unweightedSelectedHubAverage".into(),
            json!(unweighted_average),
        );
        properties.insert(
            "premiumToUnweightedSelectedHubAverage".into(),
            json!(premium_to_average),
        );
        properties.insert(
            "highestPricedHub".into(),
            json!(highest_hub.map(|(hub, _)| hub)),
        );
        properties.insert(
            "lowestPricedHub".into(),
            json!(lowest_hub.map(|(hub, _)| hub)),
        );
        properties.insert("crossHubPriceSpread".into(), json!(cross_hub_spread));
        properties.insert("pricedHubCount".into(), json!(latest_prices.len()));
        properties.insert(
            "regionalHubAverages".into(),
            json!(regional_averages
                .iter()
                .map(|(region, price)| json!({"region":region,"unweightedAveragePrice":price}))
                .collect::<Vec<_>>()),
        );
        properties.insert("congestionState".into(), json!(congestion_state));
        properties.insert(
            "keyLevels".into(),
            json!([
                {"type":"cross-hub-low","label":"Lowest selected MISO hub price","value":lowest_hub.map(|(_, price)| *price),"unit":"USD/MWh"},
                {"type":"cross-hub-average","label":"Unweighted selected MISO hub average","value":unweighted_average,"unit":"USD/MWh"},
                {"type":"latest-hub-price","label":"Latest hub price","value":lmp,"unit":"USD/MWh"},
                {"type":"cross-hub-high","label":"Highest selected MISO hub price","value":highest_hub.map(|(_, price)| *price),"unit":"USD/MWh"}
            ]),
        );
        properties.insert(
            "marketStructureAnalysis".into(),
            json!({
                "alias":"MSA",
                "scope":"MISO current five-minute consolidated hub price snapshot",
                "trendState":"single-interval-spatial-structure",
                "supportLevel":lowest_hub.map(|(_, price)| *price),
                "resistanceLevel":highest_hub.map(|(_, price)| *price),
                "midpointLevel":cross_hub_midpoint,
                "crossHubSpread":cross_hub_spread,
                "congestionState":congestion_state,
                "interpretation":"MISO hub LMPs expose Midwest/South power scarcity, transmission congestion, natural-gas generation demand, and regional power-flow stress. The feed is a current-interval snapshot; support/resistance levels here are spatial cross-hub levels rather than time-series highs."
            }),
        );
        properties.insert(
            "timestampMeaning".into(),
            json!("End time of the MISO five-minute pricing interval in fixed Eastern Standard Time (EST year-round), converted to UTC from the payload reference identifier."),
        );
        properties.insert("locationName".into(), json!(profile.label));
        properties.insert("locationType".into(), json!("power-trading-hub"));
        properties.insert("isEventLocation".into(), json!(false));
        properties.insert(
            "geographicMeaning".into(),
            json!("Coordinates are approximate representative centroids of the named MISO trading hub region, not physical power plants or substations."),
        );
        if let Some(keys) = properties
            .get("correlationKeys")
            .and_then(Value::as_array)
            .cloned()
        {
            let mut keys = keys;
            keys.push(json!("energy:miso-power"));
            keys.push(json!(format!("power-hub:{}", slug(profile.node))));
            keys.push(json!(format!(
                "power-region:{}",
                profile.region.to_ascii_lowercase()
            )));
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
            anchor_label: "Chicago".into(),
            theme: "power-markets".into(),
            asset_class: "energy".into(),
            keywords: vec![],
            related_layers: vec![],
        }
    }

    #[test]
    fn parses_hub_components_spreads_and_eastern_timestamp() {
        let data = br#"{"LMPData":{"RefId":"28-Nov-2026 - Interval 13:40 EST","FiveMinLMP":{"HourAndMin":"13:40","PricingNode":[
            {"name":"ILLINOIS.HUB","region":"Midwest","LMP":"18.19","MLC":"-0.30","MCC":"0.20","REGMCP":"0.00","REGMILEAGEMCP":"0.00","SPINMCP":"0.00","SUPPMCP":"0.00","STRMCP":"0","RCUPMCP":"0","RCDOWNMCP":"0"},
            {"name":"MICHIGAN.HUB","region":"Midwest","LMP":"20.14","MLC":"0.30","MCC":"1.20","REGMCP":"0.00","REGMILEAGEMCP":"0.00","SPINMCP":"0.00","SUPPMCP":"0.00","STRMCP":"0","RCUPMCP":"0","RCDOWNMCP":"0"},
            {"name":"MS.HUB","region":"South","LMP":"17.41","MLC":"-0.40","MCC":"0.10","REGMCP":"0.00","REGMILEAGEMCP":"0.00","SPINMCP":"0.00","SUPPMCP":"0.00","STRMCP":"0","RCUPMCP":"0","RCDOWNMCP":"0"}
        ]}}}"#;
        let entities = parse_miso_hub_prices(data, "test", &ctx(), 10);
        assert_eq!(entities.len(), 3);
        let illinois = entities
            .iter()
            .find(|entity| entity.properties["hubName"] == json!("Illinois Hub"))
            .unwrap();
        assert_eq!(illinois.properties["currentLmp"], json!(18.19));
        assert_eq!(
            illinois.properties["impliedEnergyComponent"],
            json!(18.290000000000003)
        );
        assert_eq!(
            illinois.properties["crossHubPriceSpread"],
            json!(2.7300000000000004)
        );
        assert_eq!(
            illinois.properties["marketStructureAnalysis"]["midpointLevel"],
            json!(18.775)
        );
        assert_eq!(illinois.properties["regulationMcp"], Value::Null);
        assert_eq!(
            illinois.properties["ancillaryPricesAvailable"],
            json!(false)
        );
        assert_eq!(illinois.timestamp.to_rfc3339(), "2026-11-28T18:40:00+00:00");
        assert!(illinois.properties["correlationKeys"]
            .as_array()
            .unwrap()
            .contains(&json!("energy:miso-power")));
    }

    #[test]
    fn fixed_est_timestamp_does_not_follow_daylight_time() {
        let winter = parse_reference_timestamp("28-Nov-2026 - Interval 13:40 EST").unwrap();
        let summer = parse_reference_timestamp("01-Jul-2026 - Interval 13:40 EST").unwrap();
        assert_eq!(winter.to_rfc3339(), "2026-11-28T18:40:00+00:00");
        assert_eq!(summer.to_rfc3339(), "2026-07-01T18:40:00+00:00");
    }
}
