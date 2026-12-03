use crate::yahoo::{entity_with_context, shared_correlation_properties, SourceContext};
use chrono::{NaiveDate, TimeZone, Utc};
use serde_json::{json, Value};
use wwv_core::GeoEntity;

fn parse_number(value: &str) -> Option<f64> {
    let cleaned = value.trim().replace(',', "");
    (!cleaned.is_empty())
        .then(|| cleaned.parse::<f64>().ok())
        .flatten()
}

fn round(value: f64) -> f64 {
    (value * 1000.0).round() / 1000.0
}

fn mmddyy_date(value: &str) -> Option<chrono::DateTime<Utc>> {
    NaiveDate::parse_from_str(value.trim(), "%m/%d/%y")
        .ok()
        .and_then(|date| date.and_hms_opt(0, 0, 0))
        .map(|naive| chrono::DateTime::<Utc>::from_naive_utc_and_offset(naive, Utc))
}

fn find_row<'a>(
    rows: &'a [Vec<String>],
    first: &str,
    second: Option<&str>,
) -> Option<&'a [String]> {
    rows.iter().find_map(|row| {
        let matches_first = row
            .first()
            .map(|value| value.trim() == first)
            .unwrap_or(false);
        let matches_second = second
            .map(|wanted| {
                row.get(1)
                    .map(|value| value.trim() == wanted)
                    .unwrap_or(false)
            })
            .unwrap_or(true);
        (matches_first && matches_second).then_some(row.as_slice())
    })
}

/// Parse EIA Weekly Petroleum Status Report table1.csv. The first inventory
/// block is million barrels; the supply rows used here are thousand barrels/day.
pub fn parse_eia_weekly_petroleum(
    bytes: &[u8],
    plugin_id: &str,
    context: &SourceContext,
    _limit: usize,
) -> Vec<GeoEntity> {
    let mut reader = csv::ReaderBuilder::new().flexible(true).from_reader(bytes);
    let header = reader
        .headers()
        .ok()
        .map(|record| {
            record
                .iter()
                .map(|value| value.trim().to_owned())
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let mut rows = Vec::<Vec<String>>::new();
    for record in reader.records().flatten() {
        rows.push(record.iter().map(|value| value.trim().to_owned()).collect());
    }
    if rows.len() < 8 || header.len() < 2 {
        return vec![];
    }
    let header = &header;
    let latest_label = header.get(1).cloned().unwrap_or_default();
    let timestamp = mmddyy_date(&latest_label).unwrap_or_else(Utc::now);
    let inventory = |label: &str| -> Option<(f64, f64, f64, f64)> {
        let row = find_row(&rows, label, None)?;
        let latest = parse_number(row.get(1)?)?;
        let previous = parse_number(row.get(2)?)?;
        let week_change = parse_number(row.get(3)?)?;
        let year_ago = parse_number(row.get(5)?)?;
        Some((latest, previous, week_change, year_ago))
    };
    let supply = |label: &str| -> Option<(f64, f64, f64)> {
        let row = find_row(&rows, "Crude Oil Supply", Some(label))?;
        let latest = parse_number(row.get(2)?)?;
        let week_change = parse_number(row.get(4)?)?;
        let year_change = parse_number(row.get(6)?)?;
        Some((latest, week_change, year_change))
    };
    let Some(commercial) = inventory("Commercial (Excluding SPR)") else {
        return vec![];
    };
    let spr = inventory("Strategic Petroleum Reserve (SPR)");
    let gasoline = inventory("Total Motor Gasoline");
    let distillate = inventory("Distillate Fuel Oil");
    let total_ex_spr = inventory("Total Stocks (Excluding SPR)");
    let production = supply("(1)     Domestic Production");
    let imports = supply("(8)        Imports");
    let exports = supply("(12)        Exports");
    let net_imports = supply("(7)     Net Imports (Including SPR)");
    let refinery_input = supply("(17)   Crude Oil Input to Refineries");

    let mut entity = entity_with_context(
        "eia-weekly-petroleum-summary".into(),
        plugin_id,
        context,
        timestamp,
        "EIA Weekly Petroleum Status".into(),
    );
    let mut properties = shared_correlation_properties(context);
    properties.insert("newsCategory".into(), json!("official-energy-inventory"));
    properties.insert("weekEnding".into(), json!(latest_label));
    properties.insert(
        "commercialCrudeMillionBarrels".into(),
        json!(round(commercial.0)),
    );
    properties.insert(
        "commercialCrudeWeekChangeMillionBarrels".into(),
        json!(round(commercial.2)),
    );
    properties.insert(
        "commercialCrudeYearChangeMillionBarrels".into(),
        json!(round(commercial.0 - commercial.3)),
    );
    properties.insert("sprMillionBarrels".into(), json!(spr.map(|x| round(x.0))));
    properties.insert(
        "sprWeekChangeMillionBarrels".into(),
        json!(spr.map(|x| round(x.2))),
    );
    properties.insert(
        "gasolineMillionBarrels".into(),
        json!(gasoline.map(|x| round(x.0))),
    );
    properties.insert(
        "gasolineWeekChangeMillionBarrels".into(),
        json!(gasoline.map(|x| round(x.2))),
    );
    properties.insert(
        "distillateMillionBarrels".into(),
        json!(distillate.map(|x| round(x.0))),
    );
    properties.insert(
        "distillateWeekChangeMillionBarrels".into(),
        json!(distillate.map(|x| round(x.2))),
    );
    properties.insert(
        "totalStocksExcludingSprMillionBarrels".into(),
        json!(total_ex_spr.map(|x| round(x.0))),
    );
    properties.insert(
        "domesticProductionThousandBarrelsPerDay".into(),
        json!(production.map(|x| round(x.0))),
    );
    properties.insert(
        "crudeImportsThousandBarrelsPerDay".into(),
        json!(imports.map(|x| round(x.0))),
    );
    properties.insert(
        "crudeExportsThousandBarrelsPerDay".into(),
        json!(exports.map(|x| round(x.0))),
    );
    properties.insert(
        "netImportsThousandBarrelsPerDay".into(),
        json!(net_imports.map(|x| round(x.0))),
    );
    properties.insert(
        "refineryInputThousandBarrelsPerDay".into(),
        json!(refinery_input.map(|x| round(x.0))),
    );
    properties.insert("dataSemantics".into(), json!("Inventory rows are million barrels; supply rows are thousand barrels per day. Positive inventory change means a stock build and is generally less bullish for crude/product prices, all else equal."));
    properties.insert("keyLevels".into(), json!([
        {"type":"inventory","label":"Commercial crude stocks","value":commercial.0,"unit":"million barrels"},
        {"type":"weekly-change","label":"Commercial crude weekly change","value":commercial.2,"unit":"million barrels"},
        {"type":"supply","label":"Domestic production","value":production.map(|x|x.0),"unit":"thousand barrels/day"}
    ]));
    properties.insert("marketStructureAnalysis".into(), json!({
        "alias":"MSA",
        "scope":"official EIA weekly US petroleum balance",
        "inventoryState":if commercial.2 > 0.0 {"commercial-crude-build"} else {"commercial-crude-draw"},
        "commercialCrudeWeekChangeMillionBarrels":commercial.2,
        "interpretation":"Commercial crude builds weaken an acute oil-scarcity thesis while draws strengthen it; product builds/draws show whether refinery or demand transmission is following crude."
    }));
    properties.insert(
        "correlationKeys".into(),
        json!([
            "energy",
            "oil",
            "inflation",
            "inventory",
            "refining",
            "shipping"
        ]),
    );
    properties.insert(
        "relatedLayers".into(),
        json!([
            "earth.intraday-xle",
            "earth.intraday-uso",
            "earth.google-news-energy-oil-gas",
            "earth.noaa-hormuz-oil-flow"
        ]),
    );
    entity.properties = properties;
    vec![entity]
}

/// Parse EIA weekly working-gas storage summary (`wngsr.csv`). Rows contain
/// intentionally blank visual columns, so fixed column positions are used.
pub fn parse_eia_weekly_gas_storage(
    bytes: &[u8],
    plugin_id: &str,
    context: &SourceContext,
    _limit: usize,
) -> Vec<GeoEntity> {
    let mut reader = csv::ReaderBuilder::new().flexible(true).from_reader(bytes);
    let rows = reader
        .records()
        .flatten()
        .map(|record| {
            record
                .iter()
                .map(|value| value.trim().to_owned())
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    let Some(total) = rows
        .iter()
        .find(|row| row.first().map(|value| value == "Total").unwrap_or(false))
    else {
        return vec![];
    };
    let latest = parse_number(total.get(1).map(String::as_str).unwrap_or(""));
    let previous = parse_number(total.get(4).map(String::as_str).unwrap_or(""));
    let net_change = parse_number(total.get(7).map(String::as_str).unwrap_or(""));
    let implied_flow = parse_number(total.get(10).map(String::as_str).unwrap_or(""));
    let year_ago = parse_number(total.get(13).map(String::as_str).unwrap_or(""));
    let year_change_pct = parse_number(total.get(16).map(String::as_str).unwrap_or(""));
    let five_year_average = parse_number(total.get(19).map(String::as_str).unwrap_or(""));
    let five_year_change_pct = parse_number(total.get(22).map(String::as_str).unwrap_or(""));
    let release_line = rows
        .iter()
        .filter_map(|row| row.first())
        .find(|line| line.contains("Released:"))
        .cloned()
        .unwrap_or_default();
    let week_ending = release_line
        .rsplit("Week Ending ")
        .next()
        .filter(|value| *value != release_line)
        .unwrap_or("")
        .to_owned();
    let timestamp = chrono::DateTime::parse_from_str(
        &format!("{} 00:00:00 +0000", week_ending),
        "%B %d, %Y %H:%M:%S %z",
    )
    .map(|value| value.with_timezone(&Utc))
    .unwrap_or_else(|_| Utc::now());
    let salt = rows
        .iter()
        .find(|row| row.first().map(|value| value == "Salt").unwrap_or(false));
    let nonsalt = rows
        .iter()
        .find(|row| row.first().map(|value| value == "Nonsalt").unwrap_or(false));
    let mut entity = entity_with_context(
        "eia-weekly-gas-storage-summary".into(),
        plugin_id,
        context,
        timestamp,
        "EIA Weekly Natural Gas Storage".into(),
    );
    let mut properties = shared_correlation_properties(context);
    properties.insert("newsCategory".into(), json!("official-energy-inventory"));
    properties.insert("weekEnding".into(), json!(week_ending));
    properties.insert("workingGasBcf".into(), json!(latest));
    properties.insert("workingGasWeekChangeBcf".into(), json!(net_change));
    properties.insert("workingGasImpliedFlowBcf".into(), json!(implied_flow));
    properties.insert("workingGasYearAgoBcf".into(), json!(year_ago));
    properties.insert("workingGasYearChangePct".into(), json!(year_change_pct));
    properties.insert(
        "workingGasFiveYearAverageBcf".into(),
        json!(five_year_average),
    );
    properties.insert(
        "workingGasFiveYearChangePct".into(),
        json!(five_year_change_pct),
    );
    properties.insert(
        "southCentralSaltWeekChangeBcf".into(),
        json!(salt.and_then(|row| parse_number(row.get(7).map(String::as_str).unwrap_or("")))),
    );
    properties.insert(
        "southCentralNonsaltWeekChangeBcf".into(),
        json!(nonsalt.and_then(|row| parse_number(row.get(7).map(String::as_str).unwrap_or("")))),
    );
    properties.insert("dataSemantics".into(), json!("Working gas in underground storage, Lower 48, in billion cubic feet. Negative weekly change means withdrawal; positive means injection."));
    properties.insert("keyLevels".into(), json!([
        {"type":"inventory","label":"Lower-48 working gas","value":latest,"unit":"Bcf"},
        {"type":"weekly-change","label":"Weekly change","value":net_change,"unit":"Bcf"},
        {"type":"five-year-average","label":"Five-year average","value":five_year_average,"unit":"Bcf"}
    ]));
    properties.insert("marketStructureAnalysis".into(), json!({
        "alias":"MSA",
        "scope":"official EIA weekly Lower-48 natural-gas storage",
        "inventoryState":if net_change.is_some_and(|value| value < 0.0) {"withdrawal-season-draw"} else {"injection-season-build"},
        "weekChangeBcf":net_change,
        "interpretation":"Larger withdrawals than seasonal norms support natural-gas scarcity and price risk; small withdrawals or injections weaken cold-demand and scarcity theses."
    }));
    properties.insert(
        "correlationKeys".into(),
        json!([
            "energy",
            "natural-gas",
            "inventory",
            "weather",
            "heating-demand"
        ]),
    );
    properties.insert(
        "relatedLayers".into(),
        json!([
            "earth.intraday-ung",
            "earth.google-news-energy-oil-gas",
            "earth.noaa-climate-weather"
        ]),
    );
    entity.properties = properties;
    vec![entity]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::yahoo::SourceContext;

    #[test]
    fn parses_inventory_summary() {
        let csv = br#""STUB_1","11/27/26","11/20/26","Difference","Percent Change","11/28/25","Difference","Percent Change"
"Crude Oil","692.652","692.371","0.280","0.000","839.177","-146.526","-17.500"
"Commercial (Excluding SPR)","422.194","418.906","3.287","0.800","427.503","-5.310","-1.200"
"Total Motor Gasoline","218.820","217.682","1.138","0.500","214.422","4.398","2.100"
"Distillate Fuel Oil","106.809","105.616","1.193","1.100","114.286","-7.477","-6.500"
"STUB_1","STUB_2","11/27/26","11/20/26","Difference","11/28/25","Difference","11/27/26","11/28/25","Percent Change","11/27/26","11/28/25","Percent Change"
"Crude Oil Supply ","(1)     Domestic Production","14,088","14,065","23","13,815","273","14,050","13,831","1.6","13,772","13,494","2.1"
"Crude Oil Supply ","(8)        Imports","5,704","6,250","-546","5,981","-277","6,057","5,897","2.7","6,160","6,080","1.3"
"Crude Oil Supply ","(12)        Exports","3,722","3,269","453","3,613","109","3,734","3,546","5.3","4,198","3,872","8.4"
"Crude Oil Supply ","(7)     Net Imports (Including SPR)","1,982","2,981","-999","2,368","-386","2,324","2,351","-1.2","1,962","2,209","-11.2"
"#;
        let context = SourceContext {
            latitude: 38.9,
            longitude: -77.0,
            anchor_label: "Washington energy-policy center".into(),
            theme: "energy".into(),
            asset_class: "commodities".into(),
            keywords: vec![],
            related_layers: vec![],
        };
        let rows = parse_eia_weekly_petroleum(csv, "earth.test", &context, 10);
        assert_eq!(rows.len(), 1);
        assert_eq!(
            rows[0].properties["commercialCrudeWeekChangeMillionBarrels"],
            json!(3.287)
        );
    }
}
