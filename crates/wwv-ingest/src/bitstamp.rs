use crate::yahoo::{entity_with_context, shared_correlation_properties, SourceContext};
use chrono::Utc;
use serde_json::{json, Value};
use wwv_core::GeoEntity;
fn num(v: Option<&Value>) -> Option<f64> {
    v.and_then(|x| x.as_f64().or_else(|| x.as_str()?.parse().ok()))
}
fn round2(v: f64) -> f64 {
    (v * 100.).round() / 100.
}
fn props(context: &SourceContext) -> serde_json::Map<String, Value> {
    let mut p = shared_correlation_properties(context);
    p.insert("newsCategory".into(), json!("crypto-spot-liquidity"));
    p.insert("locationType".into(), json!("crypto-exchange-market"));
    p.insert("isEventLocation".into(), json!(false));
    p.insert("market".into(), json!("Bitstamp spot exchange"));
    p.insert(
        "dataCredit".into(),
        json!("Data: Bitstamp public market data"),
    );
    p
}
/// Parse Bitstamp's all-market spot ticker list into cross-exchange liquidity entities.
pub fn parse_bitstamp_spot_liquidity(
    payload: &Value,
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
) -> Vec<GeoEntity> {
    if limit == 0 {
        return vec![];
    };
    let mut rows = payload
        .as_array()
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .filter_map(|row| {
            if row.get("market_type").and_then(Value::as_str) != Some("SPOT") {
                return None;
            }
            let pair = row.get("pair").and_then(Value::as_str)?.to_owned();
            if !pair.ends_with("/USD") {
                return None;
            }
            let base = pair.split('/').next()?.to_owned();
            if matches!(
                base.as_str(),
                "EUR" | "GBP" | "USD" | "USDC" | "USDT" | "DAI"
            ) {
                return None;
            }
            let last = num(row.get("last"))?;
            let volume_base = num(row.get("volume")).unwrap_or(0.);
            let volume_usd = volume_base * num(row.get("vwap")).unwrap_or(last);
            if last <= 0. || volume_usd <= 0. {
                return None;
            }
            let ts = num(row.get("timestamp"))
                .and_then(|v| chrono::DateTime::from_timestamp(v as i64, 0))
                .unwrap_or_else(Utc::now);
            Some((pair, base, last, volume_base, volume_usd, ts, row))
        })
        .collect::<Vec<_>>();
    rows.sort_by(|a, b| b.4.total_cmp(&a.4));
    rows.truncate(limit.saturating_sub(1));
    if rows.is_empty() {
        return vec![];
    }
    let total: f64 = rows.iter().map(|r| r.4).sum();
    let median = rows.get(rows.len() / 2).map(|r| r.4).unwrap_or(0.);
    let concentration = rows.first().map(|r| r.4 / total).unwrap_or(0.);
    let state = if concentration >= 0.5 {
        "highly-concentrated-spot-liquidity"
    } else if concentration >= 0.3 {
        "concentrated-spot-liquidity"
    } else {
        "broad-spot-liquidity"
    };
    let ts = rows.iter().map(|r| r.5).max().unwrap_or_else(Utc::now);
    let mut out = Vec::new();
    let mut aggregate = entity_with_context(
        "bitstamp-spot-liquidity-market".into(),
        plugin_id,
        context,
        ts,
        "Bitstamp Spot Liquidity".into(),
    );
    let mut p = props(context);
    p.insert("trackedMarketCount".into(), json!(rows.len()));
    p.insert("tracked24hVolumeUsd".into(), json!(round2(total)));
    p.insert("median24hVolumeUsd".into(), json!(round2(median)));
    p.insert("topMarketLiquidityShare".into(), json!(concentration));
    p.insert("liquidityState".into(), json!(state));
    p.insert("keyLevels".into(),json!([{"type":"total-volume","label":"Tracked 24h USD turnover","value":round2(total),"unit":"USD"},{"type":"median-volume","label":"Median tracked-market 24h turnover","value":round2(median),"unit":"USD"},{"type":"top-share","label":"Largest market liquidity share","value":concentration*100.,"unit":"percent"}]));
    p.insert("marketStructureAnalysis".into(),json!({"alias":"MSA","scope":"Bitstamp spot-market turnover concentration","trendState":state,"supportLevel":round2(median),"resistanceLevel":round2(total),"interpretation":"Turnover concentration indicates whether venue liquidity is broad or dominated by majors; compare with Coinbase/Kraken/OKX before inferring market-wide liquidity."}));
    p.insert(
        "correlationKeys".into(),
        json!([
            "crypto",
            "spot-liquidity",
            "market-microstructure",
            "exchange:bitstamp"
        ]),
    );
    aggregate.properties = p;
    out.push(aggregate);
    for (rank, (pair, base, last, volume_base, volume_usd, ts, row)) in rows.into_iter().enumerate()
    {
        let open = num(row.get("open_24")).or_else(|| num(row.get("open")));
        let high = num(row.get("high"));
        let low = num(row.get("low"));
        let bid = num(row.get("bid"));
        let ask = num(row.get("ask"));
        let vwap = num(row.get("vwap"));
        let change = num(row.get("percent_change_24"));
        let spread_pct = match (bid, ask) {
            (Some(b), Some(a)) if b > 0. => Some((a - b) / b * 100.),
            _ => None,
        };
        let range_pos = match (high, low) {
            (Some(h), Some(l)) if h > l => Some((last - l) / (h - l)),
            _ => None,
        };
        let st = if change.unwrap_or(0.) >= 5. {
            "strong-spot-advance"
        } else if change.unwrap_or(0.) <= -5. {
            "sharp-spot-selloff"
        } else if range_pos.unwrap_or(0.5) >= 0.8 {
            "high-range-close"
        } else if range_pos.unwrap_or(0.5) <= 0.2 {
            "low-range-close"
        } else {
            "mid-range-spot-trade"
        };
        let mut e = entity_with_context(
            format!("bitstamp-spot-{}", base.to_ascii_lowercase()),
            plugin_id,
            context,
            ts,
            format!("{base} Bitstamp Spot Liquidity"),
        );
        let mut p = props(context);
        for (k, v) in [
            ("pair", json!(pair)),
            ("asset", json!(base)),
            ("liquidityRank", json!(rank + 1)),
            ("lastPrice", json!(last)),
            ("open24h", json!(open)),
            ("high24h", json!(high)),
            ("low24h", json!(low)),
            ("bid", json!(bid)),
            ("ask", json!(ask)),
            ("vwap24h", json!(vwap)),
            ("volumeBase24h", json!(volume_base)),
            ("volumeUsd24h", json!(round2(volume_usd))),
            ("change24hPct", json!(change)),
            ("spreadPct", json!(spread_pct)),
            ("rangePosition", json!(range_pos)),
            ("liquidityState", json!(st)),
        ] {
            p.insert(k.into(), v);
        }
        p.insert("keyLevels".into(),json!([{"type":"day-low","label":"24h low","value":low,"unit":"USD"},{"type":"vwap","label":"24h VWAP","value":vwap,"unit":"USD"},{"type":"day-high","label":"24h high","value":high,"unit":"USD"}]));
        p.insert("marketStructureAnalysis".into(),json!({"alias":"MSA","scope":"24h Bitstamp spot range, spread, and turnover","trendState":st,"supportLevel":low,"resistanceLevel":high,"midpoint":match(high,low){(Some(h),Some(l))=>Some((h+l)/2.),_=>None},"rangePosition":range_pos,"change24hPct":change,"spreadPct":spread_pct,"interpretation":"Combines spot range position, turnover, and top-of-book spread for venue microstructure context; spreads can widen rapidly in stress and are not total executable depth."}));
        p.insert(
            "correlationKeys".into(),
            json!([
                "crypto",
                "spot-liquidity",
                "market-microstructure",
                "exchange:bitstamp",
                format!("asset:{}", base.to_ascii_lowercase()),
                format!("ticker:{}", base.to_ascii_lowercase())
            ]),
        );
        e.properties = p;
        out.push(e)
    }
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    fn c() -> SourceContext {
        SourceContext {
            latitude: 46.056,
            longitude: 14.505,
            anchor_label: "Bitstamp Luxembourg/Ljubljana crypto market".into(),
            theme: "crypto".into(),
            asset_class: "crypto".into(),
            keywords: vec![],
            related_layers: vec![],
        }
    }
    #[test]
    fn parses() {
        let p = json!([{"timestamp":"1795921274","open":"100","open_24":"98","high":"110","low":"90","last":"105","volume":"1000","vwap":"102","bid":"104","ask":"105","percent_change_24":"7","market_type":"SPOT","pair":"BTC/USD"},{"pair":"EUR/USD","market_type":"SPOT","last":"1","volume":"9"}]);
        let e = parse_bitstamp_spot_liquidity(&p, "x", &c(), 2);
        assert_eq!(e.len(), 2);
        assert_eq!(e[1].properties["asset"], json!("BTC"));
        assert_eq!(e[1].properties["volumeUsd24h"], json!(102000.0));
    }
}
