use crate::yahoo::{entity_with_context, shared_correlation_properties, SourceContext};
use chrono::Utc;
use serde_json::{json, Value};
use wwv_core::GeoEntity;

fn num(value: Option<&Value>) -> Option<f64> {
    value.and_then(|v| v.as_f64().or_else(|| v.as_str()?.parse().ok()))
}
fn round2(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}
fn base_properties(context: &SourceContext) -> serde_json::Map<String, Value> {
    let mut properties = shared_correlation_properties(context);
    properties.insert("newsCategory".into(), json!("crypto-spot-liquidity"));
    properties.insert("locationType".into(), json!("crypto-exchange-market"));
    properties.insert("isEventLocation".into(), json!(false));
    properties.insert("market".into(), json!("Coinbase spot exchange"));
    properties.insert(
        "dataCredit".into(),
        json!("Data: Coinbase Exchange public market data"),
    );
    properties
}

/// Parse Coinbase Exchange all-product 24h/30d statistics into spot liquidity entities.
pub fn parse_coinbase_spot_liquidity(
    payload: &Value,
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
) -> Vec<GeoEntity> {
    if limit == 0 {
        return vec![];
    }
    let timestamp = Utc::now();
    let mut markets = payload
        .as_object()
        .into_iter()
        .flatten()
        .filter_map(|(product, row)| {
            if !(product.ends_with("-USD") || product.ends_with("-USDC")) {
                return None;
            }
            let base = product.split('-').next()?.to_owned();
            if matches!(
                base.as_str(),
                "EUR"
                    | "GBP"
                    | "JPY"
                    | "CAD"
                    | "AUD"
                    | "CHF"
                    | "USD"
                    | "USDC"
                    | "USDT"
                    | "DAI"
                    | "EURC"
                    | "PYUSD"
                    | "USDL"
                    | "USDG"
                    | "GUSD"
                    | "TUSD"
                    | "USDP"
                    | "FDUSD"
                    | "USDD"
            ) {
                return None;
            }
            let stats = row.get("stats_24hour")?;
            let last = num(stats.get("last"))?;
            let volume_base = num(stats.get("volume")).unwrap_or(0.0);
            let volume_usd = volume_base * last;
            if last <= 0.0 || volume_usd <= 0.0 {
                return None;
            }
            Some((
                product.clone(),
                base,
                last,
                volume_base,
                volume_usd,
                stats.clone(),
                row.clone(),
            ))
        })
        .collect::<Vec<_>>();
    markets.sort_by(|a, b| b.4.total_cmp(&a.4));
    markets.truncate(limit.saturating_sub(1));
    if markets.is_empty() {
        return vec![];
    }
    let total_volume: f64 = markets.iter().map(|m| m.4).sum();
    let median_volume = markets.get(markets.len() / 2).map(|m| m.4).unwrap_or(0.0);
    let concentration = markets.first().map(|m| m.4 / total_volume).unwrap_or(0.0);
    let state = if concentration >= 0.35 {
        "concentrated-spot-liquidity"
    } else if median_volume >= 10_000_000.0 {
        "deep-broad-spot-liquidity"
    } else {
        "fragmented-spot-liquidity"
    };
    let mut entities = Vec::new();
    let mut aggregate = entity_with_context(
        "coinbase-spot-liquidity-market".into(),
        plugin_id,
        context,
        timestamp,
        "Coinbase Spot Liquidity".into(),
    );
    let mut properties = base_properties(context);
    properties.insert("trackedMarketCount".into(), json!(markets.len()));
    properties.insert("tracked24hVolumeUsd".into(), json!(round2(total_volume)));
    properties.insert("median24hVolumeUsd".into(), json!(round2(median_volume)));
    properties.insert("topMarketLiquidityShare".into(), json!(concentration));
    properties.insert("liquidityState".into(), json!(state));
    properties.insert("keyLevels".into(),json!([
        {"type":"total-volume","label":"Tracked 24h USD turnover","value":round2(total_volume),"unit":"USD"},
        {"type":"median-volume","label":"Median tracked-market 24h turnover","value":round2(median_volume),"unit":"USD"},
        {"type":"top-share","label":"Largest market liquidity share","value":concentration*100.0,"unit":"percent"}
    ]));
    properties.insert("marketStructureAnalysis".into(),json!({"alias":"MSA","scope":"Coinbase spot-market turnover concentration","trendState":state,"supportLevel":round2(median_volume),"resistanceLevel":round2(total_volume),"interpretation":"Concentration shows whether liquidity is broad across crypto assets or dependent on a few majors; turnover is spot volume, not executable order-book depth."}));
    properties.insert(
        "correlationKeys".into(),
        json!([
            "crypto",
            "spot-liquidity",
            "market-microstructure",
            "exchange:coinbase"
        ]),
    );
    aggregate.properties = properties;
    entities.push(aggregate);
    for (rank, (product, base, last, volume_base, volume_usd, stats, row)) in
        markets.into_iter().enumerate()
    {
        let open = num(stats.get("open"));
        let high = num(stats.get("high"));
        let low = num(stats.get("low"));
        let change_pct = open.filter(|v| *v > 0.0).map(|v| (last / v - 1.0) * 100.0);
        let range_position = match (high, low) {
            (Some(h), Some(l)) if h > l => Some((last - l) / (h - l)),
            _ => None,
        };
        let month_volume_base = num(row.get("stats_30day").and_then(|v| v.get("volume")));
        let market_state = if change_pct.unwrap_or(0.0) >= 5.0 {
            "strong-spot-advance"
        } else if change_pct.unwrap_or(0.0) <= -5.0 {
            "sharp-spot-selloff"
        } else if range_position.unwrap_or(0.5) >= 0.8 {
            "high-range-close"
        } else if range_position.unwrap_or(0.5) <= 0.2 {
            "low-range-close"
        } else {
            "mid-range-spot-trade"
        };
        let mut entity = entity_with_context(
            format!("coinbase-spot-{}", product.to_ascii_lowercase()),
            plugin_id,
            context,
            timestamp,
            format!("{base} Coinbase Spot Liquidity"),
        );
        let quote_currency = product.split('-').nth(1).unwrap_or("USD");
        let mut properties = base_properties(context);
        properties.insert("product".into(), json!(product));
        properties.insert("priceUnit".into(), json!(quote_currency));
        properties.insert("asset".into(), json!(base));
        properties.insert("liquidityRank".into(), json!(rank + 1));
        properties.insert("lastPrice".into(), json!(last));
        properties.insert("open24h".into(), json!(open));
        properties.insert("high24h".into(), json!(high));
        properties.insert("low24h".into(), json!(low));
        properties.insert("volumeBase24h".into(), json!(volume_base));
        properties.insert("volumeUsd24h".into(), json!(round2(volume_usd)));
        properties.insert("volumeBase30d".into(), json!(month_volume_base));
        properties.insert("change24hPct".into(), json!(change_pct));
        properties.insert("rangePosition".into(), json!(range_position));
        properties.insert("liquidityState".into(), json!(market_state));
        properties.insert(
            "keyLevels".into(),
            json!([
                {"type":"day-low","label":"24h low","value":low,"unit":quote_currency},
                {"type":"day-open","label":"24h open","value":open,"unit":quote_currency},
                {"type":"day-high","label":"24h high","value":high,"unit":quote_currency}
            ]),
        );
        properties.insert("marketStructureAnalysis".into(),json!({"alias":"MSA","scope":"24h Coinbase spot price range and turnover","trendState":market_state,"supportLevel":low,"resistanceLevel":high,"midpoint":match (high,low){(Some(h),Some(l))=>Some((h+l)/2.0),_=>None},"rangePosition":range_position,"change24hPct":change_pct,"interpretation":"Uses 24-hour spot range/turnover for market-structure context; validate with order-book depth, derivatives positioning, and asset news before treating a range break as confirmation."}));
        properties.insert(
            "correlationKeys".into(),
            json!([
                "exchange:coinbase",
                format!("asset:{}", base.to_ascii_lowercase()),
                format!("ticker:{}", base.to_ascii_lowercase())
            ]),
        );
        entity.properties = properties;
        entities.push(entity);
    }
    entities
}

#[cfg(test)]
mod tests {
    use super::*;
    fn c() -> SourceContext {
        SourceContext {
            latitude: 37.792,
            longitude: -122.397,
            anchor_label: "Coinbase San Francisco".into(),
            theme: "crypto".into(),
            asset_class: "crypto".into(),
            keywords: vec![],
            related_layers: vec![],
        }
    }
    #[test]
    fn parses() {
        let p = json!({"BTC-USD":{"stats_24hour":{"open":"100","high":"110","low":"90","last":"105","volume":"1000"},"stats_30day":{"volume":"20000"}},"EUR-USD":{"stats_24hour":{"last":"1.1","volume":"999999"}}});
        let e = parse_coinbase_spot_liquidity(&p, "test", &c(), 3);
        assert_eq!(e.len(), 2);
        assert_eq!(e[1].properties["asset"], json!("BTC"));
        assert_eq!(e[1].properties["volumeUsd24h"], json!(105000.0));
    }
}
