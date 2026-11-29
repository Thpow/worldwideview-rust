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
    let rate = num(row.get("meta_fundingRate")).or_else(|| num(row.get("fundingRate")))?;
    let cycle_hours = num(row.get("meta_collectCycle")).unwrap_or(8.0).max(1.0);
    Some(rate * 8.0 / cycle_hours)
}
fn is_non_crypto_mexc(row: &Value) -> bool {
    if num(row.get("meta_type")).unwrap_or(1.0) == 2.0 {
        return true;
    }
    row.get("meta_conceptPlate")
        .and_then(Value::as_array)
        .map(|plates| {
            plates.iter().filter_map(Value::as_str).any(|plate| {
                let plate = plate.to_ascii_lowercase();
                plate.contains("stock")
                    || plate.contains("tradfi")
                    || plate.contains("metal")
                    || plate.contains("commodities")
                    || plate.contains("etf")
            })
        })
        .unwrap_or(false)
}
fn props(context: &SourceContext) -> serde_json::Map<String, Value> {
    let mut p = shared_correlation_properties(context);
    p.insert(
        "newsCategory".into(),
        json!("crypto-derivatives-positioning"),
    );
    p.insert("locationType".into(), json!("crypto-derivatives-exchange"));
    p.insert("isEventLocation".into(), json!(false));
    p.insert("market".into(), json!("MEXC USDT perpetual futures"));
    p.insert("dataCredit".into(), json!("Data: MEXC public market data"));
    p
}
/// Parse MEXC perpetual futures tickers into funding, basis, open-interest, and liquidity positioning.
pub fn parse_mexc_futures_positioning(
    payload: &Value,
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
) -> Vec<GeoEntity> {
    if limit == 0 {
        return vec![];
    };
    let ticker_payload = payload.get("tickerPayload").unwrap_or(payload);
    let contract_meta = payload
        .get("contractPayload")
        .and_then(|wrapper| wrapper.get("data"))
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let funding_rows = payload
        .get("fundingPayload")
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
        .filter_map(|mut row| {
            let symbol = row.get("symbol").and_then(Value::as_str)?.to_owned();
            if let Some(meta) = contract_meta
                .iter()
                .find(|meta| meta.get("symbol").and_then(Value::as_str) == Some(symbol.as_str()))
            {
                if let (Some(object), Some(meta)) = (row.as_object_mut(), meta.as_object()) {
                    for key in [
                        "contractSize",
                        "state",
                        "apiAllowed",
                        "isHidden",
                        "preMarket",
                        "type",
                        "typeLabel",
                        "conceptPlate",
                    ] {
                        if let Some(value) = meta.get(key) {
                            object.insert(format!("meta_{key}"), value.clone());
                        }
                    }
                }
            }
            if let Some(funding) = funding_rows.iter().find(|funding| {
                funding.get("symbol").and_then(Value::as_str) == Some(symbol.as_str())
            }) {
                if let (Some(object), Some(funding)) = (row.as_object_mut(), funding.as_object()) {
                    for key in ["fundingRate", "collectCycle", "nextSettleTime", "timestamp"] {
                        if let Some(value) = funding.get(key) {
                            object.insert(format!("meta_{key}"), value.clone());
                        }
                    }
                }
            }
            if !symbol.ends_with("_USDT") || is_non_crypto_mexc(&row) {
                return None;
            };
            if num(row.get("meta_state")).unwrap_or(0.0) != 0.0
                || row.get("meta_apiAllowed").and_then(Value::as_bool) == Some(false)
                || row.get("meta_isHidden").and_then(Value::as_bool) == Some(true)
            {
                return None;
            }
            let base = symbol.strip_suffix("_USDT")?.replace('_', "");
            let last = num(row.get("lastPrice"))?;
            let volume_contracts = num(row.get("volume24")).unwrap_or(0.);
            let volume_usd = num(row.get("amount24")).unwrap_or(0.);
            let hold_contracts = num(row.get("holdVol")).unwrap_or(0.);
            let contract_size = num(row.get("meta_contractSize"));
            let contract_value =
                contract_size
                    .map(|size| size * last)
                    .or(if volume_contracts > 0. {
                        Some(volume_usd / volume_contracts)
                    } else {
                        None
                    });
            let Some(contract_value) = contract_value else {
                return None;
            };
            let oi_usd = hold_contracts * contract_value;
            if last <= 0. || volume_usd <= 0. || hold_contracts <= 0. || oi_usd <= 0. {
                return None;
            }
            let ts = num(row.get("timestamp"))
                .and_then(|v| chrono::DateTime::from_timestamp_millis(v as i64))
                .unwrap_or_else(Utc::now);
            Some((
                symbol,
                base,
                last,
                volume_contracts,
                volume_usd,
                hold_contracts,
                oi_usd,
                ts,
                row,
            ))
        })
        .collect::<Vec<_>>();
    rows.sort_by(|a, b| b.4.total_cmp(&a.4));
    rows.truncate(limit.saturating_sub(1));
    if rows.is_empty() {
        return vec![];
    }
    let total_volume: f64 = rows.iter().map(|r| r.4).sum();
    let total_oi: f64 = rows.iter().map(|r| r.6).sum();
    let weighted = rows
        .iter()
        .map(|r| (normalized_funding_8h(&r.8).unwrap_or(0.) * r.6, r.6))
        .fold((0., 0.), |a, x| (a.0 + x.0, a.1 + x.1));
    let avg_funding = if weighted.1 > 0. {
        weighted.0 / weighted.1
    } else {
        0.
    };
    let concentration = rows.iter().map(|r| r.6 / total_oi).fold(0.0, f64::max);
    let state = if avg_funding >= 0.0005 {
        "crowded-long-funding"
    } else if avg_funding <= -0.0005 {
        "crowded-short-funding"
    } else if concentration >= 0.35 {
        "concentrated-open-interest"
    } else {
        "balanced-futures-positioning"
    };
    let ts = rows.iter().map(|r| r.7).max().unwrap_or_else(Utc::now);
    let mut out = Vec::new();
    let mut aggregate = entity_with_context(
        "mexc-futures-positioning-market".into(),
        plugin_id,
        context,
        ts,
        "MEXC Futures Positioning".into(),
    );
    let mut p = props(context);
    p.insert("trackedMarketCount".into(), json!(rows.len()));
    p.insert("tracked24hVolumeUsd".into(), json!(round2(total_volume)));
    p.insert(
        "trackedEstimatedOpenInterestUsd".into(),
        json!(round2(total_oi)),
    );
    p.insert("openInterestWeightedFundingRate".into(), json!(avg_funding));
    p.insert(
        "openInterestWeightedFundingRatePct".into(),
        json!(avg_funding * 100.),
    );
    p.insert("topMarketOpenInterestShare".into(), json!(concentration));
    p.insert("positioningState".into(), json!(state));
    p.insert("openInterestSemantics".into(),json!("Open interest USD uses held contracts times venue-reported contract size and current price; if contract metadata is unavailable it falls back to the 24h quote-value-per-contract implied by amount24/volume24."));
    p.insert("keyLevels".into(),json!([{"type":"estimated-open-interest","label":"Tracked estimated open interest","value":round2(total_oi),"unit":"USD"},{"type":"volume","label":"Tracked 24h quote volume","value":round2(total_volume),"unit":"USD"},{"type":"weighted-funding","label":"OI-weighted 8h-normalized funding rate","value":avg_funding*100.,"unit":"percent"}]));
    p.insert("marketStructureAnalysis".into(),json!({"alias":"MSA","scope":"MEXC USDT-perpetual positioning across high-turnover markets","trendState":state,"supportLevel":round2(total_volume),"resistanceLevel":round2(total_oi),"openInterestWeightedFundingRatePct":avg_funding*100.,"interpretation":"Positive OI-weighted funding indicates longs paying shorts and crowded long positioning; negative funding indicates shorts paying longs. Confirm with liquidations, basis, spot liquidity, and news before inferring reversal."}));
    p.insert(
        "correlationKeys".into(),
        json!([
            "crypto",
            "funding-rate",
            "open-interest",
            "perpetual-futures",
            "exchange:mexc"
        ]),
    );
    aggregate.properties = p;
    out.push(aggregate);
    for (
        rank,
        (symbol, base, last, volume_contracts, volume_usd, hold_contracts, oi_usd, ts, row),
    ) in rows.into_iter().enumerate()
    {
        let raw_funding = num(row.get("meta_fundingRate")).or_else(|| num(row.get("fundingRate")));
        let funding = normalized_funding_8h(&row);
        let funding_cycle_hours = num(row.get("meta_collectCycle"));
        let index = num(row.get("indexPrice"));
        let fair = num(row.get("fairPrice"));
        let high = num(row.get("high24Price"));
        let low = num(row.get("lower24Price"));
        let bid = num(row.get("bid1"));
        let ask = num(row.get("ask1"));
        let change = num(row.get("riseFallRate")).map(|v| v * 100.);
        let basis_pct = index
            .filter(|v| *v > 0.)
            .map(|v| (fair.unwrap_or(last) / v - 1.) * 100.);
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
            format!("mexc-perp-{}", base.to_ascii_lowercase()),
            plugin_id,
            context,
            ts,
            format!("{base} MEXC Perpetual Positioning"),
        );
        let mut p = props(context);
        for (k, v) in [
            ("symbol", json!(symbol)),
            ("asset", json!(base)),
            ("liquidityRank", json!(rank + 1)),
            ("lastPrice", json!(last)),
            ("indexPrice", json!(index)),
            ("fairPrice", json!(fair)),
            ("basisPct", json!(basis_pct)),
            ("fundingRate", json!(raw_funding)),
            ("fundingRatePct", json!(raw_funding.map(|v| v * 100.))),
            ("fundingCycleHours", json!(funding_cycle_hours)),
            ("normalizedFundingRate8h", json!(funding)),
            (
                "normalizedFundingRate8hPct",
                json!(funding.map(|v| v * 100.)),
            ),
            ("openInterestContracts", json!(hold_contracts)),
            ("estimatedOpenInterestUsd", json!(round2(oi_usd))),
            ("volumeContracts24h", json!(volume_contracts)),
            ("volumeUsd24h", json!(round2(volume_usd))),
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
        p.insert("openInterestSemantics".into(),json!("Held contracts and contract size are venue-reported; USD open interest uses current price and falls back to implied 24h contract value only when metadata is unavailable."));
        p.insert("keyLevels".into(),json!([{"type":"day-low","label":"24h low","value":low,"unit":"USDT"},{"type":"fair-price","label":"Fair price","value":fair,"unit":"USDT"},{"type":"day-high","label":"24h high","value":high,"unit":"USDT"}]));
        p.insert("marketStructureAnalysis".into(),json!({"alias":"MSA","scope":"single-contract MEXC perpetual positioning","trendState":st,"supportLevel":low,"resistanceLevel":high,"midpoint":match(high,low){(Some(h),Some(l))=>Some((h+l)/2.),_=>None},"rangePosition":range_pos,"fundingRatePct":raw_funding.map(|v|v*100.),"fundingCycleHours":funding_cycle_hours,"normalizedFundingRate8hPct":funding.map(|v|v*100.),"basisPct":basis_pct,"estimatedOpenInterestUsd":round2(oi_usd),"interpretation":"Funding, basis, open interest, spread, and range position describe leverage and liquidity pressure; use liquidation and spot-market confirmation before treating crowded positioning as a reversal signal."}));
        p.insert(
            "correlationKeys".into(),
            json!([
                "exchange:mexc",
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
            latitude: -4.619,
            longitude: 55.451,
            anchor_label: "MEXC Seychelles crypto derivatives market".into(),
            theme: "crypto".into(),
            asset_class: "crypto".into(),
            keywords: vec![],
            related_layers: vec![],
        }
    }
    #[test]
    fn parses() {
        let btc_ticker = json!({"symbol":"BTC_USDT","lastPrice":100.0,"bid1":99.0,"ask1":101.0,"volume24":1000.0,"amount24":10000.0,"holdVol":2000.0,"lower24Price":90.0,"high24Price":110.0,"riseFallRate":0.02,"indexPrice":99.0,"fairPrice":100.0,"fundingRate":0.001,"timestamp":1795923464132i64});
        let eth_ticker = json!({"symbol":"ETH_USDT","lastPrice":10.0,"bid1":9.9,"ask1":10.1,"volume24":1000.0,"amount24":5000.0,"holdVol":30000.0,"lower24Price":9.0,"high24Price":11.0,"indexPrice":10.0,"fairPrice":10.0,"timestamp":1795923464132i64});
        let stock_ticker = json!({"symbol":"TESLA_USDT","lastPrice":100.0,"volume24":1000.0,"amount24":100000.0,"holdVol":2000.0,"timestamp":1795923464132i64});
        let p = json!({
            "fundingPayload":{"data":[
                {"symbol":"BTC_USDT","fundingRate":0.001,"collectCycle":4},
                {"symbol":"ETH_USDT","fundingRate":0.0005,"collectCycle":8}
            ]},
            "contractPayload":{"data":[
                {"symbol":"BTC_USDT","contractSize":0.1,"state":0,"apiAllowed":true,"type":1,"conceptPlate":[]},
                {"symbol":"ETH_USDT","contractSize":0.1,"state":0,"apiAllowed":true,"type":1,"conceptPlate":[]},
                {"symbol":"TESLA_USDT","contractSize":1.0,"state":0,"apiAllowed":true,"type":2,"conceptPlate":["mc-trade-zone-Stock"]}
            ]},
            "tickerPayload":{"data":[btc_ticker,eth_ticker,stock_ticker]}
        });
        let e = parse_mexc_futures_positioning(&p, "x", &c(), 4);
        assert_eq!(e.len(), 3);
        assert_eq!(e[1].properties["asset"], json!("BTC"));
        assert_eq!(e[1].properties["estimatedOpenInterestUsd"], json!(20000.0));
        assert_eq!(e[1].properties["normalizedFundingRate8h"], json!(0.002));
        assert_eq!(e[0].properties["trackedMarketCount"], json!(2));
        assert_eq!(e[0].properties["topMarketOpenInterestShare"], json!(0.6));
        assert!(!e
            .iter()
            .any(|entity| entity.properties.get("asset") == Some(&json!("TESLA"))));
    }
}
