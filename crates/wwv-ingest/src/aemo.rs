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

pub fn parse_aemo_dispatchis(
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
    let mut regions: HashMap<String, csv::StringRecord> = HashMap::new();
    let mut interconnectors: HashMap<String, csv::StringRecord> = HashMap::new();
    for row in reader.records().map_while(Result::ok) {
        if row.get(0) != Some("D") || row.get(1) != Some("DISPATCH") {
            continue;
        }
        match row.get(2) {
            Some("REGIONSUM") => {
                if let Some(region) = text(&row, 6) {
                    regions.insert(region, row);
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
    let mut regions = regions.into_iter().collect::<Vec<_>>();
    regions.sort_by(|(left, _), (right, _)| left.cmp(right));
    for (region, row) in regions {
        if entities.len() >= limit {
            break;
        }
        let Some(total_demand) = number(&row, 9) else {
            continue;
        };
        let timestamp = nem_timestamp(text(&row, 4)).unwrap_or_else(Utc::now);
        let available_generation = number(&row, 10);
        let available_load = number(&row, 11);
        let demand_forecast = number(&row, 12);
        let dispatchable_generation = number(&row, 13);
        let dispatchable_load = number(&row, 14);
        let net_interchange = number(&row, 15);
        let excess_generation = number(&row, 16);
        let cleared_supply = number(&row, 69);
        let intermittent_generation = number(&row, 104);
        let solar_uigf = number(&row, 109);
        let wind_uigf = number(&row, 110);
        let solar_cleared = number(&row, 111);
        let wind_cleared = number(&row, 112);
        let storage_energy = number(&row, 124);
        let storage_generation = number(&row, 127);
        let storage_load = number(&row, 128);
        let supply_margin = available_generation.map(|supply| supply - total_demand);
        let reserve_margin_pct = supply_margin
            .and_then(|margin| (total_demand != 0.0).then_some(margin / total_demand * 100.0));
        let renewable_output = solar_cleared
            .zip(wind_cleared)
            .map(|(solar, wind)| solar + wind)
            .or(solar_cleared)
            .or(wind_cleared)
            .or(intermittent_generation);
        let renewable_share = renewable_output
            .and_then(|output| (total_demand != 0.0).then_some(output / total_demand));
        let state = if supply_margin.is_some_and(|margin| margin < 0.0) {
            "supply-shortfall"
        } else if reserve_margin_pct.is_some_and(|margin| margin < 10.0) {
            "critical-reserve-margin"
        } else if reserve_margin_pct.is_some_and(|margin| margin < 20.0) {
            "tight-reserve-margin"
        } else if renewable_share.is_some_and(|share| share >= 0.5) {
            "high-renewable-penetration"
        } else {
            "normal-dispatch-balance"
        };
        let (location, lat, lon) = region_profile(&region);
        let mut entity = entity_with_context(
            format!("aemo-dispatch-region-{}", slug(&region)),
            plugin_id,
            context,
            timestamp,
            format!("AEMO {region} Dispatch Balance"),
        );
        entity.latitude = lat;
        entity.longitude = lon;
        let mut properties = shared_correlation_properties(context);
        properties.insert("newsCategory".into(), json!("power-markets"));
        properties.insert("market".into(), json!("AEMO NEM regional dispatch balance"));
        properties.insert("regionId".into(), json!(region));
        properties.insert("locationName".into(), json!(location));
        properties.insert("totalDemandMw".into(), json!(total_demand));
        properties.insert("availableGenerationMw".into(), json!(available_generation));
        properties.insert("availableLoadMw".into(), json!(available_load));
        properties.insert("demandForecastErrorMw".into(), json!(demand_forecast));
        properties.insert(
            "dispatchableGenerationMw".into(),
            json!(dispatchable_generation),
        );
        properties.insert("dispatchableLoadMw".into(), json!(dispatchable_load));
        properties.insert("netInterchangeMw".into(), json!(net_interchange));
        properties.insert("excessGenerationMw".into(), json!(excess_generation));
        properties.insert("clearedSupplyMw".into(), json!(cleared_supply));
        properties.insert("supplyDemandMarginMw".into(), json!(supply_margin));
        properties.insert("reserveMarginPct".into(), json!(reserve_margin_pct));
        properties.insert("renewableOutputMw".into(), json!(renewable_output));
        properties.insert("renewableShare".into(), json!(renewable_share));
        properties.insert(
            "intermittentGenerationMw".into(),
            json!(intermittent_generation),
        );
        properties.insert("solarUigfMw".into(), json!(solar_uigf));
        properties.insert("windUigfMw".into(), json!(wind_uigf));
        properties.insert("solarClearedMw".into(), json!(solar_cleared));
        properties.insert("windClearedMw".into(), json!(wind_cleared));
        properties.insert("storageEnergyMwh".into(), json!(storage_energy));
        properties.insert("storageGenerationMw".into(), json!(storage_generation));
        properties.insert("storageLoadMw".into(), json!(storage_load));
        properties.insert("dispatchState".into(), json!(state));
        properties.insert("keyLevels".into(), json!([{"type":"total-demand","label":"Regional total demand","value":total_demand,"unit":"MW"},{"type":"available-generation","label":"Available generation","value":available_generation,"unit":"MW"},{"type":"renewable-output","label":"Cleared wind plus solar output","value":renewable_output,"unit":"MW"},{"type":"net-interchange","label":"Net interconnector support","value":net_interchange,"unit":"MW"}]));
        properties.insert("marketStructureAnalysis".into(), json!({"alias":"MSA","scope":"AEMO five-minute regional dispatch balance","trendState":state,"supportLevel":total_demand,"resistanceLevel":available_generation,"reserveMarginPct":reserve_margin_pct,"renewableShare":renewable_share,"netInterchangeMw":net_interchange,"interpretation":"Regional dispatch balances expose real-time scarcity, renewable supply pressure, storage discharge, and interconnector dependence before or alongside power-price spikes."}));
        properties.insert("timestampMeaning".into(), json!("AEMO settlement timestamps use fixed National Electricity Market time (UTC+10) and are converted to UTC."));
        properties.insert("locationType".into(), json!("power-dispatch-balance"));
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
        let metered_flow = number(&row, 9);
        let calculated_flow = number(&row, 10);
        let Some(flow) = metered_flow.or(calculated_flow) else {
            continue;
        };
        let timestamp = nem_timestamp(text(&row, 4)).unwrap_or_else(Utc::now);
        let losses = number(&row, 11);
        let marginal_value = number(&row, 12);
        let violation_degree = number(&row, 13);
        let export_limit = number(&row, 15);
        let import_limit = number(&row, 16);
        let directional_limit = if flow >= 0.0 {
            export_limit.map(f64::abs)
        } else {
            import_limit.map(f64::abs)
        };
        let utilization =
            directional_limit.and_then(|limit| (limit != 0.0).then_some(flow.abs() / limit));
        let state = if violation_degree.is_some_and(|violation| violation != 0.0) {
            "violating-interconnector-constraint"
        } else if utilization.is_some_and(|value| value >= 0.95) {
            "binding-interconnector-limit"
        } else if utilization.is_some_and(|value| value >= 0.8) {
            "congested-interconnector"
        } else if flow < 0.0 {
            "reverse-interconnector-flow"
        } else {
            "normal-interconnector-flow"
        };
        let (location, lat, lon) = interconnector_profile(&id);
        let mut entity = entity_with_context(
            format!("aemo-dispatch-interconnector-{}", slug(&id)),
            plugin_id,
            context,
            timestamp,
            format!("AEMO {id} Dispatch Interconnector"),
        );
        entity.latitude = lat;
        entity.longitude = lon;
        let mut properties = shared_correlation_properties(context);
        properties.insert("newsCategory".into(), json!("power-markets"));
        properties.insert(
            "market".into(),
            json!("AEMO NEM dispatch interconnector constraints"),
        );
        properties.insert("interconnectorId".into(), json!(id));
        properties.insert("locationName".into(), json!(location));
        properties.insert("meteredMwFlow".into(), json!(metered_flow));
        properties.insert("mwFlow".into(), json!(calculated_flow));
        properties.insert("currentFlowMw".into(), json!(flow));
        properties.insert("mwLosses".into(), json!(losses));
        properties.insert("marginalValueAudMwh".into(), json!(marginal_value));
        properties.insert("violationDegreeMw".into(), json!(violation_degree));
        properties.insert("exportLimitMw".into(), json!(export_limit));
        properties.insert("importLimitMw".into(), json!(import_limit));
        properties.insert("directionalLimitMw".into(), json!(directional_limit));
        properties.insert("limitUtilization".into(), json!(utilization));
        properties.insert("flowState".into(), json!(state));
        properties.insert("keyLevels".into(), json!([{"type":"zero-flow","label":"Zero-flow boundary","value":0.0,"unit":"MW"},{"type":"current-flow","label":"Current signed interconnector flow","value":flow,"unit":"MW"},{"type":"directional-limit","label":"Directional transfer limit","value":directional_limit,"unit":"MW"},{"type":"marginal-value","label":"Constraint marginal value","value":marginal_value,"unit":"AUD/MWh"}]));
        properties.insert("marketStructureAnalysis".into(), json!({"alias":"MSA","scope":"AEMO five-minute constrained interconnector flows","trendState":state,"supportLevel":0.0,"resistanceLevel":directional_limit,"currentFlowMw":flow,"limitUtilization":utilization,"marginalValue":marginal_value,"interpretation":"Interconnector limit utilization and marginal values reveal transmission congestion, regional power-arbitrage constraints, and the economic value of additional transfer capacity."}));
        properties.insert("timestampMeaning".into(), json!("AEMO settlement timestamps use fixed National Electricity Market time (UTC+10) and are converted to UTC."));
        properties.insert(
            "locationType".into(),
            json!("power-interconnector-constraint"),
        );
        properties.insert("isEventLocation".into(), json!(false));
        insert_power_correlations(&mut properties, &format!("interconnector:{}", slug(&id)));
        entity.properties = properties;
        entities.push(entity);
    }
    entities
}

fn numeric_series(
    rows: &[(DateTime<Utc>, csv::StringRecord)],
    index: usize,
) -> Vec<(DateTime<Utc>, f64)> {
    rows.iter()
        .filter_map(|(timestamp, row)| number(row, index).map(|value| (*timestamp, value)))
        .collect()
}

fn forward_curve_points(series: &[(DateTime<Utc>, f64)], count: usize) -> Vec<Value> {
    series
        .iter()
        .take(count)
        .map(|(timestamp, value)| json!({"timestamp": timestamp.to_rfc3339(), "value": value}))
        .collect()
}

fn max_abs_ramp(series: &[(DateTime<Utc>, f64)]) -> Option<f64> {
    series
        .windows(2)
        .map(|window| (window[1].1 - window[0].1).abs())
        .max_by(|left, right| left.partial_cmp(right).unwrap_or(std::cmp::Ordering::Equal))
}

fn predispatch_directional_limit(
    flow: f64,
    export_limit: Option<f64>,
    import_limit: Option<f64>,
) -> Option<f64> {
    let same_direction = [export_limit, import_limit]
        .into_iter()
        .flatten()
        .filter(|limit| {
            if flow > 0.0 {
                *limit >= 0.0
            } else if flow < 0.0 {
                *limit <= 0.0
            } else {
                true
            }
        })
        .map(f64::abs)
        .filter(|limit| *limit != 0.0)
        .collect::<Vec<_>>();
    same_direction
        .into_iter()
        .min_by(|left, right| left.partial_cmp(right).unwrap_or(std::cmp::Ordering::Equal))
        .or_else(|| {
            if flow >= 0.0 {
                export_limit.map(f64::abs)
            } else {
                import_limit.map(f64::abs)
            }
        })
}

pub fn parse_aemo_predispatch(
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
    let mut prices: HashMap<String, Vec<(DateTime<Utc>, csv::StringRecord)>> = HashMap::new();
    let mut solutions: HashMap<String, Vec<(DateTime<Utc>, csv::StringRecord)>> = HashMap::new();
    let mut links: HashMap<String, Vec<(DateTime<Utc>, csv::StringRecord)>> = HashMap::new();
    for row in reader.records().map_while(Result::ok) {
        if row.get(0) != Some("D") || row.get(1) != Some("PREDISPATCH") {
            continue;
        }
        let timestamp_index = match row.get(2) {
            Some("REGION_PRICES") => 28,
            Some("REGION_SOLUTION") => 66,
            Some("INTERCONNECTOR_SOLN") => 15,
            _ => continue,
        };
        let Some(timestamp) = nem_timestamp(text(&row, timestamp_index)) else {
            continue;
        };
        match row.get(2) {
            Some("REGION_PRICES") => {
                if let Some(region) = text(&row, 6) {
                    prices.entry(region).or_default().push((timestamp, row));
                }
            }
            Some("REGION_SOLUTION") => {
                if let Some(region) = text(&row, 6) {
                    solutions.entry(region).or_default().push((timestamp, row));
                }
            }
            Some("INTERCONNECTOR_SOLN") => {
                if let Some(id) = text(&row, 6) {
                    links.entry(id).or_default().push((timestamp, row));
                }
            }
            _ => {}
        }
    }

    let mut entities = Vec::new();
    let mut regions = prices.keys().cloned().collect::<Vec<_>>();
    regions.sort();
    for region in regions {
        if entities.len() >= limit {
            break;
        }
        let Some(price_rows) = prices.get_mut(&region) else {
            continue;
        };
        price_rows.sort_by_key(|(timestamp, _)| *timestamp);
        let price_series = numeric_series(price_rows, 9);
        if price_series.len() < 2 {
            continue;
        }
        let first_price = price_series[0].1;
        let peak = price_series
            .iter()
            .map(|(_, value)| *value)
            .fold(f64::NEG_INFINITY, f64::max);
        let trough = price_series
            .iter()
            .map(|(_, value)| *value)
            .fold(f64::INFINITY, f64::min);
        let average =
            price_series.iter().map(|(_, value)| value).sum::<f64>() / price_series.len() as f64;
        let spread = peak - trough;
        let ramp = max_abs_ramp(&price_series);
        let negative_periods = price_series
            .iter()
            .filter(|(_, value)| *value < 0.0)
            .count();
        let horizon_end = price_series.last().map(|(timestamp, _)| *timestamp);
        let state = if negative_periods > 0 {
            "negative-forward-prices"
        } else if peak >= 300.0 {
            "forward-scarcity-spike"
        } else if ramp.is_some_and(|value| value >= 50.0) || spread >= 100.0 {
            "volatile-forward-curve"
        } else if peak >= 100.0 {
            "elevated-forward-prices"
        } else {
            "normal-forward-curve"
        };

        let mut solution_stats = serde_json::Map::new();
        if let Some(solution_rows) = solutions.get_mut(&region) {
            solution_rows.sort_by_key(|(timestamp, _)| *timestamp);
            let demand = numeric_series(solution_rows, 9);
            let generation = numeric_series(solution_rows, 10);
            let renewable = solution_rows
                .iter()
                .filter_map(|(timestamp, row)| {
                    let solar = number(row, 111);
                    let wind = number(row, 112);
                    solar
                        .zip(wind)
                        .map(|(solar, wind)| solar + wind)
                        .or(solar)
                        .or(wind)
                        .map(|value| (*timestamp, value))
                })
                .collect::<Vec<_>>();
            let storage_generation = numeric_series(solution_rows, 127);
            let storage_load = numeric_series(solution_rows, 128);
            let net_interchange = numeric_series(solution_rows, 15);
            let peak_demand = demand.iter().max_by(|left, right| {
                left.1
                    .partial_cmp(&right.1)
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
            let margins = demand
                .iter()
                .filter_map(|(timestamp, demand_value)| {
                    generation
                        .iter()
                        .find(|(generation_time, _)| generation_time == timestamp)
                        .map(|(_, generation_value)| (*timestamp, generation_value - demand_value))
                })
                .collect::<Vec<_>>();
            let tightest_margin = margins.iter().min_by(|left, right| {
                left.1
                    .partial_cmp(&right.1)
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
            let max_renewable_share = renewable
                .iter()
                .filter_map(|(timestamp, renewable_value)| {
                    demand
                        .iter()
                        .find(|(demand_time, _)| demand_time == timestamp)
                        .and_then(|(_, demand_value)| {
                            (*demand_value != 0.0).then_some(renewable_value / demand_value)
                        })
                })
                .max_by(|left, right| left.partial_cmp(right).unwrap_or(std::cmp::Ordering::Equal));
            solution_stats.insert(
                "forwardDemandCurve".into(),
                json!(forward_curve_points(&demand, usize::MAX)),
            );
            solution_stats.insert(
                "peakForwardDemandMw".into(),
                json!(peak_demand.map(|(_, value)| *value)),
            );
            solution_stats.insert(
                "peakForwardDemandTime".into(),
                json!(peak_demand.map(|(timestamp, _)| timestamp.to_rfc3339())),
            );
            solution_stats.insert(
                "minimumForwardSupplyMarginMw".into(),
                json!(tightest_margin.map(|(_, value)| *value)),
            );
            solution_stats.insert(
                "minimumForwardSupplyMarginTime".into(),
                json!(tightest_margin.map(|(timestamp, _)| timestamp.to_rfc3339())),
            );
            solution_stats.insert(
                "maximumForwardRenewableShare".into(),
                json!(max_renewable_share),
            );
            solution_stats.insert(
                "firstNetInterchangeMw".into(),
                json!(net_interchange.first().map(|(_, value)| *value)),
            );
            solution_stats.insert(
                "firstStorageGenerationMw".into(),
                json!(storage_generation.first().map(|(_, value)| *value)),
            );
            solution_stats.insert(
                "firstStorageLoadMw".into(),
                json!(storage_load.first().map(|(_, value)| *value)),
            );
        }

        let timestamp = price_series[0].0;
        let (location, lat, lon) = region_profile(&region);
        let mut entity = entity_with_context(
            format!("aemo-predispatch-region-{}", slug(&region)),
            plugin_id,
            context,
            timestamp,
            format!("AEMO {region} Predispatch Power Curve"),
        );
        entity.latitude = lat;
        entity.longitude = lon;
        let mut properties = shared_correlation_properties(context);
        properties.insert("newsCategory".into(), json!("power-markets"));
        properties.insert(
            "market".into(),
            json!("AEMO NEM predispatch forward power prices"),
        );
        properties.insert("regionId".into(), json!(region));
        properties.insert("locationName".into(), json!(location));
        properties.insert("firstForwardPriceAudMwh".into(), json!(first_price));
        properties.insert("averageForwardPriceAudMwh".into(), json!(average));
        properties.insert("peakForwardPriceAudMwh".into(), json!(peak));
        properties.insert("troughForwardPriceAudMwh".into(), json!(trough));
        properties.insert("forwardPriceSpreadAudMwh".into(), json!(spread));
        properties.insert("maximumForwardRampAudMwh".into(), json!(ramp));
        properties.insert(
            "negativeForwardPricePeriods".into(),
            json!(negative_periods),
        );
        properties.insert("forwardPeriodCount".into(), json!(price_series.len()));
        properties.insert(
            "forecastHorizonEnd".into(),
            json!(horizon_end.map(|timestamp| timestamp.to_rfc3339())),
        );
        properties.insert(
            "forwardPriceCurve".into(),
            json!(forward_curve_points(&price_series, usize::MAX)),
        );
        properties.insert("forwardCurveState".into(), json!(state));
        properties.insert("keyLevels".into(), json!([{"type":"forward-support","label":"Predispatch trough price","value":trough,"unit":"AUD/MWh"},{"type":"forward-resistance","label":"Predispatch peak price","value":peak,"unit":"AUD/MWh"},{"type":"forward-midpoint","label":"Predispatch midpoint","value":(peak+trough)/2.0,"unit":"AUD/MWh"},{"type":"forward-average","label":"Predispatch average price","value":average,"unit":"AUD/MWh"}]));
        for (key, value) in solution_stats {
            properties.insert(key, value);
        }
        properties.insert("marketStructureAnalysis".into(), json!({"alias":"MSA","scope":"AEMO half-hour predispatch forward power curve","trendState":state,"supportLevel":trough,"resistanceLevel":peak,"midpoint":(peak+trough)/2.0,"averageForwardPrice":average,"maximumRamp":ramp,"interpretation":"Predispatch curves expose forward scarcity pricing, renewable-driven troughs, evening ramps, and interconnector congestion before spot prices clear."}));
        properties.insert("timestampMeaning".into(), json!("AEMO predispatch timestamps use fixed National Electricity Market time (UTC+10) and are converted to UTC; entity timestamps mark the first forward period."));
        properties.insert("locationType".into(), json!("power-forward-price-curve"));
        properties.insert("isEventLocation".into(), json!(false));
        insert_power_correlations(&mut properties, &format!("region:{}", slug(&region)));
        entity.properties = properties;
        entities.push(entity);
    }

    let mut interconnector_ids = links.keys().cloned().collect::<Vec<_>>();
    interconnector_ids.sort();
    for id in interconnector_ids {
        if entities.len() >= limit {
            break;
        }
        let Some(rows) = links.get_mut(&id) else {
            continue;
        };
        rows.sort_by_key(|(timestamp, _)| *timestamp);
        let flows = rows
            .iter()
            .filter_map(|(timestamp, row)| {
                number(row, 10)
                    .or_else(|| number(row, 9))
                    .map(|value| (*timestamp, value, number(row, 16), number(row, 17)))
            })
            .collect::<Vec<_>>();
        if flows.len() < 2 {
            continue;
        }
        let first_flow = flows[0].1;
        let utilization_rows = flows
            .iter()
            .filter_map(|(timestamp, flow, export_limit, import_limit)| {
                let directional_limit =
                    predispatch_directional_limit(*flow, *export_limit, *import_limit);
                directional_limit.and_then(|limit| {
                    (limit != 0.0).then_some((*timestamp, flow.abs() / limit, limit))
                })
            })
            .collect::<Vec<_>>();
        let max_utilization = utilization_rows.iter().max_by(|left, right| {
            left.1
                .partial_cmp(&right.1)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        let constrained_periods = utilization_rows
            .iter()
            .filter(|(_, utilization, _)| *utilization >= 0.8)
            .count();
        let violation_periods = rows
            .iter()
            .filter(|(_, row)| number(row, 13).is_some_and(|value| value != 0.0))
            .count();
        let marginal_values = numeric_series(rows, 12);
        let max_marginal_value = marginal_values
            .iter()
            .map(|(_, value)| *value)
            .max_by(|left, right| left.partial_cmp(right).unwrap_or(std::cmp::Ordering::Equal));
        let state = if violation_periods > 0 {
            "forward-interconnector-violations"
        } else if max_utilization.is_some_and(|(_, utilization, _)| *utilization >= 0.95) {
            "forward-interconnector-binding"
        } else if constrained_periods > 0 {
            "forward-interconnector-congestion"
        } else {
            "normal-forward-interconnector"
        };
        let timestamp = flows[0].0;
        let horizon_end = flows.last().map(|(timestamp, _, _, _)| *timestamp);
        let directional_limit = max_utilization.map(|(_, _, limit)| limit);
        let (location, lat, lon) = interconnector_profile(&id);
        let mut entity = entity_with_context(
            format!("aemo-predispatch-interconnector-{}", slug(&id)),
            plugin_id,
            context,
            timestamp,
            format!("AEMO {id} Predispatch Transfer Constraint"),
        );
        entity.latitude = lat;
        entity.longitude = lon;
        let mut properties = shared_correlation_properties(context);
        properties.insert("newsCategory".into(), json!("power-markets"));
        properties.insert(
            "market".into(),
            json!("AEMO NEM predispatch interconnector constraints"),
        );
        properties.insert("interconnectorId".into(), json!(id));
        properties.insert("locationName".into(), json!(location));
        properties.insert("firstForwardFlowMw".into(), json!(first_flow));
        properties.insert(
            "maximumForwardLimitUtilization".into(),
            json!(max_utilization.map(|(_, utilization, _)| utilization)),
        );
        properties.insert("maximumDirectionalLimitMw".into(), json!(directional_limit));
        properties.insert(
            "maximumConstraintMarginalValueAudMwh".into(),
            json!(max_marginal_value),
        );
        properties.insert(
            "forwardConstrainedPeriods".into(),
            json!(constrained_periods),
        );
        properties.insert("forwardViolationPeriods".into(), json!(violation_periods));
        properties.insert("forwardPeriodCount".into(), json!(flows.len()));
        properties.insert(
            "forecastHorizonEnd".into(),
            json!(horizon_end.map(|timestamp| timestamp.to_rfc3339())),
        );
        properties.insert(
            "forwardFlowCurve".into(),
            json!(forward_curve_points(
                &flows
                    .iter()
                    .map(|(timestamp, flow, _, _)| (*timestamp, *flow))
                    .collect::<Vec<_>>(),
                usize::MAX
            )),
        );
        properties.insert("forwardCongestionState".into(), json!(state));
        properties.insert("keyLevels".into(), json!([{"type":"zero-flow","label":"Zero-flow boundary","value":0.0,"unit":"MW"},{"type":"first-forward-flow","label":"First forward flow","value":first_flow,"unit":"MW"},{"type":"directional-limit","label":"Maximum directional transfer limit","value":directional_limit,"unit":"MW"},{"type":"marginal-value","label":"Maximum forward congestion value","value":max_marginal_value,"unit":"AUD/MWh"}]));
        properties.insert("marketStructureAnalysis".into(), json!({"alias":"MSA","scope":"AEMO half-hour predispatch interconnector congestion","trendState":state,"supportLevel":0.0,"resistanceLevel":directional_limit,"maximumLimitUtilization":max_utilization.map(|(_, utilization, _)| utilization),"interpretation":"Forward interconnector utilization and marginal values show when transmission constraints will separate regional power prices and cap arbitrage flows."}));
        properties.insert("timestampMeaning".into(), json!("AEMO predispatch timestamps use fixed National Electricity Market time (UTC+10) and are converted to UTC; entity timestamps mark the first forward period."));
        properties.insert(
            "locationType".into(),
            json!("power-forward-interconnector-constraint"),
        );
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
    fn parses_aemo_predispatch_forward_curves_and_constraints() {
        let data =
            br#"D,PREDISPATCH,REGION_PRICES,,,,NSW1,,,50,,,,,,,,,,,,,,,,,,,2026/11/29 11:30:00
D,PREDISPATCH,REGION_PRICES,,,,NSW1,,,320,,,,,,,,,,,,,,,,,,,2026/11/29 12:00:00
D,PREDISPATCH,INTERCONNECTOR_SOLN,,,,NSW1-QLD1,,,,100,,20,0,,2026/11/29 11:30:00,200,-220
D,PREDISPATCH,INTERCONNECTOR_SOLN,,,,NSW1-QLD1,,,,-533,,45,0,,2026/11/29 12:00:00,-533,-808
"#;
        let entities = parse_aemo_predispatch(data, "test", &ctx(), 10);
        assert_eq!(entities.len(), 2);
        let region = entities
            .iter()
            .find(|entity| entity.properties.get("regionId") == Some(&json!("NSW1")))
            .unwrap();
        assert_eq!(region.timestamp.to_rfc3339(), "2026-11-29T01:30:00+00:00");
        assert_eq!(region.properties["peakForwardPriceAudMwh"], json!(320.0));
        assert_eq!(
            region.properties["forwardCurveState"],
            json!("forward-scarcity-spike")
        );
        let link = entities
            .iter()
            .find(|entity| entity.properties.get("interconnectorId") == Some(&json!("NSW1-QLD1")))
            .unwrap();
        assert_eq!(
            link.properties["maximumForwardLimitUtilization"],
            json!(1.0)
        );
        assert_eq!(
            link.properties["forwardCongestionState"],
            json!("forward-interconnector-binding")
        );
    }

    #[test]
    fn parses_aemo_dispatch_balance_and_interconnector_limits() {
        let data = br#"D,DISPATCH,REGIONSUM,9,"2026/11/29 11:15:00",1,NSW1,1,0,5000,8000,1000,0,6000,500,200,0
D,DISPATCH,INTERCONNECTORRES,3,"2026/11/29 11:15:00",1,NSW1-QLD1,1,0,-100,-90,2,5,0,"2026/11/29 11:10:12",50,-120
"#;
        let entities = parse_aemo_dispatchis(data, "test", &ctx(), 10);
        assert_eq!(entities.len(), 2);
        let region = entities
            .iter()
            .find(|entity| entity.properties.get("regionId") == Some(&json!("NSW1")))
            .unwrap();
        assert_eq!(region.timestamp.to_rfc3339(), "2026-11-29T01:15:00+00:00");
        assert_eq!(region.properties["supplyDemandMarginMw"], json!(3000.0));
        assert_eq!(
            region.properties["dispatchState"],
            json!("normal-dispatch-balance")
        );
        let link = entities
            .iter()
            .find(|entity| entity.properties.get("interconnectorId") == Some(&json!("NSW1-QLD1")))
            .unwrap();
        assert_eq!(link.properties["currentFlowMw"], json!(-100.0));
        assert_eq!(link.properties["directionalLimitMw"], json!(120.0));
        assert_eq!(
            link.properties["flowState"],
            json!("congested-interconnector")
        );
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
            json!("reverse-interconnector-flow")
        );
    }
}
