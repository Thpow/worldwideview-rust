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
    let rate = num(row.get("fundingFeeRate"))?;
    let granularity_ms = num(row.get("currentFundingRateGranularity"))
        .or_else(|| num(row.get("fundingRateGranularity")))
        .unwrap_or(28_800_000.)
        .max(3_600_000.);
    Some(rate * 28_800_000. / granularity_ms)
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
    p.insert("market".into(), json!("KuCoin USDT perpetual futures"));
    p.insert(
        "dataCredit".into(),
        json!("Data: KuCoin public market data"),
    );
    p
}

/// Parse KuCoin active perpetual contracts into funding, basis, open-interest, and liquidity positioning.
pub fn parse_kucoin_futures_positioning(
    payload: &Value,
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
) -> Vec<GeoEntity> {
    if limit == 0 {
        return vec![];
    }
    let mut rows = payload
        .get("data")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .filter_map(|row| {
            if row.get("status").and_then(Value::as_str) != Some("Open")
                || row.get("quoteCurrency").and_then(Value::as_str) != Some("USDT")
                || row.get("assetClass").and_then(Value::as_str) != Some("CRYPTO")
                || row.get("marketType").and_then(Value::as_str) != Some("CRYPTO")
                || !row.get("expireDate").is_none_or(Value::is_null)
            {
                return None;
            }
            let symbol = row.get("symbol").and_then(Value::as_str)?.to_owned();
            let base = canonical_asset(row.get("baseCurrency").and_then(Value::as_str)?);
            let last = num(row.get("lastTradePrice")).or_else(|| num(row.get("markPrice")))?;
            let turnover = num(row.get("turnoverOf24h")).unwrap_or(0.);
            let contracts = num(row.get("openInterest")).unwrap_or(0.);
            let multiplier = num(row.get("multiplier"))?;
            let oi_usd = contracts * multiplier * last;
            if last <= 0. || turnover <= 0. || contracts <= 0. || oi_usd <= 0. {
                return None;
            }
            let ts = Utc::now();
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
        "kucoin-futures-positioning-market".into(),
        plugin_id,
        context,
        ts,
        "KuCoin Futures Positioning".into(),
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
    p.insert("openInterestSemantics".into(),json!("Open interest USDT uses venue-reported open-interest contracts times contract multiplier and current price. Funding is normalized to an eight-hour interval using venue-reported funding granularity."));
    p.insert("keyLevels".into(),json!([{"type":"estimated-open-interest","label":"Tracked estimated open interest","value":round2(total_oi),"unit":"USDT"},{"type":"volume","label":"Tracked 24h quote turnover","value":round2(total_volume),"unit":"USDT"},{"type":"weighted-funding","label":"OI-weighted 8h-normalized funding rate","value":avg_funding*100.,"unit":"percent"}]));
    p.insert("marketStructureAnalysis".into(),json!({"alias":"MSA","scope":"KuCoin USDT-perpetual positioning across high-turnover markets","trendState":state,"supportLevel":round2(total_volume),"resistanceLevel":round2(total_oi),"openInterestWeightedFundingRatePct":avg_funding*100.,"interpretation":"Positive OI-weighted funding indicates longs paying shorts and crowded long positioning; negative funding indicates shorts paying longs. Confirm with liquidations, basis, spot liquidity, and news before inferring reversal."}));
    p.insert(
        "correlationKeys".into(),
        json!([
            "crypto",
            "funding-rate",
            "open-interest",
            "perpetual-futures",
            "exchange:kucoin"
        ]),
    );
    aggregate.properties = p;
    out.push(aggregate);

    for (rank, (symbol, base, last, turnover, contracts, oi_usd, ts, row)) in
        rows.into_iter().enumerate()
    {
        let raw_funding = num(row.get("fundingFeeRate"));
        let funding = normalized_funding_8h(&row);
        let granularity_ms = num(row.get("currentFundingRateGranularity"))
            .or_else(|| num(row.get("fundingRateGranularity")));
        let high = num(row.get("highPrice"));
        let low = num(row.get("lowPrice"));
        let mark = num(row.get("markPrice"));
        let index = num(row.get("indexPrice"));
        let change = num(row.get("priceChgPct")).map(|v| v * 100.);
        let basis_pct = index
            .filter(|v| *v > 0.)
            .map(|v| (mark.unwrap_or(last) / v - 1.) * 100.);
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
            format!("kucoin-perp-{}", base.to_ascii_lowercase()),
            plugin_id,
            context,
            ts,
            format!("{base} KuCoin Perpetual Positioning"),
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
            ("fundingGranularityMs", json!(granularity_ms)),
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
            ("rangePosition", json!(range_pos)),
            ("positioningState", json!(st)),
            ("priceUnit", json!("USDT")),
        ] {
            p.insert(k.into(), v);
        }
        p.insert("openInterestSemantics".into(),json!("Open interest USDT uses venue-reported open-interest contracts times contract multiplier and current price; turnoverOf24h is venue-reported quote turnover."));
        p.insert("keyLevels".into(),json!([{"type":"day-low","label":"24h low","value":low,"unit":"USDTT"},{"type":"index-price","label":"Index price","value":index,"unit":"USDTT"},{"type":"day-high","label":"24h high","value":high,"unit":"USDTT"}]));
        p.insert("marketStructureAnalysis".into(),json!({"alias":"MSA","scope":"single-contract KuCoin perpetual positioning","trendState":st,"supportLevel":low,"resistanceLevel":high,"midpoint":match(high,low){(Some(h),Some(l))=>Some((h+l)/2.),_=>None},"rangePosition":range_pos,"fundingRatePct":raw_funding.map(|v|v*100.),"normalizedFundingRate8hPct":funding.map(|v|v*100.),"basisPct":basis_pct,"estimatedOpenInterestUsdt":round2(oi_usd),"interpretation":"Funding, basis, open interest, and range position describe leverage and liquidity pressure; use liquidation and spot-market confirmation before treating crowded positioning as a reversal signal."}));
        p.insert(
            "correlationKeys".into(),
            json!([
                "exchange:kucoin",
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
            anchor_label: "KuCoin Seychelles crypto derivatives market".into(),
            theme: "crypto".into(),
            asset_class: "crypto".into(),
            keywords: vec![],
            related_layers: vec![],
        }
    }
    #[test]
    fn parses() {
        let p = json!({"data":[
            {"symbol":"XBTUSDTM","baseCurrency":"XBT","quoteCurrency":"USDT","assetClass":"CRYPTO","marketType":"CRYPTO","status":"Open","expireDate":null,"lastTradePrice":100.0,"markPrice":100.0,"indexPrice":99.0,"highPrice":110.0,"lowPrice":90.0,"turnoverOf24h":10000.0,"openInterest":"2000","multiplier":0.1,"fundingFeeRate":0.001,"currentFundingRateGranularity":14400000},
            {"symbol":"ETHUSDTM","baseCurrency":"ETH","quoteCurrency":"USDT","assetClass":"CRYPTO","marketType":"CRYPTO","status":"Open","expireDate":null,"lastTradePrice":10.0,"turnoverOf24h":5000.0,"openInterest":"30000","multiplier":0.1,"fundingFeeRate":0.0005,"currentFundingRateGranularity":28800000},
            {"symbol":"TSLAUSDTM","baseCurrency":"TSLA","quoteCurrency":"USDT","assetClass":"STOCK","marketType":"NASDAQ","status":"Open","expireDate":null,"lastTradePrice":100.0,"turnoverOf24h":100000.0,"openInterest":"2000","multiplier":1.0}
        ]});
        let e = parse_kucoin_futures_positioning(&p, "x", &c(), 4);
        assert_eq!(e.len(), 3);
        assert_eq!(e[1].properties["asset"], json!("BTC"));
        assert_eq!(e[1].properties["estimatedOpenInterestUsdt"], json!(20000.0));
        assert_eq!(e[1].properties["normalizedFundingRate8h"], json!(0.002));
        assert_eq!(e[0].properties["trackedMarketCount"], json!(2));
        assert_eq!(e[0].properties["topMarketOpenInterestShare"], json!(0.6));
        assert!(!e
            .iter()
            .any(|entity| entity.properties.get("asset") == Some(&json!("TSLA"))));
    }
}
