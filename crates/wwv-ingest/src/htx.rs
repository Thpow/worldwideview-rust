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
    let rate = num(row.get("meta_funding_rate"))?;
    let interval_hours = num(row.get("meta_settlement_period"))
        .unwrap_or(8.0)
        .max(1.0);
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
    p.insert("market".into(), json!("HTX USDT perpetual futures"));
    p.insert("dataCredit".into(), json!("Data: HTX public market data"));
    p
}

/// Parse HTX active perpetual swaps into funding, open-interest, turnover, spread, and liquidity positioning.
pub fn parse_htx_futures_positioning(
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
    let oi_rows = payload
        .get("openInterestPayload")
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
        .get("ticks")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .filter_map(|row| {
            let mut row = row;
            let symbol = row.get("contract_code").and_then(Value::as_str)?.to_owned();
            if let Some(meta) = contract_meta.iter().find(|meta| {
                meta.get("contract_code").and_then(Value::as_str) == Some(symbol.as_str())
            }) {
                if let (Some(object), Some(meta)) = (row.as_object_mut(), meta.as_object()) {
                    for key in [
                        "symbol",
                        "contract_size",
                        "settlement_period",
                        "contract_status",
                        "contract_type",
                        "business_type",
                        "trade_partition",
                        "tradfi_labels",
                        "labels",
                    ] {
                        if let Some(value) = meta.get(key) {
                            object.insert(format!("meta_{key}"), value.clone());
                        }
                    }
                }
            }
            if let Some(oi) = oi_rows
                .iter()
                .find(|oi| oi.get("contract_code").and_then(Value::as_str) == Some(symbol.as_str()))
            {
                if let (Some(object), Some(oi)) = (row.as_object_mut(), oi.as_object()) {
                    for key in ["volume", "amount", "value"] {
                        if let Some(value) = oi.get(key) {
                            object.insert(format!("meta_oi_{key}"), value.clone());
                        }
                    }
                }
            }
            if let Some(funding) = funding_rows.iter().find(|funding| {
                funding.get("contract_code").and_then(Value::as_str) == Some(symbol.as_str())
            }) {
                if let (Some(object), Some(funding)) = (row.as_object_mut(), funding.as_object()) {
                    for key in ["funding_rate", "funding_time"] {
                        if let Some(value) = funding.get(key) {
                            object.insert(format!("meta_{key}"), value.clone());
                        }
                    }
                }
            }
            let tradfi = ["meta_tradfi_labels", "meta_labels"].iter().any(|key| {
                row.get(*key)
                    .and_then(Value::as_array)
                    .map(|labels| {
                        labels.iter().filter_map(Value::as_str).any(|label| {
                            matches!(
                                label,
                                "tradfi" | "stock" | "stockindex" | "indices" | "commodities"
                            )
                        })
                    })
                    .unwrap_or(false)
            });
            if row.get("business_type").and_then(Value::as_str) != Some("swap")
                || row.get("meta_contract_type").and_then(Value::as_str) != Some("swap")
                || row.get("trade_partition").and_then(Value::as_str) != Some("USDT")
                || row.get("meta_trade_partition").and_then(Value::as_str) != Some("USDT")
                || num(row.get("meta_contract_status")) != Some(1.0)
                || tradfi
            {
                return None;
            }
            let base = canonical_asset(row.get("meta_symbol").and_then(Value::as_str)?);
            let last = num(row.get("close"))?;
            let turnover = num(row.get("trade_turnover")).unwrap_or(0.);
            let contracts = num(row.get("meta_oi_volume")).unwrap_or(0.);
            let oi_usd = num(row.get("meta_oi_value")).unwrap_or(0.);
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
        "htx-futures-positioning-market".into(),
        plugin_id,
        context,
        ts,
        "HTX Futures Positioning".into(),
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
    p.insert("openInterestSemantics".into(),json!("Open interest USDT is the venue-reported open-interest value. Funding is normalized to an eight-hour interval using venue-reported settlement periods."));
    p.insert("keyLevels".into(),json!([{"type":"estimated-open-interest","label":"Tracked estimated open interest","value":round2(total_oi),"unit":"USDT"},{"type":"volume","label":"Tracked 24h quote turnover","value":round2(total_volume),"unit":"USDT"},{"type":"weighted-funding","label":"OI-weighted 8h-normalized funding rate","value":avg_funding*100.,"unit":"percent"}]));
    p.insert("marketStructureAnalysis".into(),json!({"alias":"MSA","scope":"HTX USDT-perpetual positioning across high-turnover markets","trendState":state,"supportLevel":round2(total_volume),"resistanceLevel":round2(total_oi),"openInterestWeightedFundingRatePct":avg_funding*100.,"interpretation":"Positive OI-weighted funding indicates longs paying shorts and crowded long positioning; negative funding indicates shorts paying longs. Confirm with liquidations, basis, spot liquidity, and news before inferring reversal."}));
    p.insert(
        "correlationKeys".into(),
        json!([
            "crypto",
            "funding-rate",
            "open-interest",
            "perpetual-futures",
            "exchange:htx"
        ]),
    );
    aggregate.properties = p;
    out.push(aggregate);

    for (rank, (symbol, base, last, turnover, contracts, oi_usd, ts, row)) in
        rows.into_iter().enumerate()
    {
        let raw_funding = num(row.get("meta_funding_rate"));
        let funding = normalized_funding_8h(&row);
        let funding_interval_hours = num(row.get("meta_settlement_period"));
        let high = num(row.get("high"));
        let low = num(row.get("low"));
        let mark: Option<f64> = None;
        let index: Option<f64> = None;
        let change = num(row.get("open"))
            .filter(|open| *open > 0.)
            .map(|open| (last / open - 1.) * 100.);
        let basis_pct = index
            .filter(|v| *v > 0.)
            .map(|v| (mark.unwrap_or(last) / v - 1.) * 100.);
        let bid = row
            .get("bid")
            .and_then(Value::as_array)
            .and_then(|v| num(v.first()));
        let ask = row
            .get("ask")
            .and_then(Value::as_array)
            .and_then(|v| num(v.first()));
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
            format!("htx-perp-{}", base.to_ascii_lowercase()),
            plugin_id,
            context,
            ts,
            format!("{base} HTX Perpetual Positioning"),
        );
        let mut p = props(context);
        for (k, v) in [
            ("symbol", json!(symbol)),
            ("asset", json!(base)),
            ("liquidityRank", json!(rank + 1)),
            ("lastPrice", json!(last)),
            ("fundingRate", json!(raw_funding)),
            ("fundingRatePct", json!(raw_funding.map(|v| v * 100.))),
            ("fundingIntervalHours", json!(funding_interval_hours)),
            ("normalizedFundingRate8h", json!(funding)),
            (
                "normalizedFundingRate8hPct",
                json!(funding.map(|v| v * 100.)),
            ),
            ("openInterestContracts", json!(contracts)),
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
        p.insert("openInterestSemantics".into(),json!("Open interest USDT is the venue-reported open-interest value; trade_turnover is venue-reported USDT quote turnover."));
        p.insert("keyLevels".into(),json!([{"type":"day-low","label":"24h low","value":low,"unit":"USDT"},{"type":"day-open","label":"24h open","value":num(row.get("open")),"unit":"USDT"},{"type":"day-high","label":"24h high","value":high,"unit":"USDT"}]));
        p.insert("marketStructureAnalysis".into(),json!({"alias":"MSA","scope":"single-contract HTX perpetual positioning","trendState":st,"supportLevel":low,"resistanceLevel":high,"midpoint":match(high,low){(Some(h),Some(l))=>Some((h+l)/2.),_=>None},"rangePosition":range_pos,"fundingRatePct":raw_funding.map(|v|v*100.),"normalizedFundingRate8hPct":funding.map(|v|v*100.),"basisPct":basis_pct,"estimatedOpenInterestUsdt":round2(oi_usd),"interpretation":"Funding, basis, open interest, and range position describe leverage and liquidity pressure; use liquidation and spot-market confirmation before treating crowded positioning as a reversal signal."}));
        p.insert(
            "correlationKeys".into(),
            json!([
                "exchange:htx",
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
            anchor_label: "HTX Seychelles crypto derivatives market".into(),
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
                {"contract_code":"BTC-USDT","symbol":"BTC","contract_size":0.001,"settlement_period":"4","contract_status":1,"contract_type":"swap","business_type":"swap","trade_partition":"USDT","tradfi_labels":[],"labels":[]},
                {"contract_code":"ETH-USDT","symbol":"ETH","contract_size":0.01,"settlement_period":"8","contract_status":1,"contract_type":"swap","business_type":"swap","trade_partition":"USDT","tradfi_labels":[],"labels":[]},
                {"contract_code":"TSLA-USDT","symbol":"TSLA","contract_size":1.0,"settlement_period":"8","contract_status":1,"contract_type":"swap","business_type":"swap","trade_partition":"USDT","tradfi_labels":[],"labels":["stock"]}
            ]},
            "openInterestPayload":{"data":[
                {"contract_code":"BTC-USDT","volume":2000,"amount":2.0,"value":200000.0},
                {"contract_code":"ETH-USDT","volume":30000,"amount":300.0,"value":300000.0},
                {"contract_code":"TSLA-USDT","volume":2000,"amount":2000.0,"value":200000.0}
            ]},
            "fundingPayload":{"data":[
                {"contract_code":"BTC-USDT","funding_rate":"0.001"},
                {"contract_code":"ETH-USDT","funding_rate":"0.0005"}
            ]},
            "tickerPayload":{"ticks":[
                {"contract_code":"BTC-USDT","business_type":"swap","trade_partition":"USDT","close":"100.0","open":"98.0","high":"110.0","low":"90.0","trade_turnover":"10000.0","bid":[99.0,10],"ask":[101.0,10],"ts":1795923464132i64},
                {"contract_code":"ETH-USDT","business_type":"swap","trade_partition":"USDT","close":"10.0","open":"10.1","high":"11.0","low":"9.0","trade_turnover":"5000.0","bid":[9.9,10],"ask":[10.1,10],"ts":1795923464132i64},
                {"contract_code":"TSLA-USDT","business_type":"swap","trade_partition":"USDT","close":"100.0","open":"99.0","high":"110.0","low":"90.0","trade_turnover":"100000.0","bid":[99.0,10],"ask":[101.0,10],"ts":1795923464132i64}
            ]}
        });
        let e = parse_htx_futures_positioning(&p, "x", &c(), 4);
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
