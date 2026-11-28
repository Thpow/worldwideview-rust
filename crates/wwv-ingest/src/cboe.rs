use crate::support::valid_coordinates;
use crate::yahoo::{entity_with_context, shared_correlation_properties, SourceContext};
use chrono::{DateTime, Datelike, NaiveDate, Utc};
use serde_json::{json, Map, Value};
use wwv_core::GeoEntity;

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

fn decode_next_flight_payload(html: &str) -> String {
    let marker = "self.__next_f.push([1,\"";
    let terminator = "\"])</script>";
    let mut output = String::new();
    let mut cursor = 0;
    while let Some(relative_start) = html[cursor..].find(marker) {
        let start = cursor + relative_start + marker.len();
        let Some(relative_end) = html[start..].find(terminator) else {
            break;
        };
        let end = start + relative_end;
        let encoded = &html[start..end];
        if let Ok(decoded) = serde_json::from_str::<String>(&format!("\"{encoded}\"")) {
            output.push_str(&decoded);
        }
        cursor = end + terminator.len();
    }
    output
}

fn extract_data(payload: &str) -> Option<Value> {
    for line in payload.lines() {
        if !line.contains("\"optionsData\"") || !line.contains("\"selectedDate\"") {
            continue;
        }
        let (_, json_text) = line.split_once(':')?;
        let value = serde_json::from_str::<Value>(json_text).ok()?;
        return value.get(3)?.get("data").cloned();
    }
    None
}

fn eastern_time(year: i32, month: u32, day: u32, hour: u32, minute: u32) -> DateTime<Utc> {
    let date = NaiveDate::from_ymd_opt(year, month, day).unwrap();
    let mut dst_start = NaiveDate::from_ymd_opt(year, 3, 1).unwrap();
    while dst_start.weekday() != chrono::Weekday::Sun {
        dst_start += chrono::Duration::days(1);
    }
    dst_start += chrono::Duration::weeks(1);
    let mut dst_end = NaiveDate::from_ymd_opt(year, 11, 1).unwrap();
    while dst_end.weekday() != chrono::Weekday::Sun {
        dst_end += chrono::Duration::days(1);
    }
    let utc_offset_hours = if date >= dst_start && date < dst_end {
        4
    } else {
        5
    };
    DateTime::<Utc>::from_naive_utc_and_offset(
        date.and_hms_opt(hour + utc_offset_hours, minute, 0)
            .unwrap(),
        Utc,
    )
}

fn as_number(value: Option<&Value>) -> Option<f64> {
    value.and_then(|value| {
        value
            .as_f64()
            .or_else(|| value.as_str()?.replace(',', "").parse().ok())
    })
}

fn ratio(rows: Option<&Vec<Value>>, index: usize) -> Option<f64> {
    let row = rows?.get(index)?;
    let call = as_number(row.get("call"))?;
    let put = as_number(row.get("put"))?;
    (call != 0.0).then_some(put / call)
}

fn display_name(name: &str) -> String {
    name.split_whitespace()
        .map(|word| match word {
            "SUM" => "Sum".into(),
            "TOTAL" => "Total".into(),
            "OF" => "of".into(),
            "AND" => "and".into(),
            "ALL" => "All".into(),
            "INDEX" => "Index".into(),
            "EXCHANGE" => "Exchange".into(),
            "TRADED" => "Traded".into(),
            "PRODUCTS" => "Products".into(),
            "EQUITY" => "Equity".into(),
            "VOLATILITY" => "Volatility".into(),
            "BINARY" => "Binary".into(),
            "OPTIONS" => "Options".into(),
            "+" => "+".into(),
            _ if word.chars().any(|character| character.is_ascii_digit())
                || word
                    .chars()
                    .filter(|character| character.is_ascii_alphabetic())
                    .all(|character| character.is_ascii_uppercase())
                    && word.chars().count() <= 6 =>
            {
                word.into()
            }
            _ => {
                let lower = word.to_ascii_lowercase();
                let mut characters = lower.chars();
                match characters.next() {
                    Some(first) => format!("{}{}", first.to_uppercase(), characters.as_str()),
                    None => String::new(),
                }
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn product_kind(name: &str) -> &'static str {
    if matches!(
        name,
        "SUM OF ALL PRODUCTS" | "INDEX OPTIONS" | "EXCHANGE TRADED PRODUCTS" | "EQUITY OPTIONS"
    ) {
        "market-segment"
    } else if name.contains("VIX") {
        "volatility-index-options"
    } else if name.contains("BINARY") {
        "binary-options"
    } else {
        "index-options"
    }
}

fn correlation_product_keys(name: &str) -> Vec<String> {
    let mut keys = vec![
        "options:cboe-daily-statistics".into(),
        format!("options-product:{}", slug(name)),
    ];
    if name.contains("VIX") {
        keys.push("volatility:vix".into());
    }
    if name.contains("SPX") || name == "INDEX OPTIONS" {
        keys.push("index:spx".into());
    }
    if name == "SUM OF ALL PRODUCTS" {
        keys.push("asset-class:options".into());
    }
    keys
}

fn add_correlation_keys(properties: &mut Map<String, Value>, keys: Vec<String>) {
    if let Some(existing) = properties
        .get("correlationKeys")
        .and_then(Value::as_array)
        .cloned()
    {
        let mut existing = existing;
        existing.extend(keys.into_iter().map(Value::String));
        properties.insert("correlationKeys".into(), json!(existing));
    }
}

fn ratio_product_key(name: &str) -> Option<&str> {
    let base = name.strip_suffix(" PUT/CALL RATIO")?;
    Some(match base {
        "TOTAL" => "SUM OF ALL PRODUCTS",
        "INDEX" => "INDEX OPTIONS",
        "EQUITY" => "EQUITY OPTIONS",
        other => other,
    })
}

fn base_properties(
    context: &SourceContext,
    selected_date: &str,
    category: &str,
    label: &str,
) -> Map<String, Value> {
    let mut properties = shared_correlation_properties(context);
    properties.insert(
        "newsCategory".into(),
        json!("options-positioning-observation"),
    );
    properties.insert("observationDate".into(), json!(selected_date));
    properties.insert("dataProvider".into(), json!("Cboe"));
    properties.insert("report".into(), json!("Daily Market Statistics"));
    properties.insert("category".into(), json!(category));
    properties.insert("series".into(), json!(label));
    properties.insert("locationName".into(), json!("Cboe Chicago options market"));
    properties.insert("locationType".into(), json!("exchange"));
    properties.insert("isEventLocation".into(), json!(false));
    properties.insert("geographicMeaning".into(), json!("Coordinates represent the Cboe options market center in Chicago; rows are market statistics, not discrete physical events."));
    properties.insert("timestampMeaning".into(), json!("Approximate 4pm US Eastern options-market close on the selected trading date; observationDate is authoritative."));
    properties
}

/// Parse Cboe's daily options market-statistics page. The public page embeds
/// the complete statistical payload in split React Flight script chunks, so the
/// chunks are decoded and concatenated before the data object is extracted.
pub fn parse_cboe_daily_options_statistics(
    bytes: &[u8],
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
) -> Vec<GeoEntity> {
    if !valid_coordinates(context.latitude, context.longitude) {
        return vec![];
    }
    let html = String::from_utf8_lossy(bytes);
    let payload = decode_next_flight_payload(&html);
    let Some(data) = extract_data(&payload) else {
        return vec![];
    };
    let Some(options) = data.get("optionsData").and_then(Value::as_object) else {
        return vec![];
    };
    let selected_date = data
        .get("selectedDate")
        .and_then(Value::as_str)
        .map(str::to_owned)
        .unwrap_or_else(|| Utc::now().date_naive().to_string());
    let selected_date = selected_date.as_str();
    let date = NaiveDate::parse_from_str(selected_date, "%Y-%m-%d")
        .unwrap_or_else(|_| Utc::now().date_naive());
    let timestamp = eastern_time(date.year(), date.month(), date.day(), 16, 0);
    let mut entities = Vec::new();

    for (name, rows_value) in options.iter() {
        if name == "ratios" {
            continue;
        }
        let Some(rows) = rows_value.as_array() else {
            continue;
        };
        let volume = rows.first().cloned().unwrap_or_else(|| json!({}));
        let open_interest = rows.get(1).cloned().unwrap_or_else(|| json!({}));
        let volume_ratio = ratio(Some(rows), 0);
        let open_interest_ratio = ratio(Some(rows), 1);
        let display = display_name(name);
        let label = if display.ends_with("Options") {
            format!("{display} Volume and Open Interest")
        } else {
            format!("{display} Options Volume and Open Interest")
        };
        let mut entity = entity_with_context(
            format!("{}-{}", slug(name), selected_date),
            plugin_id,
            context,
            timestamp,
            label.clone(),
        );
        let mut properties = base_properties(context, selected_date, product_kind(name), name);
        for (prefix, row) in [("volume", volume), ("openInterest", open_interest)] {
            for side in ["call", "put", "total"] {
                properties.insert(
                    format!("{prefix}{}{}", &side[..1].to_uppercase(), &side[1..]),
                    json!(as_number(row.get(side))),
                );
            }
        }
        properties.insert("volumePutCallRatio".into(), json!(volume_ratio));
        properties.insert(
            "openInterestPutCallRatio".into(),
            json!(open_interest_ratio),
        );
        properties.insert("keyLevels".into(), json!([
            {"type":"volume-put-call-ratio","label":"Volume put/call ratio","value":volume_ratio},
            {"type":"open-interest-put-call-ratio","label":"Open-interest put/call ratio","value":open_interest_ratio},
        ]));
        let volume_bias = match volume_ratio {
            Some(value) if value > 1.0 => "put-heavy",
            Some(value) if value < 0.8 => "call-heavy",
            Some(_) => "balanced",
            None => "unknown",
        };
        let open_interest_bias = match open_interest_ratio {
            Some(value) if value > 1.0 => "put-heavy",
            Some(value) if value < 0.8 => "call-heavy",
            Some(_) => "balanced",
            None => "unknown",
        };
        properties.insert("marketStructureAnalysis".into(), json!({
            "alias":"MSA",
            "scope":"Cboe daily options positioning",
            "volumePositioningBias":volume_bias,
            "openInterestPositioningBias":open_interest_bias,
            "volumePutCallRatio":volume_ratio,
            "openInterestPutCallRatio":open_interest_ratio,
            "interpretation":"Daily Cboe volume and open-interest put/call ratios are positioning and sentiment inputs for options, index, volatility, and cross-asset correlation."
        }));
        add_correlation_keys(&mut properties, correlation_product_keys(name));
        entity.properties = properties;
        entities.push(entity);
    }

    if let Some(ratios) = options.get("ratios").and_then(Value::as_array) {
        for ratio_row in ratios {
            let Some(name) = ratio_row.get("name").and_then(Value::as_str) else {
                continue;
            };
            let value = as_number(ratio_row.get("value"));
            let label = title_case_ratio(name);
            let mut entity = entity_with_context(
                format!("ratio-{}-{}", slug(name), selected_date),
                plugin_id,
                context,
                timestamp,
                label.clone(),
            );
            let product_rows = ratio_product_key(name)
                .and_then(|key| options.get(key))
                .and_then(Value::as_array);
            let exact_volume_ratio = ratio(product_rows, 0);
            let volume_total = product_rows
                .and_then(|rows| rows.first())
                .and_then(|row| as_number(row.get("total")));
            let mut properties = base_properties(context, selected_date, "put-call-ratio", name);
            properties.insert("value".into(), json!(value));
            properties.insert("unit".into(), json!("put/call ratio"));
            properties.insert("valueKind".into(), json!("options-sentiment-ratio"));
            properties.insert("exactVolumePutCallRatio".into(), json!(exact_volume_ratio));
            properties.insert("volumeTotal".into(), json!(volume_total));
            let key_ratio =
                if volume_total == Some(0.0) || (volume_total.is_none() && value == Some(0.0)) {
                    None
                } else {
                    exact_volume_ratio.or(value)
                };
            properties.insert("keyLevels".into(), json!([
                {"type":"put-call-ratio","label":name,"value":key_ratio},
                {"type":"balanced-threshold","label":"Balanced positioning threshold","value":1.0},
                {"type":"call-heavy-threshold","label":"Call-heavy positioning threshold","value":0.8},
            ]));
            let bias = if volume_total == Some(0.0) {
                "no-volume"
            } else if let Some(number) = exact_volume_ratio.or(value) {
                if number == 0.0 && volume_total.is_none() {
                    "no-signal"
                } else if number > 1.0 {
                    "put-heavy"
                } else if number < 0.8 {
                    "call-heavy"
                } else {
                    "balanced"
                }
            } else {
                "unknown"
            };
            properties.insert("marketStructureAnalysis".into(), json!({
                "alias":"MSA",
                "scope":"Cboe daily options sentiment",
                "positioningBias":bias,
                "putCallRatio":exact_volume_ratio.or(value),
                "displayedPutCallRatio":value,
                "volumeTotal":volume_total,
                "interpretation":"Values above one indicate more put than call activity; values below 0.8 indicate call-heavy positioning. Zero-volume and ratio-only zero rows are treated as no-signal rather than directional positioning."
            }));
            add_correlation_keys(
                &mut properties,
                vec![
                    "options:cboe-daily-statistics".into(),
                    format!("options-ratio:{}", slug(name)),
                ],
            );
            entity.properties = properties;
            entities.push(entity);
        }
    }
    entities.truncate(limit);
    entities
}

fn title_case_ratio(name: &str) -> String {
    let base = name.strip_suffix(" PUT/CALL RATIO").unwrap_or(name);
    let formatted = display_name(base);
    if formatted.starts_with("CBOE") {
        format!("{formatted} Put/Call Ratio")
    } else {
        format!("Cboe {formatted} Put/Call Ratio")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn context() -> SourceContext {
        SourceContext {
            latitude: 41.876,
            longitude: -87.632,
            anchor_label: "Cboe Chicago".into(),
            theme: "options-positioning".into(),
            asset_class: "options".into(),
            keywords: vec![],
            related_layers: vec![],
        }
    }

    #[test]
    fn parses_split_react_flight_statistics() {
        let flight = r#"25:["$","$L33",null,{"data":{"optionsData":{"ratios":[{"name":"TOTAL PUT/CALL RATIO","value":"0.83"}],"SUM OF ALL PRODUCTS":[{"name":"VOLUME","call":100,"put":83,"total":183},{"name":"OPEN INTEREST","call":1000,"put":1200,"total":2200}],"CBOE VOLATILITY INDEX (VIX)":[{"name":"VOLUME","call":10,"put":12,"total":22},{"name":"OPEN INTEREST","call":100,"put":90,"total":190}]},"selectedDate":"2026-11-27","minDate":"2019-10-07","prevTradingDay":"2026-11-27"}}]"#;
        let encoded = serde_json::to_string(flight).unwrap();
        let middle = encoded.len() / 2;
        let html = format!(
            "<script>self.__next_f.push([1,{}])</script><script>self.__next_f.push([1,{}])</script>",
            serde_json::to_string(&flight[..middle]).unwrap(),
            serde_json::to_string(&flight[middle..]).unwrap()
        );
        assert!(encoded.len() > flight.len());
        let entities =
            parse_cboe_daily_options_statistics(html.as_bytes(), "test.cboe", &context(), 60);
        assert_eq!(entities.len(), 3);
        assert_eq!(entities[0].properties["volumeTotal"], json!(183.0));
        assert_eq!(entities[0].properties["volumePutCallRatio"], json!(0.83));
        assert!(entities[2].properties["correlationKeys"]
            .as_array()
            .unwrap()
            .contains(&json!("options-ratio:total-put-call-ratio")));
    }

    #[test]
    fn zero_volume_ratio_is_not_directional() {
        let flight = r#"25:["$","$L33",null,{"data":{"optionsData":{"ratios":[{"name":"OEX PUT/CALL RATIO","value":"0.00"}],"OEX":[{"name":"VOLUME","call":0,"put":0,"total":0},{"name":"OPEN INTEREST","call":10,"put":20,"total":30}]},"selectedDate":"2026-11-27"}}]"#;
        let encoded = serde_json::to_string(flight).unwrap();
        let html = format!("<script>self.__next_f.push([1,{encoded}])</script>");
        let entities =
            parse_cboe_daily_options_statistics(html.as_bytes(), "test.cboe", &context(), 60);
        let ratio = entities
            .iter()
            .find(|entity| entity.id.contains("ratio-oex"))
            .unwrap();
        assert_eq!(
            ratio.properties["marketStructureAnalysis"]["positioningBias"],
            json!("no-volume")
        );
        assert_eq!(ratio.properties["keyLevels"][0]["value"], json!(null));
    }
}
