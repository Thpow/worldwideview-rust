use crate::external::extract_archive_bytes;
use crate::support::valid_coordinates;
use crate::IngestError;
use chrono::{DateTime, NaiveDate, NaiveDateTime, Utc};
use serde_json::{json, Map, Value};
use wwv_core::GeoEntity;

pub fn latest_export_url(index_bytes: &[u8]) -> Option<String> {
    let text = String::from_utf8_lossy(index_bytes);
    text.lines()
        .filter_map(|line| line.split_whitespace().nth(2))
        .find(|url| url.starts_with("https://") && url.contains(".export.CSV.zip"))
        .map(str::to_owned)
}

fn number(raw: Option<&str>) -> Option<f64> {
    raw.and_then(|value| value.trim().parse::<f64>().ok())
        .filter(|value| value.is_finite())
}

fn text(row: &csv::StringRecord, index: usize) -> Option<String> {
    row.get(index)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}

fn insert_text(properties: &mut Map<String, Value>, key: &str, value: Option<String>) {
    if let Some(value) = value {
        properties.insert(key.into(), Value::String(value));
    }
}

fn insert_number(properties: &mut Map<String, Value>, key: &str, value: Option<f64>) {
    if let Some(value) = value {
        properties.insert(key.into(), json!(value));
    }
}

fn cameo_family(root_code: &str) -> (&'static str, &'static str, f64) {
    match root_code {
        "01" | "02" | "03" | "04" | "05" => ("diplomatic-cooperation", "verbal-cooperation", 0.25),
        "06" | "07" => ("material-cooperation", "material-cooperation", 0.3),
        "08" | "09" => ("de-escalation", "verbal-cooperation", 0.3),
        "10" | "11" | "12" | "13" => ("political-pressure", "verbal-conflict", 0.65),
        "14" => ("protest-civil-unrest", "verbal-conflict", 0.75),
        "15" | "16" | "17" => ("military-or-economic-coercion", "material-conflict", 0.9),
        "18" | "19" | "20" => ("armed-conflict", "material-conflict", 1.0),
        _ => ("general-news-event", "unclassified", 0.4),
    }
}

fn coordinate(row: &csv::StringRecord, lat_index: usize, lon_index: usize) -> Option<(f64, f64)> {
    let latitude = number(row.get(lat_index))?;
    let longitude = number(row.get(lon_index))?;
    valid_coordinates(latitude, longitude).then_some((latitude, longitude))
}

fn timestamp(row: &csv::StringRecord) -> DateTime<Utc> {
    for index in [59usize, 1] {
        if let Some(raw) = text(row, index) {
            if raw.len() == 14 {
                if let Ok(timestamp) = NaiveDateTime::parse_from_str(&raw, "%Y%m%d%H%M%S") {
                    return DateTime::from_naive_utc_and_offset(timestamp, Utc);
                }
            } else if let Ok(date) = NaiveDate::parse_from_str(&raw, "%Y%m%d") {
                if let Some(timestamp) = date.and_hms_opt(0, 0, 0) {
                    return DateTime::from_naive_utc_and_offset(timestamp, Utc);
                }
            }
        }
    }
    Utc::now()
}

pub fn parse_gdelt_events(
    archive_bytes: &[u8],
    plugin_id: &str,
    metadata: Option<&serde_json::Map<String, Value>>,
    limit: usize,
) -> Result<Vec<GeoEntity>, IngestError> {
    let csv_bytes = extract_archive_bytes(archive_bytes, &[".csv"], "GDELT")?;
    let mut reader = csv::ReaderBuilder::new()
        .delimiter(b'\t')
        .has_headers(false)
        .flexible(true)
        .from_reader(csv_bytes.as_slice());
    let mut entities = Vec::new();
    for row in reader.records() {
        if entities.len() >= limit {
            break;
        }
        let row = row.map_err(|error| IngestError::Malformed(error.to_string()))?;
        let Some((latitude, longitude, location_basis, geo_type)) = coordinate(&row, 56, 57)
            .map(|(lat, lon)| (lat, lon, "action", text(&row, 51)))
            .or_else(|| {
                coordinate(&row, 40, 41).map(|(lat, lon)| (lat, lon, "actor1", text(&row, 35)))
            })
            .or_else(|| {
                coordinate(&row, 48, 49).map(|(lat, lon)| (lat, lon, "actor2", text(&row, 43)))
            })
        else {
            continue;
        };
        let event_root = text(&row, 28).unwrap_or_default();
        let (family, cooperation_class, relevance) = cameo_family(&event_root);
        let event_code = text(&row, 26).unwrap_or_else(|| event_root.clone());
        let location = text(&row, 52)
            .or_else(|| text(&row, 36))
            .or_else(|| text(&row, 44))
            .unwrap_or_else(|| "Unknown location".into());
        let actor1 = text(&row, 6).or_else(|| text(&row, 5));
        let actor2 = text(&row, 16).or_else(|| text(&row, 15));
        let label = match (&actor1, &actor2) {
            (Some(first), Some(second)) if first != second => {
                format!("{family}: {first} / {second} — {location}")
            }
            (Some(first), _) => format!("{family}: {first} — {location}"),
            _ => format!("{family}: {location}"),
        };
        let id = text(&row, 0).unwrap_or_else(|| entities.len().to_string());
        let mut entity = GeoEntity::new(
            format!("{plugin_id}-{id}"),
            plugin_id,
            latitude,
            longitude,
            timestamp(&row),
        );
        entity.label = Some(label);
        let mut properties = Map::new();
        insert_text(&mut properties, "globalEventId", text(&row, 0));
        insert_text(&mut properties, "eventDate", text(&row, 1));
        insert_text(&mut properties, "eventCode", Some(event_code));
        insert_text(&mut properties, "eventBaseCode", text(&row, 27));
        insert_text(&mut properties, "eventRootCode", Some(event_root.clone()));
        insert_number(&mut properties, "quadClass", number(row.get(29)));
        insert_number(&mut properties, "goldsteinScale", number(row.get(30)));
        insert_number(&mut properties, "numMentions", number(row.get(31)));
        insert_number(&mut properties, "numSources", number(row.get(32)));
        insert_number(&mut properties, "numArticles", number(row.get(33)));
        insert_number(&mut properties, "avgTone", number(row.get(34)));
        insert_text(&mut properties, "actor1Code", text(&row, 5));
        insert_text(&mut properties, "actor1Name", actor1);
        insert_text(&mut properties, "actor1CountryCode", text(&row, 7));
        insert_text(&mut properties, "actor2Code", text(&row, 15));
        insert_text(&mut properties, "actor2Name", actor2);
        insert_text(&mut properties, "actor2CountryCode", text(&row, 17));
        insert_text(&mut properties, "actionGeoFullName", text(&row, 52));
        insert_text(&mut properties, "actionGeoCountryCode", text(&row, 53));
        insert_text(&mut properties, "actionGeoAdm1Code", text(&row, 54));
        properties.insert("countryCodeSystem".into(), Value::String("GDELT/CAMEO actor codes and FIPS-style action geography codes; use coordinates for precise cross-layer joins".into()));
        insert_text(
            &mut properties,
            "locationBasis",
            Some(location_basis.into()),
        );
        insert_text(&mut properties, "locationGeoType", geo_type);
        properties.insert(
            "isEventLocation".into(),
            Value::Bool(location_basis == "action"),
        );
        properties.insert(
            "geographicMeaning".into(),
            Value::String(if location_basis == "action" {
                "Native GDELT action-event geography; precision varies by GDELT geo type.".into()
            } else {
                "No action coordinate was present, so an actor location fallback is used.".into()
            }),
        );
        insert_text(&mut properties, "sourceUrl", text(&row, 60));
        if let Some(metadata) = metadata {
            for key in [
                "theme",
                "assetClass",
                "correlationKeywords",
                "relatedLayers",
            ] {
                if let Some(value) = metadata.get(key) {
                    properties.insert(key.into(), value.clone());
                }
            }
        }
        properties.insert("newsCategory".into(), Value::String(family.into()));
        properties.insert(
            "eventOrientation".into(),
            Value::String(cooperation_class.into()),
        );
        properties.insert("tradingRelevanceScore".into(), json!(relevance));
        let mut domains = vec!["news", "geopolitical-risk"];
        if relevance >= 0.65 {
            domains.push("conflict");
            domains.push("supply-chain-risk");
        } else {
            domains.push("policy");
        }
        properties.insert(
            "analysisDomains".into(),
            json!(domains
                .iter()
                .map(|value| value.to_string())
                .collect::<Vec<_>>()),
        );
        let mut keys = vec![format!("cameo:{event_root}"), format!("family:{family}")];
        for value in [
            text(&row, 53),
            text(&row, 54),
            text(&row, 7),
            text(&row, 17),
        ]
        .into_iter()
        .flatten()
        {
            keys.push(format!("place-gdelt:{value}"));
        }
        properties.insert("correlationKeys".into(), json!(keys));
        properties.insert("correlationModel".into(), Value::String(
            "Join by location/country/ADM1, time window, CAMEO event family, actor country, and market theme with shipping, energy, minerals, weather, disaster, and logistics layers.".into(),
        ));
        entity.properties = properties;
        entities.push(entity);
    }
    Ok(entities)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Cursor, Write};

    #[test]
    fn parses_gdelt_action_events() {
        let mut values = vec![""; 61];
        values[0] = "42";
        values[1] = "20261127";
        values[5] = "RUS";
        values[6] = "RUSSIA";
        values[7] = "RUS";
        values[15] = "UKR";
        values[16] = "UKRAINE";
        values[17] = "UKR";
        values[26] = "190";
        values[27] = "19";
        values[28] = "19";
        values[29] = "4";
        values[30] = "-8.0";
        values[31] = "12";
        values[32] = "5";
        values[33] = "12";
        values[34] = "-6.5";
        values[51] = "3";
        values[52] = "Kyiv, Ukraine";
        values[53] = "UA";
        values[54] = "UA26";
        values[56] = "50.45";
        values[57] = "30.52";
        values[59] = "20261127180000";
        values[60] = "https://example.test/news";
        let line = values.join("\t");
        let mut bytes = Vec::new();
        {
            let mut writer = zip::ZipWriter::new(Cursor::new(&mut bytes));
            writer
                .start_file(
                    "events.export.CSV",
                    zip::write::SimpleFileOptions::default(),
                )
                .unwrap();
            writer.write_all(line.as_bytes()).unwrap();
            writer.finish().unwrap();
        }
        let entities = parse_gdelt_events(&bytes, "test.gdelt", None, 10).unwrap();
        assert_eq!(entities.len(), 1);
        assert_eq!(entities[0].latitude, 50.45);
        assert_eq!(entities[0].longitude, 30.52);
        assert_eq!(
            entities[0].properties["newsCategory"],
            Value::String("armed-conflict".into())
        );
        assert!(entities[0].properties["correlationKeys"]
            .as_array()
            .unwrap()
            .contains(&Value::String("place-gdelt:UA".into())));
    }

    #[test]
    fn resolves_latest_export_url() {
        let index =
            b"10 hash https://data.gdeltproject.org/gdeltv2/20261127183000.export.CSV.zip\n";
        assert!(latest_export_url(index)
            .unwrap()
            .ends_with(".export.CSV.zip"));
    }
}
