use crate::yahoo::{entity_with_context, shared_correlation_properties, SourceContext};
use chrono::{NaiveDate, TimeZone, Utc};
use serde_json::json;
use std::collections::BTreeMap;
use std::io::{Cursor, Read};
use wwv_core::GeoEntity;

fn zip_text(bytes: &[u8], name: &str) -> Option<String> {
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).ok()?;
    let mut file = archive.by_name(name).ok()?;
    let mut buffer = Vec::new();
    file.read_to_end(&mut buffer).ok()?;
    Some(String::from_utf8_lossy(&buffer).into_owned())
}

fn concatenated_text(node: roxmltree::Node<'_, '_>) -> String {
    node.descendants()
        .filter(|child| child.tag_name().name() == "t")
        .filter_map(|child| child.text())
        .collect::<Vec<_>>()
        .join("")
}

fn shared_strings(bytes: &[u8]) -> Vec<String> {
    let Some(text) = zip_text(bytes, "xl/sharedStrings.xml") else {
        return Vec::new();
    };
    let Ok(document) = roxmltree::Document::parse(&text) else {
        return Vec::new();
    };
    document
        .descendants()
        .filter(|node| node.tag_name().name() == "si")
        .map(concatenated_text)
        .collect()
}

fn column(cell_reference: &str) -> String {
    cell_reference
        .chars()
        .take_while(|character| character.is_ascii_alphabetic())
        .collect()
}

fn worksheet_rows(bytes: &[u8]) -> Vec<(u32, BTreeMap<String, String>)> {
    let Some(text) = zip_text(bytes, "xl/worksheets/sheet1.xml") else {
        return Vec::new();
    };
    let Ok(document) = roxmltree::Document::parse(&text) else {
        return Vec::new();
    };
    let shared = shared_strings(bytes);
    let mut rows = Vec::new();
    for row in document
        .descendants()
        .filter(|node| node.tag_name().name() == "row")
    {
        let row_number = row
            .attribute("r")
            .and_then(|value| value.parse::<u32>().ok())
            .unwrap_or_default();
        let mut values = BTreeMap::new();
        for cell in row.children().filter(|node| node.tag_name().name() == "c") {
            let Some(reference) = cell.attribute("r") else {
                continue;
            };
            let value_node = cell
                .children()
                .find(|node| node.tag_name().name() == "v")
                .and_then(|node| node.text())
                .unwrap_or_default();
            let mut value = value_node.trim().to_owned();
            if cell.attribute("t") == Some("s") {
                if let Ok(index) = value.parse::<usize>() {
                    value = shared.get(index).cloned().unwrap_or_default();
                }
            } else if cell.attribute("t") == Some("inlineStr") {
                value = concatenated_text(cell);
            }
            if !value.is_empty() {
                values.insert(column(reference), value);
            }
        }
        rows.push((row_number, values));
    }
    rows
}

fn slug(value: &str) -> String {
    value
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() {
                character.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect::<String>()
        .split('-')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

fn number(value: Option<&String>) -> Option<f64> {
    value?.trim().parse::<f64>().ok()
}

fn holding_rows(
    bytes: &[u8],
) -> (
    String,
    String,
    String,
    Vec<(usize, BTreeMap<String, String>)>,
) {
    let rows = worksheet_rows(bytes);
    let mut fund_name = String::new();
    let mut fund_ticker = String::new();
    let mut as_of = String::new();
    for (_, row) in &rows {
        match row.get("A").map(String::as_str) {
            Some("Fund Name:") => fund_name = row.get("B").cloned().unwrap_or_default(),
            Some("Ticker Symbol:") => fund_ticker = row.get("B").cloned().unwrap_or_default(),
            Some("Holdings:") => {
                as_of = row
                    .get("B")
                    .cloned()
                    .unwrap_or_default()
                    .trim_start_matches("As of ")
                    .to_owned()
            }
            _ => {}
        }
    }
    let Some(header_index) = rows.iter().position(|(_, row)| {
        row.get("A").map(String::as_str) == Some("Name")
            && row.get("B").map(String::as_str) == Some("Ticker")
    }) else {
        return (fund_name, fund_ticker, as_of, Vec::new());
    };
    // Some funds (MDY) split the header across two rows: the first carries
    // Name/Ticker/Identifier, the second carries Weight/Sector/Shares Held.
    // Detect that second line so it is not parsed as a holding, and capture
    // the Sector column letter whichever row it appears in.
    let mut sector_col: Option<String> = None;
    for (_, row) in rows.iter().skip(header_index).take(2) {
        for (col, value) in row {
            if value == "Sector" {
                sector_col = Some(col.clone());
            }
        }
    }
    let skip_second_header = rows
        .iter()
        .skip(header_index + 1)
        .next()
        .map(|(_, row)| row.get("A").map(String::as_str) == Some("Weight"))
        .unwrap_or(false);
    let data_skip = header_index + 1 + usize::from(skip_second_header);
    let mut holdings = Vec::new();
    for (_, row) in rows.iter().skip(data_skip) {
        let name = row.get("A").cloned().unwrap_or_default();
        let ticker = row.get("B").cloned().unwrap_or_default();
        if name.trim().is_empty() && ticker.trim().is_empty() {
            break;
        }
        if name.trim().is_empty() {
            continue;
        }
        let weight = number(row.get("E")).unwrap_or_default();
        let mut row = row.clone();
        if let Some(col) = &sector_col {
            if let Some(sector) = row.get(col).cloned() {
                // "-" is State Street's missing-value placeholder, not a
                // sector — publishing it groups unknowns under a fake category.
                if !sector.trim().is_empty() && sector.trim() != "-" {
                    row.insert("__sector".to_owned(), sector);
                }
            }
        }
        holdings.push((holdings.len() + 1, row));
        if weight <= 0.0 {
            continue;
        }
    }
    (fund_name, fund_ticker, as_of, holdings)
}

/// Parse State Street/SPDR daily holdings XLSX files.
///
/// The source is the official public spreadsheet behind each fund page. Rows
/// include cash/collateral lines when the fund reports them; those rows are
/// retained with empty holdingTicker rather than silently omitted.
pub fn parse_spdr_etf_holdings(
    xlsx_bytes: &[u8],
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
) -> Vec<GeoEntity> {
    let (fund_name, fund_ticker, as_of, holdings) = holding_rows(xlsx_bytes);
    if holdings.is_empty() {
        return Vec::new();
    }
    let timestamp = NaiveDate::parse_from_str(&as_of, "%d-%b-%Y")
        .ok()
        .and_then(|date| date.and_hms_opt(0, 0, 0))
        .map(|datetime| Utc.from_utc_datetime(&datetime))
        .unwrap_or_else(Utc::now);
    let fund_ticker = if fund_ticker.is_empty() {
        plugin_id
            .split('-')
            .nth(1)
            .unwrap_or("spdr")
            .trim_start_matches("spdr-")
            .to_ascii_uppercase()
    } else {
        fund_ticker
    };
    let mut weights = Vec::new();
    for (_, row) in &holdings {
        weights.push(number(row.get("E")).unwrap_or_default());
    }
    let top_ten_weight: f64 = weights.iter().take(10).sum();
    let largest_weight = weights.first().copied().unwrap_or_default();
    let mut entities = Vec::new();
    for (rank, row) in holdings.iter().take(limit) {
        let name = row.get("A").cloned().unwrap_or_default();
        let raw_ticker = row.get("B").cloned().unwrap_or_default();
        let holding_ticker = if raw_ticker == "-" {
            String::new()
        } else {
            raw_ticker
        };
        let identifier = row.get("C").cloned().unwrap_or_default();
        let weight = number(row.get("E")).unwrap_or_default();
        let shares = number(row.get("G"));
        let currency = row.get("H").cloned().unwrap_or_default();
        let id_ticker = if holding_ticker.is_empty() {
            slug(&name)
        } else {
            slug(&holding_ticker)
        };
        let id = format!(
            "{}-{}-{}",
            slug(&fund_ticker),
            id_ticker,
            as_of.replace('-', "")
        );
        // The label always carries the company name — search filters match
        // on labels, and tickered holdings were invisible to name searches.
        let label = if holding_ticker.is_empty() {
            format!("{fund_ticker} holding {name} — {weight:.2}%")
        } else {
            format!("{fund_ticker} holding {name} ({holding_ticker}) — {weight:.2}%")
        };
        let mut entity = entity_with_context(id, plugin_id, context, timestamp, label);
        let mut properties = shared_correlation_properties(context);
        properties.insert("fundTicker".into(), json!(fund_ticker));
        properties.insert("fundName".into(), json!(fund_name));
        properties.insert("holdingName".into(), json!(name));
        if !holding_ticker.is_empty() {
            properties.insert("holdingTicker".into(), json!(holding_ticker));
        }
        properties.insert("identifier".into(), json!(identifier));
        properties.insert(
            "weightPct".into(),
            json!((weight * 100000.0).round() / 100000.0),
        );
        if let Some(shares) = shares {
            properties.insert("sharesHeld".into(), json!(shares));
        }
        properties.insert("localCurrency".into(), json!(currency));
        if let Some(sector) = row.get("__sector") {
            properties.insert("sector".into(), json!(sector));
        }
        properties.insert("holdingRank".into(), json!(rank));
        properties.insert("asOfDate".into(), json!(as_of));
        properties.insert(
            "fundTopTenWeightPct".into(),
            json!((top_ten_weight * 100.0).round() / 100.0),
        );
        properties.insert(
            "fundLargestWeightPct".into(),
            json!((largest_weight * 1000.0).round() / 1000.0),
        );
        properties.insert("dataSemantics".into(), json!(
            "Official State Street/SPDR daily fund holdings spreadsheet. Weight is percent of fund assets; rank is spreadsheet order after the holdings header. Cash, collateral, and derivative rows are retained when reported. Use holdings to measure ETF instrument purity and factor overlap before treating an ETF as a thematic proxy."
        ));
        properties.insert("marketStructureAnalysis".into(), json!({
            "alias": "MSA",
            "method": "Official ETF holdings concentration and instrument-purity analysis. Large weights expose single-name concentration; fund-level top-ten weight measures thematic purity and overlap risk.",
            "concentrationRole": if weight >= 5.0 { "major-single-name" } else if weight >= 2.0 { "material-single-name" } else { "minor-or-cash" },
            "holdingRank": rank,
            "weightPct": weight,
            "fundTopTenWeightPct": top_ten_weight,
        }));
        entity.properties = properties;
        entities.push(entity);
    }
    entities
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn context() -> SourceContext {
        SourceContext {
            anchor_label: "New York financial center".into(),
            latitude: 40.706,
            longitude: -74.011,
            theme: "etf-holdings".into(),
            asset_class: "etf".into(),
            keywords: vec!["etf".into()],
            related_layers: vec![],
        }
    }

    fn fixture() -> Vec<u8> {
        let shared = r#"<?xml version="1.0"?><sst xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><si><t>Fund Name:</t></si><si><t>Test Utilities ETF</t></si><si><t>Ticker Symbol:</t></si><si><t>XLU</t></si><si><t>Holdings:</t></si><si><t>As of 02-Dec-2026</t></si><si><t>Name</t></si><si><t>Ticker</t></si><si><t>NEXTERA ENERGY INC</t></si><si><t>NEE</t></si><si><t>SOUTHERN CO/THE</t></si><si><t>SO</t></si></sst>"#;
        let sheet = r#"<?xml version="1.0"?><worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetData><row r="1"><c r="A1" t="s"><v>0</v></c><c r="B1" t="s"><v>1</v></c></row><row r="2"><c r="A2" t="s"><v>2</v></c><c r="B2" t="s"><v>3</v></c></row><row r="3"><c r="A3" t="s"><v>4</v></c><c r="B3" t="s"><v>5</v></c></row><row r="5"><c r="A5" t="s"><v>6</v></c><c r="B5" t="s"><v>7</v></c></row><row r="6"><c r="A6" t="s"><v>8</v></c><c r="B6" t="s"><v>9</v></c><c r="C6"><v>65339F101</v></c><c r="E6"><v>13.16</v></c><c r="G6"><v>100</v></c><c r="H6"><v>USD</v></c></row><row r="7"><c r="A7" t="s"><v>10</v></c><c r="B7" t="s"><v>11</v></c><c r="E7"><v>7.96</v></c></row><row r="8"></row></sheetData></worksheet>"#;
        let mut bytes = Vec::new();
        {
            let mut writer = zip::ZipWriter::new(Cursor::new(&mut bytes));
            let options = zip::write::SimpleFileOptions::default();
            writer.start_file("xl/sharedStrings.xml", options).unwrap();
            writer.write_all(shared.as_bytes()).unwrap();
            writer
                .start_file("xl/worksheets/sheet1.xml", options)
                .unwrap();
            writer.write_all(sheet.as_bytes()).unwrap();
            writer.finish().unwrap();
        }
        bytes
    }

    #[test]
    fn parses_spdr_holdings_rows() {
        let entities = parse_spdr_etf_holdings(&fixture(), "earth.test", &context(), 10);
        assert_eq!(entities.len(), 2);
        assert_eq!(
            entities[0]
                .properties
                .get("fundTicker")
                .and_then(|v| v.as_str()),
            Some("XLU")
        );
        assert_eq!(
            entities[0]
                .properties
                .get("holdingTicker")
                .and_then(|v| v.as_str()),
            Some("NEE")
        );
        assert_eq!(
            entities[0]
                .properties
                .get("weightPct")
                .and_then(|v| v.as_f64()),
            Some(13.16)
        );
        assert_eq!(
            entities[0]
                .properties
                .get("holdingRank")
                .and_then(|v| v.as_u64()),
            Some(1)
        );
    }
}
