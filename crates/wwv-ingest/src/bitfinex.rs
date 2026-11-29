use crate::yahoo::{entity_with_context, shared_correlation_properties, SourceContext};
use chrono::Utc;
use serde_json::{json, Value};
use wwv_core::GeoEntity;
fn num(v: Option<&Value>) -> Option<f64> {
    v.and_then(Value::as_f64)
}
fn canonical_bitfinex_asset(base: String) -> String {
    match base.as_str() {
        "UST" => "USDT".to_owned(),
        "UDC" => "USDC".to_owned(),
        "ALG" => "ALGO".to_owned(),
        _ => base,
    }
}
fn round2(v: f64) -> f64 {
    (v * 100.).round() / 100.
}
fn props(context: &SourceContext) -> serde_json::Map<String, Value> {
    let mut p = shared_correlation_properties(context);
    p.insert("newsCategory".into(), json!("crypto-spot-liquidity"));
    p.insert("locationType".into(), json!("crypto-exchange-market"));
    p.insert("isEventLocation".into(), json!(false));
    p.insert("market".into(), json!("Bitfinex spot exchange"));
    p.insert(
        "dataCredit".into(),
        json!("Data: Bitfinex public market data"),
    );
    p
}
/// Parse Bitfinex trading tickers (`tICKER` arrays) into cross-exchange spot-liquidity entities.
pub fn parse_bitfinex_spot_liquidity(
    payload: &Value,
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
) -> Vec<GeoEntity> {
    if limit == 0 {
        return vec![];
    };
    let timestamp = Utc::now();
    let mut rows = payload
        .as_array()
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .filter_map(|row| {
            let a = row.as_array()?;
            if a.len() < 11 {
                return None;
            };
            let symbol = a[0].as_str()?;
            if !symbol.starts_with('t') || !symbol.ends_with("USD") {
                return None;
            }
            let body = &symbol[1..];
            let (base, quote) = if let Some((base, quote)) = body.split_once(':') {
                (base.to_owned(), quote)
            } else if body.len() > 3 {
                (body[..body.len() - 3].to_owned(), &body[body.len() - 3..])
            } else {
                return None;
            };
            if quote != "USD" {
                return None;
            }
            let base = canonical_bitfinex_asset(base);
            if matches!(
                base.as_str(),
                "EUR" | "GBP" | "JPY" | "USD" | "USDC" | "USDT" | "DAI" | "EURC" | "PYUSD"
            ) {
                return None;
            }
            let bid = num(a.get(1));
            let ask = num(a.get(3));
            let change_pct = num(a.get(6)).map(|v| v * 100.);
            let last = num(a.get(7))?;
            let volume_base = num(a.get(8)).unwrap_or(0.);
            let high = num(a.get(9));
            let low = num(a.get(10));
            let volume_usd = volume_base
                * match (high, low) {
                    (Some(h), Some(l)) => (h + l) / 2.,
                    _ => last,
                };
            if last <= 0. || volume_usd <= 0. {
                return None;
            };
            Some((
                symbol.to_owned(),
                base,
                last,
                volume_base,
                volume_usd,
                bid,
                ask,
                change_pct,
                high,
                low,
            ))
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
    let mut out = Vec::new();
    let mut aggregate = entity_with_context(
        "bitfinex-spot-liquidity-market".into(),
        plugin_id,
        context,
        timestamp,
        "Bitfinex Spot Liquidity".into(),
    );
    let mut p = props(context);
    p.insert("trackedMarketCount".into(), json!(rows.len()));
    p.insert("tracked24hVolumeUsd".into(), json!(round2(total)));
    p.insert("median24hVolumeUsd".into(), json!(round2(median)));
    p.insert("topMarketLiquidityShare".into(), json!(concentration));
    p.insert("liquidityState".into(), json!(state));
    p.insert("volumeSemantics".into(),json!("24h USD turnover is estimated from base volume multiplied by the current-day midpoint because Bitfinex tickers do not provide quote-volume or VWAP."));
    p.insert("keyLevels".into(),json!([{"type":"total-volume","label":"Tracked estimated 24h USD turnover","value":round2(total),"unit":"USD"},{"type":"median-volume","label":"Median tracked-market estimated 24h turnover","value":round2(median),"unit":"USD"},{"type":"top-share","label":"Largest market liquidity share","value":concentration*100.,"unit":"percent"}]));
    p.insert("marketStructureAnalysis".into(),json!({"alias":"MSA","scope":"Bitfinex spot-market turnover concentration","trendState":state,"supportLevel":round2(median),"resistanceLevel":round2(total),"interpretation":"Turnover concentration indicates whether venue liquidity is broad or dominated by majors; compare with Coinbase, Bitstamp, Kraken, and OKX before inferring market-wide liquidity."}));
    p.insert(
        "correlationKeys".into(),
        json!([
            "crypto",
            "spot-liquidity",
            "market-microstructure",
            "exchange:bitfinex"
        ]),
    );
    aggregate.properties = p;
    out.push(aggregate);
    for (rank, (symbol, base, last, volume_base, volume_usd, bid, ask, change_pct, high, low)) in
        rows.into_iter().enumerate()
    {
        let spread_pct = match (bid, ask) {
            (Some(b), Some(a)) if b > 0. => Some((a - b) / b * 100.),
            _ => None,
        };
        let range_pos = match (high, low) {
            (Some(h), Some(l)) if h > l => Some((last - l) / (h - l)),
            _ => None,
        };
        let midpoint = match (high, low) {
            (Some(h), Some(l)) => Some((h + l) / 2.),
            _ => None,
        };
        let st = if change_pct.unwrap_or(0.) >= 5. {
            "strong-spot-advance"
        } else if change_pct.unwrap_or(0.) <= -5. {
            "sharp-spot-selloff"
        } else if range_pos.unwrap_or(0.5) >= 0.8 {
            "high-range-close"
        } else if range_pos.unwrap_or(0.5) <= 0.2 {
            "low-range-close"
        } else {
            "mid-range-spot-trade"
        };
        let mut e = entity_with_context(
            format!("bitfinex-spot-{}", base.to_ascii_lowercase()),
            plugin_id,
            context,
            timestamp,
            format!("{base} Bitfinex Spot Liquidity"),
        );
        let mut p = props(context);
        for (k, v) in [
            ("symbol", json!(symbol)),
            ("asset", json!(base)),
            ("liquidityRank", json!(rank + 1)),
            ("lastPrice", json!(last)),
            ("high24h", json!(high)),
            ("low24h", json!(low)),
            ("bid", json!(bid)),
            ("ask", json!(ask)),
            ("volumeBase24h", json!(volume_base)),
            ("volumeUsd24h", json!(round2(volume_usd))),
            ("change24hPct", json!(change_pct)),
            ("spreadPct", json!(spread_pct)),
            ("rangePosition", json!(range_pos)),
            ("liquidityState", json!(st)),
            ("priceUnit", json!("USD")),
        ] {
            p.insert(k.into(), v);
        }
        p.insert("volumeSemantics".into(),json!("Estimated from base volume times current-day midpoint, not venue-reported quote turnover."));
        p.insert("keyLevels".into(),json!([{"type":"day-low","label":"24h low","value":low,"unit":"USD"},{"type":"midpoint","label":"24h midpoint","value":midpoint,"unit":"USD"},{"type":"day-high","label":"24h high","value":high,"unit":"USD"}]));
        p.insert("marketStructureAnalysis".into(),json!({"alias":"MSA","scope":"24h Bitfinex spot range, spread, and estimated turnover","trendState":st,"supportLevel":low,"resistanceLevel":high,"midpoint":midpoint,"rangePosition":range_pos,"change24hPct":change_pct,"spreadPct":spread_pct,"interpretation":"Combines spot range position, estimated turnover, and top-of-book spread for venue microstructure context; spreads can widen rapidly in stress and are not total executable depth."}));
        p.insert(
            "correlationKeys".into(),
            json!([
                "exchange:bitfinex",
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
            latitude: 22.319,
            longitude: 114.169,
            anchor_label: "Bitfinex Hong Kong crypto market".into(),
            theme: "crypto".into(),
            asset_class: "crypto".into(),
            keywords: vec![],
            related_layers: vec![],
        }
    }
    #[test]
    fn parses() {
        let p = json!([
            ["tBTCUSD", 99., 1., 101., 1., 2., 0.02, 100., 1000., 110., 90.],
            ["tEURUSD", 1., 1., 1., 1., 0., 0., 1., 999., 1., 1.]
        ]);
        let e = parse_bitfinex_spot_liquidity(&p, "x", &c(), 2);
        assert_eq!(e.len(), 2);
        assert_eq!(e[1].properties["asset"], json!("BTC"));
        assert_eq!(e[1].properties["volumeUsd24h"], json!(100000.0));
    }
}
