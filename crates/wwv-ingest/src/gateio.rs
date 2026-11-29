use crate::yahoo::{entity_with_context, shared_correlation_properties, SourceContext};
use chrono::Utc;
use serde_json::{json, Value};
use std::collections::HashSet;
use wwv_core::GeoEntity;
fn num(v: Option<&Value>) -> Option<f64> {
    v.and_then(|x| x.as_f64().or_else(|| x.as_str()?.parse().ok()))
}
fn round2(v: f64) -> f64 {
    (v * 100.).round() / 100.
}
fn normalized_funding_8h(row: &Value) -> Option<f64> {
    let rate = num(row.get("funding_rate"))?;
    let interval = num(row.get("meta_funding_interval"))
        .unwrap_or(28_800.0)
        .max(3_600.0);
    Some(rate * 28_800.0 / interval)
}
fn props(context: &SourceContext) -> serde_json::Map<String, Value> {
    let mut p = shared_correlation_properties(context);
    p.insert(
        "newsCategory".into(),
        json!("crypto-derivatives-positioning"),
    );
    p.insert("locationType".into(), json!("crypto-derivatives-exchange"));
    p.insert("isEventLocation".into(), json!(false));
    p.insert("market".into(), json!("Gate.io USDT perpetual futures"));
    p.insert(
        "dataCredit".into(),
        json!("Data: Gate.io public market data"),
    );
    p
}
/// Parse Gate.io USDT perpetual tickers into funding, basis, open-interest, and liquidity positioning.
pub fn parse_gateio_futures_positioning(
    payload: &Value,
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
) -> Vec<GeoEntity> {
    if limit == 0 {
        return vec![];
    };
    let timestamp = Utc::now();
    let contract_meta = payload
        .get("contracts")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let ticker_rows = payload
        .get("tickers")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_else(|| payload.as_array().cloned().unwrap_or_default());
    let spot_bases = payload
        .get("spotTickers")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|row| row.get("currency_pair").and_then(Value::as_str))
        .filter(|pair| pair.ends_with("_USDT"))
        .filter_map(|pair| pair.split('_').next().map(str::to_owned))
        .collect::<HashSet<_>>();
    let mut rows = ticker_rows
        .into_iter()
        .filter_map(|mut row| {
            let contract = row.get("contract").and_then(Value::as_str)?.to_owned();
            if let Some(meta) = contract_meta
                .iter()
                .find(|meta| meta.get("name").and_then(Value::as_str) == Some(contract.as_str()))
            {
                if let (Some(object), Some(meta)) = (row.as_object_mut(), meta.as_object()) {
                    for key in [
                        "funding_interval",
                        "contract_type",
                        "is_pre_market",
                        "in_delisting",
                    ] {
                        if let Some(value) = meta.get(key) {
                            object.insert(format!("meta_{key}"), value.clone());
                        }
                    }
                }
            }
            if !contract.ends_with("_USDT") {
                return None;
            }
            if row.get("meta_in_delisting").and_then(Value::as_bool) == Some(true) {
                return None;
            }
            let base = contract.strip_suffix("_USDT")?.replace('_', "");
            let established_crypto = matches!(
                base.as_str(),
                "BTC"
                    | "ETH"
                    | "XMR"
                    | "LTC"
                    | "XRP"
                    | "ADA"
                    | "DOGE"
                    | "SOL"
                    | "BNB"
                    | "TRX"
                    | "TON"
                    | "LINK"
                    | "DOT"
                    | "BCH"
                    | "ETC"
                    | "ATOM"
                    | "NEAR"
                    | "FIL"
                    | "UNI"
                    | "AAVE"
            );
            let fiat_or_stable = matches!(
                base.as_str(),
                "USD"
                    | "USDT"
                    | "USDC"
                    | "DAI"
                    | "USD1"
                    | "EUR"
                    | "EURC"
                    | "PYUSD"
                    | "XAU"
                    | "XAG"
                    | "XAUT"
            );
            if fiat_or_stable || (!established_crypto && !spot_bases.contains(&base)) {
                return None;
            }
            let mark = num(row.get("mark_price")).or_else(|| num(row.get("last")))?;
            let index = num(row.get("index_price"));
            let volume_usd = num(row.get("volume_24h_quote")).unwrap_or(0.);
            let size = num(row.get("total_size")).unwrap_or(0.);
            let multiplier = num(row.get("quanto_multiplier")).unwrap_or(1.);
            let oi_usd = size * multiplier * mark;
            if mark <= 0. || volume_usd <= 0. || oi_usd <= 0. {
                return None;
            }
            Some((contract, base, mark, index, volume_usd, oi_usd, row))
        })
        .collect::<Vec<_>>();
    rows.sort_by(|a, b| b.4.total_cmp(&a.4));
    rows.truncate(limit.saturating_sub(1));
    if rows.is_empty() {
        return vec![];
    }
    let total_volume: f64 = rows.iter().map(|r| r.4).sum();
    let total_oi: f64 = rows.iter().map(|r| r.5).sum();
    let weighted_funding = rows
        .iter()
        .map(|r| (normalized_funding_8h(&r.6).unwrap_or(0.) * r.5, r.5))
        .fold((0., 0.), |a, x| (a.0 + x.0, a.1 + x.1));
    let avg_funding = if weighted_funding.1 > 0. {
        weighted_funding.0 / weighted_funding.1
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
    let mut out = Vec::new();
    let mut aggregate = entity_with_context(
        "gateio-futures-positioning-market".into(),
        plugin_id,
        context,
        timestamp,
        "Gate.io Futures Positioning".into(),
    );
    let mut p = props(context);
    p.insert("trackedMarketCount".into(), json!(rows.len()));
    p.insert("tracked24hVolumeUsd".into(), json!(round2(total_volume)));
    p.insert("trackedOpenInterestUsd".into(), json!(round2(total_oi)));
    p.insert("openInterestWeightedFundingRate".into(), json!(avg_funding));
    p.insert(
        "openInterestWeightedFundingRatePct".into(),
        json!(avg_funding * 100.),
    );
    p.insert("topMarketOpenInterestShare".into(), json!(concentration));
    p.insert("positioningState".into(), json!(state));
    p.insert("keyLevels".into(),json!([{"type":"open-interest","label":"Tracked open interest","value":round2(total_oi),"unit":"USD"},{"type":"volume","label":"Tracked 24h quote volume","value":round2(total_volume),"unit":"USD"},{"type":"weighted-funding","label":"OI-weighted funding rate","value":avg_funding*100.,"unit":"percent"}]));
    p.insert("marketStructureAnalysis".into(),json!({"alias":"MSA","scope":"Gate.io USDT-perpetual positioning across high-turnover markets","trendState":state,"supportLevel":round2(total_volume),"resistanceLevel":round2(total_oi),"openInterestWeightedFundingRatePct":avg_funding*100.,"interpretation":"Positive 8h-normalized OI-weighted funding indicates longs paying shorts and crowded long positioning; negative funding indicates shorts paying longs. Confirm with liquidations, basis, spot liquidity, and news before inferring reversal."}));
    p.insert(
        "correlationKeys".into(),
        json!([
            "crypto",
            "funding-rate",
            "open-interest",
            "perpetual-futures",
            "exchange:gateio"
        ]),
    );
    aggregate.properties = p;
    out.push(aggregate);
    for (rank, (contract, base, mark, index, volume_usd, oi_usd, row)) in
        rows.into_iter().enumerate()
    {
        let funding = num(row.get("funding_rate"));
        let funding_8h = normalized_funding_8h(&row);
        let indicative = num(row.get("funding_rate_indicative"));
        let high = num(row.get("high_24h"));
        let low = num(row.get("low_24h"));
        let bid = num(row.get("highest_bid"));
        let ask = num(row.get("lowest_ask"));
        let change = num(row.get("change_percentage"));
        let basis_pct = index.filter(|v| *v > 0.).map(|v| (mark / v - 1.) * 100.);
        let spread_pct = match (bid, ask) {
            (Some(b), Some(a)) if b > 0. => Some((a - b) / b * 100.),
            _ => None,
        };
        let range_pos = match (high, low) {
            (Some(h), Some(l)) if h > l => Some((mark - l) / (h - l)),
            _ => None,
        };
        let st = if funding_8h.unwrap_or(0.) >= 0.0005 {
            "crowded-long-funding"
        } else if funding_8h.unwrap_or(0.) <= -0.0005 {
            "crowded-short-funding"
        } else if basis_pct.unwrap_or(0.) >= 0.15 {
            "elevated-positive-basis"
        } else if basis_pct.unwrap_or(0.) <= -0.15 {
            "elevated-negative-basis"
        } else {
            "balanced-perpetual-positioning"
        };
        let mut e = entity_with_context(
            format!("gateio-perp-{}", base.to_ascii_lowercase()),
            plugin_id,
            context,
            timestamp,
            format!("{base} Gate.io Perpetual Positioning"),
        );
        let mut p = props(context);
        for (k, v) in [
            ("contract", json!(contract)),
            ("asset", json!(base)),
            ("liquidityRank", json!(rank + 1)),
            ("markPrice", json!(mark)),
            ("indexPrice", json!(index)),
            ("basisPct", json!(basis_pct)),
            ("fundingRate", json!(funding)),
            ("fundingRatePct", json!(funding.map(|v| v * 100.))),
            (
                "fundingIntervalSeconds",
                json!(num(row.get("meta_funding_interval"))),
            ),
            ("normalizedFunding8h", json!(funding_8h)),
            (
                "normalizedFunding8hPct",
                json!(funding_8h.map(|v| v * 100.)),
            ),
            ("indicativeFundingRate", json!(indicative)),
            ("openInterestUsd".into(), json!(round2(oi_usd))),
            ("volumeUsd24h".into(), json!(round2(volume_usd))),
            ("change24hPct".into(), json!(change)),
            ("high24h".into(), json!(high)),
            ("low24h".into(), json!(low)),
            ("bid".into(), json!(bid)),
            ("ask".into(), json!(ask)),
            ("spreadPct".into(), json!(spread_pct)),
            ("rangePosition".into(), json!(range_pos)),
            ("positioningState".into(), json!(st)),
            ("priceUnit".into(), json!("USDT")),
        ] {
            p.insert(k.into(), v);
        }
        p.insert("keyLevels".into(),json!([{"type":"day-low","label":"24h low","value":low,"unit":"USDT"},{"type":"mark","label":"Mark price","value":mark,"unit":"USDT"},{"type":"day-high","label":"24h high","value":high,"unit":"USDT"}]));
        p.insert("marketStructureAnalysis".into(),json!({"alias":"MSA","scope":"single-contract Gate.io perpetual positioning","trendState":st,"supportLevel":low,"resistanceLevel":high,"midpoint":match(high,low){(Some(h),Some(l))=>Some((h+l)/2.),_=>None},"rangePosition":range_pos,"fundingRatePct":funding.map(|v|v*100.),"normalizedFunding8hPct":funding_8h.map(|v|v*100.),"basisPct":basis_pct,"openInterestUsd":round2(oi_usd),"interpretation":"Funding, basis, open interest, spread, and range position describe leverage and liquidity pressure; use liquidation and spot-market confirmation before treating crowded positioning as a reversal signal."}));
        p.insert(
            "correlationKeys".into(),
            json!([
                "exchange:gateio",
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
            latitude: 1.352,
            longitude: 103.819,
            anchor_label: "Singapore crypto derivatives market".into(),
            theme: "crypto".into(),
            asset_class: "crypto".into(),
            keywords: vec![],
            related_layers: vec![],
        }
    }
    #[test]
    fn parses() {
        let p = json!([{"contract":"BTC_USDT","mark_price":"100","index_price":"99","funding_rate":"0.001","volume_24h_quote":"1000000","total_size":"1000","quanto_multiplier":"0.01","high_24h":"110","low_24h":"90","highest_bid":"99","lowest_ask":"101","change_percentage":"2"}]);
        let e = parse_gateio_futures_positioning(&p, "x", &c(), 2);
        assert_eq!(e.len(), 2);
        assert_eq!(e[1].properties["asset"], json!("BTC"));
        assert_eq!(e[1].properties["openInterestUsd"], json!(1000.0));
    }
}
