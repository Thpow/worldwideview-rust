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
fn normalized_funding_8h(row: &Value) -> Option<f64> {
    let rate = num(row.get("fundingRate"))?;
    let interval_hours = num(row.get("meta_fundInterval")).unwrap_or(8.0).max(1.0);
    Some(rate * 8.0 / interval_hours)
}
fn canonical_asset(base: &str) -> String {
    match base {
        "XBT" => "BTC".into(),
        _ => base.into(),
    }
}
fn props(context: &SourceContext) -> serde_json::Map<String, Value> {
    let mut p = shared_correlation_properties(context);
    p.insert(
        "newsCategory".into(),
        json!("crypto-derivatives-positioning"),
    );
    p.insert("locationType".into(), json!("crypto-derivatives-exchange"));
    p.insert("isEventLocation".into(), json!(false));
    p.insert("market".into(), json!("Bitget USDT perpetual futures"));
    p.insert(
        "dataCredit".into(),
        json!("Data: Bitget public market data"),
    );
    p
}

/// Parse Bitget active perpetual contracts into funding, basis, open-interest, and liquidity positioning.
pub fn parse_bitget_futures_positioning(
    payload: &Value,
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
) -> Vec<GeoEntity> {
    if limit == 0 {
        return vec![];
    }
    let ticker_payload = payload.get("tickerPayload").unwrap_or(payload);
    let contract_meta = payload
        .get("contractPayload")
        .and_then(|wrapper| wrapper.get("data"))
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut rows = ticker_payload
        .get("data")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .filter_map(|row| {
            let mut row = row;
            let symbol = row.get("symbol").and_then(Value::as_str)?.to_owned();
            if let Some(meta) = contract_meta
                .iter()
                .find(|meta| meta.get("symbol").and_then(Value::as_str) == Some(symbol.as_str()))
            {
                if let (Some(object), Some(meta)) = (row.as_object_mut(), meta.as_object()) {
                    for key in [
                        "baseCoin",
                        "fundInterval",
                        "isRwa",
                        "symbolStatus",
                        "symbolType",
                    ] {
                        if let Some(value) = meta.get(key) {
                            object.insert(format!("meta_{key}"), value.clone());
                        }
                    }
                }
            }
            if row.get("meta_symbolStatus").and_then(Value::as_str) != Some("normal")
                || row.get("meta_symbolType").and_then(Value::as_str) != Some("perpetual")
                || row.get("meta_isRwa").and_then(Value::as_str) != Some("NO")
            {
                return None;
            }
            let base = canonical_asset(row.get("meta_baseCoin").and_then(Value::as_str)?);
            let last = num(row.get("lastPr")).or_else(|| num(row.get("markPrice")))?;
            let turnover = num(row.get("usdtVolume"))
                .or_else(|| num(row.get("quoteVolume")))
                .unwrap_or(0.);
            let contracts = num(row.get("holdingAmount")).unwrap_or(0.);
            let oi_usd = contracts * last;
            if last <= 0. || turnover <= 0. || contracts <= 0. || oi_usd <= 0. {
                return None;
            }
            let ts = num(row.get("ts"))
                .and_then(|v| chrono::DateTime::from_timestamp_millis(v as i64))
                .unwrap_or_else(Utc::now);
            Some((symbol, base, last, turnover, contracts, oi_usd, ts, row))
        })
        .collect::<Vec<_>>();
    rows.sort_by(|a, b| b.3.total_cmp(&a.3));
    rows.truncate(limit.saturating_sub(1));
    if rows.is_empty() {
        return vec![];
    }
    let total_volume: f64 = rows.iter().map(|r| r.3).sum();
    let total_oi: f64 = rows.iter().map(|r| r.5).sum();
    let weighted = rows
        .iter()
        .map(|r| (normalized_funding_8h(&r.7).unwrap_or(0.) * r.5, r.5))
        .fold((0., 0.), |a, x| (a.0 + x.0, a.1 + x.1));
    let avg_funding = if weighted.1 > 0. {
        weighted.0 / weighted.1
    } else {
        0.
    };
    let concentration = rows.iter().map(|r| r.5 / total_oi).fold(0.0, f64::max);
    let state = if avg_funding >= 0.0005 {
        "crowded-long-funding"
    } else if avg_funding <= -0.0005 {
        "crowded-short-funding"
    } else if concentration >= 0.35 {
        "concentrated-open-interest"
    } else {
        "balanced-futures-positioning"
    };
    let ts = rows.iter().map(|r| r.6).max().unwrap_or_else(Utc::now);
    let mut out = Vec::new();
    let mut aggregate = entity_with_context(
        "bitget-futures-positioning-market".into(),
        plugin_id,
        context,
        ts,
        "Bitget Futures Positioning".into(),
    );
    let mut p = props(context);
    p.insert("trackedMarketCount".into(), json!(rows.len()));
    p.insert("tracked24hVolumeUsdt".into(), json!(round2(total_volume)));
    p.insert(
        "trackedEstimatedOpenInterestUsdt".into(),
        json!(round2(total_oi)),
    );
    p.insert("openInterestWeightedFundingRate".into(), json!(avg_funding));
    p.insert(
        "openInterestWeightedFundingRatePct".into(),
        json!(avg_funding * 100.),
    );
    p.insert("topMarketOpenInterestShare".into(), json!(concentration));
    p.insert("positioningState".into(), json!(state));
    p.insert("openInterestSemantics".into(),json!("Open interest USDT uses venue-reported holdingAmount base units times current price. Funding is normalized to an eight-hour interval using venue-reported funding intervals."));
    p.insert("keyLevels".into(),json!([{"type":"estimated-open-interest","label":"Tracked estimated open interest","value":round2(total_oi),"unit":"USDT"},{"type":"volume","label":"Tracked 24h quote turnover","value":round2(total_volume),"unit":"USDT"},{"type":"weighted-funding","label":"OI-weighted 8h-normalized funding rate","value":avg_funding*100.,"unit":"percent"}]));
    p.insert("marketStructureAnalysis".into(),json!({"alias":"MSA","scope":"Bitget USDT-perpetual positioning across high-turnover markets","trendState":state,"supportLevel":round2(total_volume),"resistanceLevel":round2(total_oi),"openInterestWeightedFundingRatePct":avg_funding*100.,"interpretation":"Positive OI-weighted funding indicates longs paying shorts and crowded long positioning; negative funding indicates shorts paying longs. Confirm with liquidations, basis, spot liquidity, and news before inferring reversal."}));
    p.insert(
        "correlationKeys".into(),
        json!([
            "crypto",
            "funding-rate",
            "open-interest",
            "perpetual-futures",
            "exchange:bitget"
        ]),
    );
    aggregate.properties = p;
    out.push(aggregate);

    for (rank, (symbol, base, last, turnover, contracts, oi_usd, ts, row)) in
        rows.into_iter().enumerate()
    {
        let raw_funding = num(row.get("fundingRate"));
        let funding = normalized_funding_8h(&row);
        let funding_interval_hours = num(row.get("meta_fundInterval"));
        let high = num(row.get("high24h"));
        let low = num(row.get("low24h"));
        let mark = num(row.get("markPrice"));
        let index = num(row.get("indexPrice"));
        let change = num(row.get("change24h")).map(|v| v * 100.);
        let basis_pct = index
            .filter(|v| *v > 0.)
            .map(|v| (mark.unwrap_or(last) / v - 1.) * 100.);
        let bid = num(row.get("bidPr"));
        let ask = num(row.get("askPr"));
        let spread_pct = match (bid, ask) {
            (Some(b), Some(a)) if b > 0. => Some((a - b) / b * 100.),
            _ => None,
        };
        let range_pos = match (high, low) {
            (Some(h), Some(l)) if h > l => Some((last - l) / (h - l)),
            _ => None,
        };
        let st = if funding.unwrap_or(0.) >= 0.0005 {
            "crowded-long-funding"
        } else if funding.unwrap_or(0.) <= -0.0005 {
            "crowded-short-funding"
        } else if basis_pct.unwrap_or(0.) >= 0.15 {
            "elevated-positive-basis"
        } else if basis_pct.unwrap_or(0.) <= -0.15 {
            "elevated-negative-basis"
        } else {
            "balanced-perpetual-positioning"
        };
        let mut e = entity_with_context(
            format!("bitget-perp-{}", base.to_ascii_lowercase()),
            plugin_id,
            context,
            ts,
            format!("{base} Bitget Perpetual Positioning"),
        );
        let mut p = props(context);
        for (k, v) in [
            ("symbol", json!(symbol)),
            ("asset", json!(base)),
            ("liquidityRank", json!(rank + 1)),
            ("lastPrice", json!(last)),
            ("markPrice", json!(mark)),
            ("indexPrice", json!(index)),
            ("basisPct", json!(basis_pct)),
            ("fundingRate", json!(raw_funding)),
            ("fundingRatePct", json!(raw_funding.map(|v| v * 100.))),
            ("fundingIntervalHours", json!(funding_interval_hours)),
            ("normalizedFundingRate8h", json!(funding)),
            (
                "normalizedFundingRate8hPct",
                json!(funding.map(|v| v * 100.)),
            ),
            ("openInterestBaseUnits", json!(contracts)),
            ("estimatedOpenInterestUsdt", json!(round2(oi_usd))),
            ("volumeUsdt24h", json!(round2(turnover))),
            ("change24hPct", json!(change)),
            ("high24h", json!(high)),
            ("low24h", json!(low)),
            ("bid", json!(bid)),
            ("ask", json!(ask)),
            ("spreadPct", json!(spread_pct)),
            ("rangePosition", json!(range_pos)),
            ("positioningState", json!(st)),
            ("priceUnit", json!("USDT")),
        ] {
            p.insert(k.into(), v);
        }
        p.insert("openInterestSemantics".into(),json!("Open interest USDT uses venue-reported holdingAmount base units times current price; usdtVolume is venue-reported USDT quote turnover."));
        p.insert("keyLevels".into(),json!([{"type":"day-low","label":"24h low","value":low,"unit":"USDTT"},{"type":"index-price","label":"Index price","value":index,"unit":"USDTT"},{"type":"day-high","label":"24h high","value":high,"unit":"USDTT"}]));
        p.insert("marketStructureAnalysis".into(),json!({"alias":"MSA","scope":"single-contract Bitget perpetual positioning","trendState":st,"supportLevel":low,"resistanceLevel":high,"midpoint":match(high,low){(Some(h),Some(l))=>Some((h+l)/2.),_=>None},"rangePosition":range_pos,"fundingRatePct":raw_funding.map(|v|v*100.),"normalizedFundingRate8hPct":funding.map(|v|v*100.),"basisPct":basis_pct,"estimatedOpenInterestUsdt":round2(oi_usd),"interpretation":"Funding, basis, open interest, and range position describe leverage and liquidity pressure; use liquidation and spot-market confirmation before treating crowded positioning as a reversal signal."}));
        p.insert(
            "correlationKeys".into(),
            json!([
                "exchange:bitget",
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
            latitude: -4.679,
            longitude: 55.492,
            anchor_label: "Bitget Seychelles crypto derivatives market".into(),
            theme: "crypto".into(),
            asset_class: "crypto".into(),
            keywords: vec![],
            related_layers: vec![],
        }
    }
    #[test]
    fn parses() {
        let p = json!({
            "contractPayload":{"data":[
                {"symbol":"BTCUSDT","baseCoin":"BTC","fundInterval":"4","isRwa":"NO","symbolStatus":"normal","symbolType":"perpetual"},
                {"symbol":"ETHUSDT","baseCoin":"ETH","fundInterval":"8","isRwa":"NO","symbolStatus":"normal","symbolType":"perpetual"},
                {"symbol":"TSLAUSDT","baseCoin":"TSLA","fundInterval":"8","isRwa":"YES","symbolStatus":"normal","symbolType":"perpetual"}
            ]},
            "tickerPayload":{"data":[
                {"symbol":"BTCUSDT","lastPr":"100.0","markPrice":"100.0","indexPrice":"99.0","high24h":"110.0","low24h":"90.0","usdtVolume":"10000.0","holdingAmount":"2000","fundingRate":"0.001","ts":"1795923464132"},
                {"symbol":"ETHUSDT","lastPr":"10.0","markPrice":"10.0","indexPrice":"10.0","high24h":"11.0","low24h":"9.0","usdtVolume":"5000.0","holdingAmount":"30000","fundingRate":"0.0005","ts":"1795923464132"},
                {"symbol":"TSLAUSDT","lastPr":"100.0","markPrice":"100.0","indexPrice":"100.0","high24h":"110.0","low24h":"90.0","usdtVolume":"100000.0","holdingAmount":"2000","fundingRate":"0.001","ts":"1795923464132"}
            ]}
        });
        let e = parse_bitget_futures_positioning(&p, "x", &c(), 4);
        assert_eq!(e.len(), 3);
        assert_eq!(e[1].properties["asset"], json!("BTC"));
        assert_eq!(
            e[1].properties["estimatedOpenInterestUsdt"],
            json!(200000.0)
        );
        assert_eq!(e[1].properties["normalizedFundingRate8h"], json!(0.002));
        assert_eq!(e[0].properties["trackedMarketCount"], json!(2));
        assert_eq!(e[0].properties["topMarketOpenInterestShare"], json!(0.6));
        assert!(!e
            .iter()
            .any(|entity| entity.properties.get("asset") == Some(&json!("TSLA"))));
    }
}
