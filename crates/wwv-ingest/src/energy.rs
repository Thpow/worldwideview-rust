use crate::news_geo::infer_locations;
use crate::support::valid_coordinates;
use crate::yahoo::{entity_with_context, shared_correlation_properties, SourceContext};
use chrono::{Datelike, NaiveDate, Utc};
use serde_json::{json, Map, Value};
use wwv_core::GeoEntity;

fn number(raw: Option<&str>) -> Option<f64> {
    let value = raw?.trim().replace(',', "");
    if value.is_empty() || value == "–" || value == "-" || value == "null" {
        return None;
    }
    value.parse::<f64>().ok()
}

fn slug(value: &str) -> String {
    value
        .to_ascii_lowercase()
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() {
                character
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

fn nth_sunday(year: i32, month: u32, nth: u32) -> NaiveDate {
    let mut date = NaiveDate::from_ymd_opt(year, month, 1).unwrap();
    while date.weekday() != chrono::Weekday::Sun {
        date += chrono::Duration::days(1);
    }
    date + chrono::Duration::weeks((nth - 1) as i64)
}

fn approximate_release_time(week_ending: NaiveDate) -> chrono::DateTime<Utc> {
    // Weekly Petroleum Status Report observations end Friday and are normally
    // published the next Wednesday at 10:30am US Eastern. Holiday delays are
    // represented approximately rather than inferred.
    let release = week_ending + chrono::Duration::days(5);
    let dst_start = nth_sunday(release.year(), 3, 2);
    let mut dst_end = NaiveDate::from_ymd_opt(release.year(), 11, 1).unwrap();
    while dst_end.weekday() != chrono::Weekday::Sun {
        dst_end += chrono::Duration::days(1);
    }
    let utc_hour = if release >= dst_start && release < dst_end {
        14
    } else {
        15
    };
    chrono::DateTime::<Utc>::from_naive_utc_and_offset(
        release.and_hms_opt(utc_hour, 30, 0).unwrap(),
        Utc,
    )
}

fn regional_anchor(text: &str) -> Option<(f64, f64, &'static str, String)> {
    let lower = text.to_ascii_lowercase();
    let region = [
        (
            "new england",
            42.360,
            -71.059,
            "padd-subdistrict",
            "New England PADD 1A",
        ),
        (
            "central atlantic",
            40.713,
            -74.006,
            "padd-subdistrict",
            "Central Atlantic PADD 1B",
        ),
        (
            "lower atlantic",
            33.749,
            -84.388,
            "padd-subdistrict",
            "Lower Atlantic PADD 1C",
        ),
        ("east coast", 39.0, -75.5, "padd", "East Coast PADD 1"),
        ("midwest", 41.878, -87.632, "padd", "Midwest PADD 2"),
        (
            "cushing",
            35.985,
            -96.767,
            "storage-hub",
            "Cushing Oklahoma",
        ),
        ("gulf coast", 29.760, -95.363, "padd", "Gulf Coast PADD 3"),
        (
            "rocky mountain",
            39.739,
            -104.990,
            "padd",
            "Rocky Mountain PADD 4",
        ),
        ("west coast", 34.052, -118.243, "padd", "West Coast PADD 5"),
        (
            "padds 4 and 5",
            37.0,
            -112.0,
            "multi-padd-aggregate",
            "Rocky Mountain and West Coast PADDs 4-5",
        ),
        (
            "alaska",
            61.218,
            -149.900,
            "market-region",
            "Alaska petroleum market",
        ),
        (
            "lower 48",
            39.828,
            -98.579,
            "market-region",
            "Lower 48 US petroleum market",
        ),
    ]
    .iter()
    .find(|(needle, _, _, _, _)| lower.contains(needle))?;
    Some((region.1, region.2, region.3, region.4.to_owned()))
}

fn major_petroleum_group(series: &str) -> bool {
    matches!(
        series.to_ascii_lowercase().as_str(),
        "total motor gasoline"
            | "finished motor gasoline"
            | "blending components"
            | "distillate fuel oil"
            | "kerosene"
            | "kerosene-type jet fuel"
            | "residual fuel oil"
    )
}

fn gasoline_subtype(series: &str) -> bool {
    matches!(
        series.to_ascii_lowercase().as_str(),
        "reformulated" | "conventional"
    )
}

fn unit_for(
    metadata: Option<&Map<String, Value>>,
    category: &str,
    series: &str,
    measure_context: &str,
) -> String {
    let text = format!("{category} {series} {measure_context}").to_ascii_lowercase();
    if text.contains("percent utilization") || text.contains("percentage") {
        return "percent".into();
    }
    metadata
        .and_then(|metadata| metadata.get("unit"))
        .and_then(Value::as_str)
        .unwrap_or("unknown")
        .to_owned()
}

#[derive(Clone)]
struct TableShape {
    two_stub_columns: bool,
    value_offset: usize,
    prior_offset: usize,
    difference_offset: usize,
    year_ago_offset: Option<usize>,
    percent_change_offset: Option<usize>,
    week_percent_change_offset: Option<usize>,
    week_ending: NaiveDate,
}

fn table_shape(headers: &csv::StringRecord) -> Option<TableShape> {
    let two_stub_columns = headers.get(1).is_some_and(|value| value == "STUB_2");
    let date_positions = headers
        .iter()
        .enumerate()
        .filter_map(|(index, value)| {
            NaiveDate::parse_from_str(value.trim(), "%m/%d/%y")
                .ok()
                .map(|date| (index, date))
        })
        .collect::<Vec<_>>();
    let (value_offset, week_ending) = date_positions.first().copied()?;
    let (prior_offset, _) = date_positions
        .iter()
        .copied()
        .find(|(index, _)| *index > value_offset)?;
    let difference_offset = headers
        .iter()
        .position(|value| value.trim() == "Difference")?;
    let year_ago_offset = date_positions
        .iter()
        .copied()
        .find(|(index, _)| *index > difference_offset)
        .map(|(index, _)| index);
    let percent_change_positions = headers
        .iter()
        .enumerate()
        .filter_map(|(index, value)| {
            value
                .trim()
                .eq_ignore_ascii_case("Percent Change")
                .then_some(index)
        })
        .collect::<Vec<_>>();
    let week_percent_change_offset = match (percent_change_positions.first(), year_ago_offset) {
        (Some(percent), Some(year_ago)) if *percent < year_ago => Some(*percent),
        _ => None,
    };
    let percent_change_offset = year_ago_offset.and_then(|year_ago| {
        percent_change_positions
            .iter()
            .copied()
            .find(|index| *index == year_ago + 1)
            .or_else(|| {
                percent_change_positions.iter().copied().find(|index| {
                    *index > year_ago
                        && headers
                            .get(index - 1)
                            .is_some_and(|value| value.trim() == "Difference")
                })
            })
    });
    Some(TableShape {
        two_stub_columns,
        value_offset,
        prior_offset,
        difference_offset,
        year_ago_offset,
        percent_change_offset,
        week_percent_change_offset,
        week_ending,
    })
}

fn clean_series(series: &str) -> &str {
    let trimmed = series.trim();
    if trimmed.starts_with('(') {
        if let Some((_, rest)) = trimmed.split_once(')') {
            return rest.trim();
        }
    }
    trimmed
}

/// Parse EIA Weekly Petroleum Status Report summary CSV tables. These files expose
/// the latest week, prior week, year-ago comparison, and selected four-week averages
/// with one or two leading label columns depending on the table.
pub fn parse_eia_wpsr_table(
    bytes: &[u8],
    plugin_id: &str,
    context: &SourceContext,
    metadata: Option<&Map<String, Value>>,
    limit: usize,
) -> Vec<GeoEntity> {
    if !valid_coordinates(context.latitude, context.longitude) {
        return vec![];
    }
    // WPSR files use legacy Windows byte placeholders in unused percent columns;
    // lossy decoding preserves otherwise valid rows instead of dropping them.
    let text = String::from_utf8_lossy(bytes);
    let mut reader = csv::ReaderBuilder::new()
        .flexible(true)
        .from_reader(text.as_bytes());
    let Ok(headers) = reader.headers().cloned() else {
        return vec![];
    };
    let Some(mut shape) = table_shape(&headers) else {
        return vec![];
    };
    let mut section_index = 1usize;
    let default_unit = metadata
        .and_then(|metadata| metadata.get("unit"))
        .and_then(Value::as_str)
        .unwrap_or("unknown")
        .to_owned();
    let value_kind = metadata
        .and_then(|metadata| metadata.get("valueKind"))
        .and_then(Value::as_str)
        .unwrap_or("energy-market-observation")
        .to_owned();
    let rows = reader.records().flatten().collect::<Vec<_>>();
    let category_count = rows
        .iter()
        .filter_map(|row| row.get(0).map(str::trim))
        .filter(|category| !category.is_empty() && *category != "STUB_1")
        .collect::<std::collections::HashSet<_>>()
        .len();
    let multiple_categories = category_count > 1;
    let mut entities = Vec::new();
    let mut measure_context = String::new();
    let mut subtype_context = String::new();
    let mut section_context = String::new();
    let mut label_counts = std::collections::HashMap::<String, usize>::new();
    for row in rows {
        if entities.len() >= limit {
            break;
        }
        let Some(category_raw) = row.get(0) else {
            continue;
        };
        let category = category_raw.trim();
        if category.is_empty() {
            continue;
        }
        if category == "STUB_1" {
            let Some(next_shape) = table_shape(&row) else {
                break;
            };
            shape = next_shape;
            section_index += 1;
            measure_context.clear();
            subtype_context.clear();
            continue;
        }
        let series = clean_series(if shape.two_stub_columns {
            row.get(1).unwrap_or(category)
        } else {
            category
        });
        if series.is_empty() {
            continue;
        }
        let current = number(row.get(shape.value_offset));
        let prior = number(row.get(shape.prior_offset));
        let week_change = number(row.get(shape.difference_offset));
        let year_ago = shape
            .year_ago_offset
            .and_then(|index| number(row.get(index)));
        let year_change_pct = shape
            .percent_change_offset
            .and_then(|index| number(row.get(index)));
        let week_change_pct = shape
            .week_percent_change_offset
            .and_then(|index| number(row.get(index)));
        if current.is_none() && prior.is_none() && week_change.is_none() {
            continue;
        }
        let unit = if section_index > 1 {
            metadata
                .and_then(|metadata| metadata.get("flowUnit"))
                .and_then(Value::as_str)
                .map(str::to_owned)
                .unwrap_or_else(|| unit_for(metadata, category, series, &measure_context))
        } else {
            unit_for(metadata, category, series, &measure_context)
        };
        let value_kind = if section_index > 1 {
            metadata
                .and_then(|metadata| metadata.get("flowValueKind"))
                .and_then(Value::as_str)
                .unwrap_or(&value_kind)
                .to_owned()
        } else {
            value_kind.clone()
        };
        if series.starts_with("Net Imports") {
            section_context = "Total Petroleum".to_owned();
        } else if series.starts_with("Crude Oil Net Imports") {
            section_context = "Crude Oil".to_owned();
        } else if series.starts_with("Total Products Net Imports") {
            section_context = "Total Products".to_owned();
        }
        let regional_detail = regional_anchor(series).is_some();
        let repeated_flattened_export =
            series == "Exports" && !section_context.is_empty() && !shape.two_stub_columns;
        if major_petroleum_group(series) || series.eq_ignore_ascii_case("adjustment") {
            subtype_context.clear();
        } else if gasoline_subtype(series) {
            subtype_context = series.to_owned();
        }
        if regional_detail {
        } else {
            measure_context = series.to_owned();
        }
        let mut label = if repeated_flattened_export {
            format!("{section_context} {series}")
        } else if regional_detail && !measure_context.is_empty() && measure_context != series {
            format!("{measure_context} {series}")
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
        } else if !regional_detail
            && !subtype_context.is_empty()
            && !gasoline_subtype(series)
            && !major_petroleum_group(series)
        {
            format!("{subtype_context} {series}")
        } else {
            series.to_owned()
        };
        if multiple_categories
            && !label
                .to_ascii_lowercase()
                .contains(&category.to_ascii_lowercase())
        {
            label = format!("{label} - {category}");
        }
        let occurrence = label_counts.entry(label.clone()).or_insert(0);
        *occurrence += 1;
        if *occurrence > 1 {
            label = format!("{label} (component {occurrence})");
        }
        let anchor = regional_anchor(series).or_else(|| {
            infer_locations(series).first().map(|location| {
                (
                    location.latitude,
                    location.longitude,
                    "country",
                    location.name.clone(),
                )
            })
        });
        let mut entity = entity_with_context(
            format!("{}-{}", slug(&label), shape.week_ending),
            plugin_id,
            context,
            approximate_release_time(shape.week_ending),
            label.clone(),
        );
        if let Some((latitude, longitude, _, _)) = anchor {
            entity.latitude = latitude;
            entity.longitude = longitude;
        }
        let mut properties = shared_correlation_properties(context);
        properties.insert("newsCategory".into(), json!("energy-inventory-observation"));
        properties.insert(
            "reportWeekEnding".into(),
            json!(shape.week_ending.to_string()),
        );
        properties.insert("tableSection".into(), json!(section_index));
        properties.insert("category".into(), json!(category));
        properties.insert("series".into(), json!(series));
        properties.insert("measureContext".into(), json!(measure_context));
        properties.insert("subtypeContext".into(), json!(subtype_context));
        properties.insert("value".into(), json!(current));
        properties.insert("unit".into(), json!(unit));
        properties.insert("packageDefaultUnit".into(), json!(default_unit));
        properties.insert("valueKind".into(), json!(value_kind));
        properties.insert("priorWeekValue".into(), json!(prior));
        properties.insert("weekOverWeekChange".into(), json!(week_change));
        properties.insert("weekOverWeekChangePct".into(), json!(week_change_pct));
        properties.insert("yearAgoValue".into(), json!(year_ago));
        properties.insert("yearOverYearChangePct".into(), json!(year_change_pct));
        properties.insert(
            "keyLevels".into(),
            json!([
                {"type":"current-week","label":"Current week","value":current},
                {"type":"prior-week","label":"Prior week","value":prior},
                {"type":"year-ago","label":"Year ago","value":year_ago},
            ]),
        );
        let momentum = match week_change {
            Some(change) if change > 0.0 => "rising",
            Some(change) if change < 0.0 => "falling",
            Some(_) => "flat",
            None => "unknown",
        };
        properties.insert("marketStructureAnalysis".into(), json!({
            "alias":"MSA",
            "scope":"weekly energy fundamentals",
            "weeklyMomentum":momentum,
            "weekOverWeekChange":week_change,
            "yearOverYearChangePct":year_change_pct,
            "interpretation":"Weekly EIA inventory/flow observations are fundamental inputs for energy trading and correlation; they are not intraday prices."
        }));
        properties.insert("timestampMeaning".into(), json!("Approximate Weekly Petroleum Status Report publication time (normally Wednesday 10:30am US Eastern after the report week); reportWeekEnding is the authoritative observation date."));
        if let Some((_, _, kind, name)) = anchor {
            properties.insert("locationName".into(), json!(name));
            properties.insert("locationType".into(), json!(kind));
            properties.insert(
                "isEventLocation".into(),
                json!(matches!(kind, "padd" | "padd-subdistrict" | "storage-hub")),
            );
            properties.insert("geographicMeaning".into(), json!(if kind == "country" {
                "Coordinates identify the named country origin/location associated with the trade or production row, not a discrete physical event."
            } else if matches!(kind, "market-region" | "multi-padd-aggregate") {
                "Coordinates are a representative point for a broad multi-region petroleum market aggregate, not a discrete physical event or precise storage location."
            } else {
                "Coordinates represent the petroleum market region or storage hub named by the EIA row."
            }));
        } else {
            properties.insert("isEventLocation".into(), json!(false));
            properties.insert(
                "geographicMeaning".into(),
                json!("National or aggregate row anchored to the configured energy-market hub."),
            );
        }
        if let Some(keys) = properties
            .get("correlationKeys")
            .and_then(Value::as_array)
            .cloned()
        {
            let mut keys = keys;
            keys.push(json!("energy:eia-wpsr"));
            keys.push(json!(format!("energy-series:{}", slug(series))));
            keys.push(json!(format!("energy-category:{}", slug(category))));
            properties.insert("correlationKeys".into(), json!(keys));
        }
        entity.properties = properties;
        entities.push(entity);
    }
    entities
}

fn title_case_series(value: &str) -> String {
    value
        .split_whitespace()
        .map(|word| {
            if word.eq_ignore_ascii_case("usa") || word.eq_ignore_ascii_case("lng") {
                word.to_ascii_uppercase()
            } else {
                let mut characters = word.chars();
                match characters.next() {
                    Some(first) => format!("{}{}", first.to_uppercase(), characters.as_str()),
                    None => String::new(),
                }
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn natural_gas_anchor(text: &str) -> Option<(f64, f64, &'static str, String)> {
    let lower = text.to_ascii_lowercase();
    if lower.contains("nonsalt") {
        return Some((
            32.0,
            -97.0,
            "market-region",
            "South Central nonsalt storage region".into(),
        ));
    }
    if lower.contains("salt") && lower.contains("south central") {
        return Some((
            29.5,
            -91.0,
            "market-region",
            "South Central salt storage region".into(),
        ));
    }
    if lower.contains("south central") {
        return Some((
            29.9,
            -92.1,
            "market-region",
            "South Central storage region".into(),
        ));
    }
    if lower.contains("east region") {
        return Some((
            40.44,
            -79.996,
            "market-region",
            "East natural-gas storage region".into(),
        ));
    }
    if lower.contains("midwest") {
        return Some((
            41.878,
            -87.632,
            "market-region",
            "Midwest natural-gas storage region".into(),
        ));
    }
    if lower.contains("mountain") {
        return Some((
            39.739,
            -104.990,
            "market-region",
            "Mountain natural-gas storage region".into(),
        ));
    }
    if lower.contains("pacific") {
        return Some((
            34.052,
            -118.243,
            "market-region",
            "Pacific natural-gas storage region".into(),
        ));
    }
    if lower.contains("lower 48") {
        return Some((
            39.828,
            -98.579,
            "market-region",
            "Lower 48 US natural-gas storage aggregate".into(),
        ));
    }
    regional_anchor(text)
}

fn parse_eia_release_date(value: &str) -> Option<NaiveDate> {
    let date_part = value.split_whitespace().next()?;
    let mut parts = date_part.split('-');
    let year = parts.next()?.parse().ok()?;
    let month = match parts.next()? {
        "Jan" => 1,
        "Feb" => 2,
        "Mar" => 3,
        "Apr" => 4,
        "May" => 5,
        "Jun" => 6,
        "Jul" => 7,
        "Aug" => 8,
        "Sep" => 9,
        "Oct" => 10,
        "Nov" => 11,
        "Dec" => 12,
        _ => return None,
    };
    let day = parts.next()?.parse().ok()?;
    NaiveDate::from_ymd_opt(year, month, day)
}

fn natgas_release_time(
    release_date: Option<&str>,
    week_ending: NaiveDate,
) -> chrono::DateTime<Utc> {
    let release = release_date
        .and_then(parse_eia_release_date)
        .unwrap_or_else(|| week_ending + chrono::Duration::days(6));
    let dst_start = nth_sunday(release.year(), 3, 2);
    let mut dst_end = NaiveDate::from_ymd_opt(release.year(), 11, 1).unwrap();
    while dst_end.weekday() != chrono::Weekday::Sun {
        dst_end += chrono::Duration::days(1);
    }
    let utc_offset = if release >= dst_start && release < dst_end {
        4
    } else {
        5
    };
    // EIA's standard Thursday/Friday slot is 10:30am Eastern. Holiday-alternate
    // releases on other weekdays (for example Thanksgiving-week Wednesday) are noon.
    let (eastern_hour, eastern_minute) = match release.weekday() {
        chrono::Weekday::Thu | chrono::Weekday::Fri => (10, 30),
        _ => (12, 0),
    };
    chrono::DateTime::<Utc>::from_naive_utc_and_offset(
        release
            .and_hms_opt(eastern_hour + utc_offset, eastern_minute, 0)
            .unwrap(),
        Utc,
    )
}

fn numeric(value: Option<&Value>) -> Option<f64> {
    value.and_then(|value| {
        value
            .as_f64()
            .or_else(|| value.as_str()?.trim().parse().ok())
    })
}

fn json_text(value: Option<&Value>) -> Option<&str> {
    value.and_then(Value::as_str)
}

/// Parse the official EIA Weekly Natural Gas Storage Report JSON. The payload
/// already contains current/prior/year rows plus derived five-year-average and
/// implied-flow comparisons for each storage region.
pub fn parse_eia_natgas_storage(
    bytes: &[u8],
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
) -> Vec<GeoEntity> {
    if !valid_coordinates(context.latitude, context.longitude) {
        return vec![];
    }
    let text = String::from_utf8_lossy(bytes);
    let text = text.trim_start_matches('\u{feff}');
    let Ok(payload) = serde_json::from_str::<Value>(text) else {
        return vec![];
    };
    let Some(series_rows) = payload.get("series").and_then(Value::as_array) else {
        return vec![];
    };
    let week_ending = json_text(payload.get("current_week"))
        .and_then(|value| NaiveDate::parse_from_str(value, "%Y-%m-%d").ok())
        .unwrap_or_else(|| Utc::now().date_naive());
    let timestamp = natgas_release_time(json_text(payload.get("release_date")), week_ending);
    let mut entities = Vec::new();
    for series in series_rows.iter().take(limit) {
        let Some(name) = json_text(series.get("name")) else {
            continue;
        };
        let label = title_case_series(name);
        let data = series.get("data").and_then(Value::as_array);
        let row_value = |index: usize| {
            data.and_then(|rows| rows.get(index))
                .and_then(Value::as_array)
                .and_then(|row| row.get(1))
                .and_then(Value::as_f64)
        };
        let current = row_value(0);
        let prior = row_value(1);
        let year_ago = row_value(2);
        if current.is_none() && prior.is_none() {
            continue;
        }
        let calculated = series
            .get("calculated")
            .cloned()
            .unwrap_or_else(|| json!({}));
        let calc = |key: &str| numeric(calculated.get(key));
        let five_year_average = calc("5yr-avg");
        let net_change = calc("net_change");
        let implied_flow = calc("implied_flow");
        let year_change_pct = calc("pct-change_yrago");
        let five_year_change_pct = calc("pct-chg_5yr-avg");
        let storage_vs_average = match (current, five_year_average) {
            (Some(current), Some(average)) => Some(current - average),
            _ => None,
        };
        let storage_vs_year_ago = match (current, year_ago) {
            (Some(current), Some(year_ago)) => Some(current - year_ago),
            _ => None,
        };
        let anchor = natural_gas_anchor(name);
        let mut entity = entity_with_context(
            format!("{}-{}", slug(&label), week_ending),
            plugin_id,
            context,
            timestamp,
            label.clone(),
        );
        if let Some((latitude, longitude, _, _)) = anchor {
            entity.latitude = latitude;
            entity.longitude = longitude;
        }
        let mut properties = shared_correlation_properties(context);
        properties.insert(
            "newsCategory".into(),
            json!("natural-gas-storage-observation"),
        );
        properties.insert("reportWeekEnding".into(), json!(week_ending.to_string()));
        properties.insert(
            "releaseDate".into(),
            json!(json_text(payload.get("release_date"))),
        );
        properties.insert("seriesId".into(), json!(json_text(series.get("series_id"))));
        properties.insert("series".into(), json!(name));
        properties.insert("value".into(), json!(current));
        properties.insert("unit".into(), json!(json_text(series.get("units"))));
        properties.insert(
            "unitShort".into(),
            json!(json_text(series.get("unitsshort"))),
        );
        properties.insert("valueKind".into(), json!("natural-gas-storage-stock"));
        properties.insert("priorWeekValue".into(), json!(prior));
        properties.insert("yearAgoValue".into(), json!(year_ago));
        properties.insert("fiveYearAverageValue".into(), json!(five_year_average));
        properties.insert("netChange".into(), json!(net_change));
        properties.insert("impliedFlow".into(), json!(implied_flow));
        properties.insert("yearOverYearChangePct".into(), json!(year_change_pct));
        properties.insert(
            "fiveYearAverageChangePct".into(),
            json!(five_year_change_pct),
        );
        properties.insert("storageVsFiveYearAverage".into(), json!(storage_vs_average));
        properties.insert("storageVsYearAgo".into(), json!(storage_vs_year_ago));
        properties.insert(
            "keyLevels".into(),
            json!([
                {"type":"current-week","label":"Current week","value":current},
                {"type":"prior-week","label":"Prior week","value":prior},
                {"type":"year-ago","label":"Year ago","value":year_ago},
                {"type":"five-year-average","label":"Five-year average","value":five_year_average},
            ]),
        );
        // Implied flow excludes reportable reclassifications, so it is the
        // correct physical injection/withdrawal direction when both values exist.
        let flow_basis = implied_flow.or(net_change);
        let flow_state = match flow_basis {
            Some(change) if change > 0.0 => "injection",
            Some(change) if change < 0.0 => "withdrawal",
            Some(_) => "unchanged",
            None => "unknown",
        };
        properties.insert("marketStructureAnalysis".into(), json!({
            "alias":"MSA",
            "scope":"weekly natural-gas fundamentals",
            "storageFlowState":flow_state,
            "storageFlowBasis":flow_basis,
            "netChangeBcf":net_change,
            "impliedFlowBcf":implied_flow,
            "storageVsFiveYearAverageBcf":storage_vs_average,
            "yearOverYearChangePct":year_change_pct,
            "fiveYearAverageChangePct":five_year_change_pct,
            "interpretation":"Weekly EIA gas storage observations are fundamental inputs for natural-gas trading and weather/news correlation; negative implied flow denotes withdrawals and positive implied flow denotes injections; net change can differ because of reportable reclassifications."
        }));
        properties.insert("timestampMeaning".into(), json!("Approximate Weekly Natural Gas Storage Report release time using EIA's 10:30am US Eastern standard Thursday/Friday slot and noon holiday-alternate weekday schedule; reportWeekEnding is the authoritative observation date."));
        if let Some((_, _, kind, location_name)) = anchor {
            properties.insert("locationName".into(), json!(location_name));
            properties.insert("locationType".into(), json!(kind));
            properties.insert("isEventLocation".into(), json!(false));
            properties.insert("geographicMeaning".into(), json!("Coordinates are a representative point for the EIA natural-gas storage region, not a discrete physical event or individual storage facility."));
        } else {
            properties.insert("isEventLocation".into(), json!(false));
            properties.insert(
                "geographicMeaning".into(),
                json!("Aggregate row anchored to the configured natural-gas market hub."),
            );
        }
        if let Some(keys) = properties
            .get("correlationKeys")
            .and_then(Value::as_array)
            .cloned()
        {
            let mut keys = keys;
            keys.push(json!("energy:eia-natural-gas-storage"));
            keys.push(json!(format!("energy-series:{}", slug(name))));
            keys.push(json!("commodity:natural-gas"));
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

    fn context() -> SourceContext {
        SourceContext {
            latitude: 35.985,
            longitude: -96.767,
            anchor_label: "Cushing".into(),
            theme: "energy".into(),
            asset_class: "energy-commodity".into(),
            keywords: vec!["crude-oil".into()],
            related_layers: vec![],
        }
    }

    #[test]
    fn parses_one_stub_inventory_rows() {
        let csv = b"STUB_1,11/20/26,11/13/26,Difference,11/21/25,Percent Change\nCrude Oil,692.371,694.158,-1.786,838.353,-17.4\nCushing,25.613,26.147,-0.534,21.753,17.7\n";
        let mut metadata = Map::new();
        metadata.insert("unit".into(), json!("million barrels"));
        metadata.insert("valueKind".into(), json!("inventory-stock"));
        let entities = parse_eia_wpsr_table(csv, "test.energy", &context(), Some(&metadata), 10);
        assert_eq!(entities.len(), 2);
        assert_eq!(entities[0].properties["value"], json!(692.371));
        assert_eq!(
            entities[1].properties["locationName"],
            json!("Cushing Oklahoma")
        );
        assert_eq!(entities[1].latitude, 35.985);
    }

    #[test]
    fn parses_two_stub_flow_rows() {
        let csv = b"STUB_1,STUB_2,11/20/26,11/13/26,Difference,11/21/25,Percent Change\nRefiner Inputs and Utilization ,Gulf Coast (PADD 3),\"9,787\",\"9,420\",368,\"9,110\",7.4\n";
        let mut metadata = Map::new();
        metadata.insert("unit".into(), json!("thousand barrels per day"));
        let entities = parse_eia_wpsr_table(csv, "test.energy", &context(), Some(&metadata), 10);
        assert_eq!(entities.len(), 1);
        assert_eq!(entities[0].properties["value"], json!(9787.0));
        assert_eq!(
            entities[0].properties["locationName"],
            json!("Gulf Coast PADD 3")
        );
    }
    #[test]
    fn keeps_latin1_placeholder_rows() {
        let csv = b"STUB_1,11/20/26,11/13/26,Difference,11/21/25,Percent Change\nTotal Products Net Imports,\"-6,551\",\"-5,647\",-904,\"-6,033\",\"\x96 \x96\"\nImports,\"1,381\",\"1,729\",-348,\"1,699\",-18.7\n";
        let entities = parse_eia_wpsr_table(csv, "test.energy", &context(), None, 10);
        assert_eq!(entities.len(), 2);
        assert_eq!(entities[0].properties["value"], json!(-6551.0));
    }
    #[test]
    fn honors_table_one_percent_change_column_order() {
        let csv = b"STUB_1,11/20/26,11/13/26,Difference,Percent Change,11/21/25,Difference,Percent Change\nCrude Oil,692.371,694.158,-1.786,-0.3,838.353,-145.982,-17.4\n";
        let entities = parse_eia_wpsr_table(csv, "test.energy", &context(), None, 10);
        assert_eq!(entities.len(), 1);
        assert_eq!(entities[0].properties["yearAgoValue"], json!(838.353));
        assert_eq!(
            entities[0].properties["yearOverYearChangePct"],
            json!(-17.4)
        );
        assert_eq!(entities[0].properties["weekOverWeekChangePct"], json!(-0.3));
    }
    #[test]
    fn parses_repeated_table_sections_with_flow_units() {
        let csv = b"STUB_1,11/20/26,11/13/26,Difference,Percent Change,11/21/25,Difference,Percent Change\nCrude Oil,692.371,694.158,-1.786,-0.3,838.353,-145.982,-17.4\nSTUB_1,STUB_2,11/20/26,11/13/26,Difference,11/21/25,Difference\nCrude Oil Supply,(1) Domestic Production,\"14,065\",\"14,032\",33,\"13,814\",251\n";
        let mut metadata = Map::new();
        metadata.insert("unit".into(), json!("million barrels"));
        metadata.insert("flowUnit".into(), json!("thousand barrels per day"));
        metadata.insert("flowValueKind".into(), json!("supply-demand-flow"));
        let entities = parse_eia_wpsr_table(csv, "test.energy", &context(), Some(&metadata), 10);
        assert_eq!(entities.len(), 2);
        assert_eq!(
            entities[1].label,
            Some("Domestic Production - Crude Oil Supply".into())
        );
        assert_eq!(entities[1].properties["value"], json!(14065.0));
        assert_eq!(
            entities[1].properties["unit"],
            json!("thousand barrels per day")
        );
        assert_eq!(entities[1].properties["tableSection"], json!(2));
    }
    #[test]
    fn regional_utilization_inherits_percent_units() {
        let csv = b"STUB_1,STUB_2,11/20/26,11/13/26,Difference,11/21/25,Percent Change
Refiner Inputs and Utilization ,Percent Utilization,97.5,95.2,2.3,94.1,3.6
Refiner Inputs and Utilization ,Gulf Coast (PADD 3),99.0,98.0,1.0,96.0,3.1
";
        let mut metadata = Map::new();
        metadata.insert("unit".into(), json!("thousand barrels per day"));
        let entities = parse_eia_wpsr_table(csv, "test.energy", &context(), Some(&metadata), 10);
        assert_eq!(entities.len(), 2);
        assert_eq!(entities[1].properties["unit"], json!("percent"));
    }
    #[test]
    fn parses_natgas_storage_regions_and_holiday_release_date() {
        let payload = br#"{
            "release_date":"2026-Nov-25 00:00:00",
            "current_week":"2026-11-20",
            "series":[
                {
                    "series_id":"png.nw2_epg0_swo_r48_bcf.w",
                    "name":"total lower 48 states",
                    "units":"billion cubic feet",
                    "unitsshort":"bcf",
                    "calculated":{"5yr-avg":3778,"net_change":-24,"implied_flow":-24,"pct-change_yrago":-2.0,"pct-chg_5yr-avg":2.1},
                    "data":[["2026-11-20",3858],["2026-11-13",3882],["2025-11-20",3937]]
                },
                {
                    "series_id":"png.nw2_epg0_sno_r33_bcf.w",
                    "name":"south central nonsalt region",
                    "units":"billion cubic feet",
                    "unitsshort":"bcf",
                    "calculated":{"5yr-avg":913,"net_change":-1,"implied_flow":-1},
                    "data":[["2026-11-20",924],["2026-11-13",925],["2025-11-20",950]]
                }
            ]
        }"#;
        let entities = parse_eia_natgas_storage(payload, "test.energy", &context(), 10);
        assert_eq!(entities.len(), 2);
        assert_eq!(
            entities[0].timestamp.to_rfc3339(),
            "2026-11-25T17:00:00+00:00"
        );
        assert_eq!(entities[0].properties["value"], json!(3858.0));
        assert_eq!(
            entities[0].properties["storageVsFiveYearAverage"],
            json!(80.0)
        );
        assert_eq!(entities[1].latitude, 32.0);
        assert_eq!(entities[1].longitude, -97.0);
    }

    #[test]
    fn natgas_flow_direction_uses_implied_flow_over_reclassified_net_change() {
        let payload = br#"{
            "release_date":"2026-Dec-03 00:00:00",
            "current_week":"2026-11-27",
            "series":[{
                "series_id":"test",
                "name":"east region",
                "units":"billion cubic feet",
                "unitsshort":"bcf",
                "calculated":{"net_change":5,"implied_flow":-3},
                "data":[["2026-11-27",900],["2026-11-20",895],["2025-11-27",850]]
            }]
        }"#;
        let entities = parse_eia_natgas_storage(payload, "test.energy", &context(), 10);
        assert_eq!(entities.len(), 1);
        assert_eq!(
            entities[0].properties["marketStructureAnalysis"]["storageFlowState"],
            json!("withdrawal")
        );
        assert_eq!(
            entities[0].properties["marketStructureAnalysis"]["storageFlowBasis"],
            json!(-3.0)
        );
    }

    #[test]
    fn gasoline_adjustment_is_not_conventional() {
        let csv = b"STUB_1,STUB_2,11/20/26,11/13/26,Difference,11/21/25,Percent Change
Refiner and Blender Net Production ,Reformulated,100,90,10,80,25
Refiner and Blender Net Production ,Conventional,200,190,10,180,11
Refiner and Blender Net Production ,Adjustment,5,4,1,3,67
";
        let entities = parse_eia_wpsr_table(csv, "test.energy", &context(), None, 10);
        assert_eq!(entities.len(), 3);
        assert_eq!(entities[2].label, Some("Adjustment".into()));
    }
}
