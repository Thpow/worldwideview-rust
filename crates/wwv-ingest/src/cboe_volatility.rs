use crate::support::valid_coordinates;
use crate::yahoo::{entity_with_context, shared_correlation_properties, SourceContext};
use chrono::{DateTime, Datelike, NaiveDate, TimeZone, Utc, Weekday};
use chrono_tz::America::New_York;
use serde_json::{json, Value};
use wwv_core::GeoEntity;

#[derive(Clone)]
struct Row {
    date: NaiveDate,
    open: Option<f64>,
    high: Option<f64>,
    low: Option<f64>,
    close: f64,
}

fn parse_csv(symbol: &str, text: &str) -> Vec<Row> {
    let mut reader = csv::ReaderBuilder::new()
        .flexible(true)
        .from_reader(text.as_bytes());
    let headers = match reader.headers() {
        Ok(headers) => headers.clone(),
        Err(_) => return vec![],
    };
    let index = |name: &str| headers.iter().position(|header| header.trim() == name);
    let close_ix = index("CLOSE").or_else(|| index(symbol));
    let (Some(date_ix), Some(close_ix)) = (index("DATE"), close_ix) else {
        return vec![];
    };
    let open_ix = index("OPEN");
    let high_ix = index("HIGH");
    let low_ix = index("LOW");
    let mut rows = Vec::new();
    for row in reader.records().flatten() {
        let Some(date) = row
            .get(date_ix)
            .and_then(|value| NaiveDate::parse_from_str(value.trim(), "%m/%d/%Y").ok())
        else {
            continue;
        };
        let Some(close) = row
            .get(close_ix)
            .and_then(|value| value.trim().parse().ok())
        else {
            continue;
        };
        let number = |index: Option<usize>| {
            index.and_then(|index| row.get(index).and_then(|value| value.trim().parse().ok()))
        };
        rows.push(Row {
            date,
            open: number(open_ix),
            high: number(high_ix),
            low: number(low_ix),
            close,
        });
    }
    rows.sort_by_key(|row| row.date);
    if rows.len() > 520 {
        rows = rows.split_off(rows.len() - 520);
    }
    let _ = symbol;
    rows
}

fn sma(rows: &[Row], count: usize) -> Option<f64> {
    if rows.len() < count {
        return None;
    }
    Some(
        rows.iter()
            .rev()
            .take(count)
            .map(|row| row.close)
            .sum::<f64>()
            / count as f64,
    )
}

fn round2(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

fn pct_change(rows: &[Row], days: usize) -> Option<f64> {
    if rows.len() <= days {
        return None;
    }
    let current = rows[rows.len() - 1].close;
    let previous = rows[rows.len() - 1 - days].close;
    if previous == 0.0 {
        None
    } else {
        Some(((current - previous) / previous) * 100.0)
    }
}

fn percentile(rows: &[Row], close: f64) -> Option<f64> {
    if rows.len() < 20 {
        return None;
    }
    let window = rows.iter().rev().take(252).collect::<Vec<_>>();
    let below = window.iter().filter(|row| row.close <= close).count();
    Some((below as f64 / window.len() as f64) * 100.0)
}

fn fourth_thursday_november(year: i32) -> NaiveDate {
    let mut date = NaiveDate::from_ymd_opt(year, 11, 1).unwrap();
    while date.weekday() != Weekday::Thu {
        date += chrono::Duration::days(1);
    }
    date + chrono::Duration::days(21)
}

fn is_scheduled_early_close(date: NaiveDate) -> bool {
    let weekday = date.weekday();
    let weekend = matches!(weekday, Weekday::Sat | Weekday::Sun);
    !weekend
        && (date == fourth_thursday_november(date.year()) + chrono::Duration::days(1)
            || (date.month() == 12 && date.day() == 24)
            || (date.month() == 7 && date.day() == 3))
}

fn close_time(date: NaiveDate) -> DateTime<Utc> {
    let close_hour = if is_scheduled_early_close(date) {
        13
    } else {
        16
    };
    New_York
        .from_local_datetime(&date.and_hms_opt(close_hour, 0, 0).unwrap())
        .single()
        .map(|timestamp| timestamp.with_timezone(&Utc))
        .unwrap_or_else(|| {
            DateTime::from_naive_utc_and_offset(
                date.and_hms_opt(close_hour + 5, 0, 0).unwrap(),
                Utc,
            )
        })
}

fn regime(symbol: &str, close: f64) -> &'static str {
    match symbol {
        "VIX" | "VIX9D" | "VIX3M" | "VXN" | "VXD" => {
            if close >= 30.0 {
                "stress-volatility"
            } else if close >= 20.0 {
                "elevated-volatility"
            } else if close < 15.0 {
                "compressed-volatility"
            } else {
                "typical-volatility"
            }
        }
        "VVIX" => {
            if close >= 120.0 {
                "vol-of-vol-stress"
            } else if close >= 100.0 {
                "elevated-vol-of-vol"
            } else {
                "typical-vol-of-vol"
            }
        }
        "SKEW" => {
            if close >= 145.0 {
                "high-tail-risk-pricing"
            } else if close >= 130.0 {
                "elevated-tail-risk-pricing"
            } else {
                "typical-tail-risk-pricing"
            }
        }
        _ => "typical-volatility",
    }
}

fn index_name(symbol: &str) -> &str {
    match symbol {
        "VIX" => "Cboe VIX 30-Day Volatility Index",
        "VIX9D" => "Cboe VIX9D Short-Term Volatility Index",
        "VIX3M" => "Cboe VIX3M Three-Month Volatility Index",
        "VVIX" => "Cboe VVIX Volatility-of-Volatility Index",
        "VXN" => "Cboe VXN Nasdaq-100 Volatility Index",
        "VXD" => "Cboe VXD Dow Jones Volatility Index",
        "SKEW" => "Cboe SKEW Tail-Risk Index",
        _ => "Cboe Volatility Index",
    }
}

pub fn parse_cboe_volatility(
    payload: &Value,
    plugin_id: &str,
    context: &SourceContext,
) -> Vec<GeoEntity> {
    if !valid_coordinates(context.latitude, context.longitude) {
        return vec![];
    }
    let Some(files) = payload.get("files").and_then(Value::as_object) else {
        return vec![];
    };
    let mut parsed = Vec::new();
    for (symbol, text) in files {
        if let Some(text) = text.as_str() {
            let rows = parse_csv(symbol, text);
            if let Some(latest) = rows.last().cloned() {
                parsed.push((symbol.clone(), rows, latest));
            }
        }
    }
    parsed.sort_by(|left, right| left.0.cmp(&right.0));
    let close_for = |target: &str| {
        parsed
            .iter()
            .find(|(symbol, _, _)| symbol == target)
            .map(|(_, _, latest)| latest.close)
    };
    let vix9d = close_for("VIX9D");
    let vix = close_for("VIX");
    let vix3m = close_for("VIX3M");
    let term_state = match (vix9d, vix3m) {
        (Some(short), Some(long)) if short > long => "volatility-backwardation",
        (Some(short), Some(long)) if long > short => "volatility-contango",
        (Some(_), Some(_)) => "flat-volatility-term-structure",
        _ => "incomplete-term-structure",
    };
    let term_spread = vix3m.zip(vix9d).map(|(long, short)| long - short);
    let mut entities = Vec::new();
    for (symbol, rows, latest) in parsed {
        let timestamp = close_time(latest.date);
        let mut entity = entity_with_context(
            symbol.to_ascii_lowercase(),
            plugin_id,
            context,
            timestamp,
            index_name(&symbol).to_owned(),
        );
        let mut properties = shared_correlation_properties(context);
        let sma20 = sma(&rows, 20);
        let sma50 = sma(&rows, 50);
        let rolling20_high = rows
            .iter()
            .rev()
            .take(20)
            .filter_map(|row| row.high.or(Some(row.close)))
            .fold(None::<f64>, |best, value| {
                Some(best.map_or(value, |best| best.max(value)))
            });
        let rolling20_low = rows
            .iter()
            .rev()
            .take(20)
            .filter_map(|row| row.low.or(Some(row.close)))
            .fold(None::<f64>, |best, value| {
                Some(best.map_or(value, |best| best.min(value)))
            });
        let one_year_percentile = percentile(&rows, latest.close);
        let state = regime(&symbol, latest.close);
        properties.insert("symbol".into(), json!(symbol));
        properties.insert("indexName".into(), json!(index_name(&symbol)));
        properties.insert(
            "newsCategory".into(),
            json!("options-volatility-term-structure"),
        );
        properties.insert(
            "closeDate".into(),
            json!(latest.date.format("%Y-%m-%d").to_string()),
        );
        properties.insert("close".into(), json!(latest.close));
        properties.insert("open".into(), json!(latest.open));
        properties.insert("high".into(), json!(latest.high));
        properties.insert("low".into(), json!(latest.low));
        properties.insert(
            "change1dPct".into(),
            json!(pct_change(&rows, 1).map(round2)),
        );
        properties.insert(
            "momentum5dPct".into(),
            json!(pct_change(&rows, 5).map(round2)),
        );
        properties.insert(
            "momentum20dPct".into(),
            json!(pct_change(&rows, 20).map(round2)),
        );
        properties.insert("sma20".into(), json!(sma20.map(round2)));
        properties.insert("sma50".into(), json!(sma50.map(round2)));
        properties.insert(
            "oneYearClosePercentile".into(),
            json!(one_year_percentile.map(round2)),
        );
        properties.insert("volatilityRegime".into(), json!(state));
        properties.insert("termStructureState".into(), json!(term_state));
        properties.insert("vix3mMinusVix9d".into(), json!(term_spread.map(round2)));
        let mut key_levels = vec![
            json!({"type":"close","label":"Official index close","value":round2(latest.close)}),
        ];
        if let Some(value) = latest.high {
            key_levels
                .push(json!({"type":"daily-high","label":"Daily high","value":round2(value)}));
        }
        if let Some(value) = latest.low {
            key_levels.push(json!({"type":"daily-low","label":"Daily low","value":round2(value)}));
        }
        if let Some(value) = sma20 {
            key_levels.push(
                json!({"type":"sma20","label":"20-day moving average","value":round2(value)}),
            );
        }
        if let Some(value) = sma50 {
            key_levels.push(
                json!({"type":"sma50","label":"50-day moving average","value":round2(value)}),
            );
        }
        if let Some(value) = rolling20_high {
            key_levels.push(json!({"type":"rolling20-high","label":"20-day rolling high/resistance","value":round2(value)}));
        }
        if let Some(value) = rolling20_low {
            key_levels.push(json!({"type":"rolling20-low","label":"20-day rolling low/support","value":round2(value)}));
        }
        if let Some(value) = term_spread {
            key_levels.push(
                json!({"type":"vol-term-spread","label":"VIX3M minus VIX9D","value":round2(value)}),
            );
        }
        properties.insert("keyLevels".into(), json!(key_levels));
        properties.insert("marketStructureAnalysis".into(), json!({
            "alias":"MSA",
            "scope":"Cboe equity-options volatility indices",
            "volatilityRegime":state,
            "termStructureState":term_state,
            "trendState":if sma20.is_some_and(|short| sma50.is_some_and(|long| short > long)) {"volatility-uptrend"} else if sma20.is_some_and(|short| sma50.is_some_and(|long| short < long)) {"volatility-downtrend"} else {"undefined-trend"},
            "supportLevel":rolling20_low.map(round2),
            "resistanceLevel":rolling20_high.map(round2),
            "interpretation":"Cboe volatility indices are options-implied risk regime inputs. Short-term volatility above longer-term volatility indicates backwardation/stress; VVIX and SKEW expose demand for volatility itself and tail-risk protection."
        }));
        properties.insert("timestampMeaning".into(), json!("Official index close timestamp at 4pm US Eastern on closeDate; values are end-of-day index history, not real-time quotes."));
        properties.insert("locationName".into(), json!("Cboe Chicago options market"));
        properties.insert("locationType".into(), json!("market-infrastructure"));
        properties.insert("isEventLocation".into(), json!(false));
        if let Some(keys) = properties
            .get("correlationKeys")
            .and_then(Value::as_array)
            .cloned()
        {
            let mut keys = keys;
            keys.push(json!("volatility:cboe"));
            keys.push(json!(format!("volatility:{}", symbol.to_ascii_lowercase())));
            keys.push(json!("asset-class:equity-options"));
            match symbol.as_str() {
                "VIX" | "VIX9D" | "VIX3M" | "VVIX" | "SKEW" => {
                    keys.push(json!("underlying:spx"));
                    keys.push(json!("ticker:spy"));
                }
                "VXN" => {
                    keys.push(json!("underlying:ndx"));
                    keys.push(json!("ticker:qqq"));
                }
                "VXD" => {
                    keys.push(json!("underlying:dji"));
                    keys.push(json!("ticker:dia"));
                }
                _ => {}
            }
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
            latitude: 41.876,
            longitude: -87.632,
            anchor_label: "Cboe Chicago".into(),
            theme: "options-volatility".into(),
            asset_class: "equity-options".into(),
            keywords: vec!["volatility".into()],
            related_layers: vec![],
        }
    }

    #[test]
    fn parses_cboe_volatility_indices() {
        let mut vix_rows = String::from("DATE,OPEN,HIGH,LOW,CLOSE\n");
        for day in 1..=60 {
            vix_rows.push_str(&format!(
                "10/{day}/2026,20,21,19,{}\n",
                20.0 + day as f64 / 10.0
            ));
        }
        vix_rows.push_str("11/27/2026,24.89,27.52,23.81,23.81\n");
        let payload = json!({"files":{
            "VIX":vix_rows,
            "VIX9D":"DATE,OPEN,HIGH,LOW,CLOSE\n11/27/2026,27.32,29.18,24.07,24.10\n",
            "VIX3M":"DATE,OPEN,HIGH,LOW,CLOSE\n11/27/2026,25.18,26.05,23.78,23.82\n",
            "SKEW":"DATE,SKEW\n11/27/2026,145.90\n"
        }});
        let entities =
            parse_cboe_volatility(&payload, "earth.cboe-volatility-term-structure", &context());
        assert_eq!(entities.len(), 4);
        let vix = entities
            .iter()
            .find(|entity| entity.properties["symbol"] == "VIX")
            .unwrap();
        assert_eq!(
            vix.properties["volatilityRegime"],
            json!("elevated-volatility")
        );
        assert_eq!(
            vix.properties["termStructureState"],
            json!("volatility-backwardation")
        );
        assert!(vix.properties["keyLevels"].as_array().unwrap().len() >= 5);
        assert!(vix.properties["correlationKeys"]
            .as_array()
            .unwrap()
            .contains(&json!("ticker:spy")));
        let skew = entities
            .iter()
            .find(|entity| entity.properties["symbol"] == "SKEW")
            .unwrap();
        assert_eq!(
            skew.properties["volatilityRegime"],
            json!("high-tail-risk-pricing")
        );
    }
}
