use crate::yahoo::{entity_with_context, shared_correlation_properties, SourceContext};
use chrono::Utc;
use serde_json::{json, Value};
use wwv_core::GeoEntity;

fn num(v: Option<&Value>) -> Option<f64> {
    v.and_then(|x| x.as_f64().or_else(|| x.as_str()?.parse().ok()))
}
fn ts(v: Option<&Value>) -> chrono::DateTime<Utc> {
    num(v)
        .and_then(|v| chrono::DateTime::from_timestamp(v as i64, 0))
        .unwrap_or_else(Utc::now)
}
fn props(context: &SourceContext, category: &str) -> serde_json::Map<String, Value> {
    let mut p = shared_correlation_properties(context);
    p.insert("newsCategory".into(), json!(category));
    p.insert("locationType".into(), json!("crypto-market-aggregation"));
    p.insert("isEventLocation".into(), json!(false));
    p.insert("market".into(), json!("global crypto market aggregation"));
    p.insert(
        "dataCredit".into(),
        json!("Data: CoinGecko public API and Alternative.me Fear & Greed Index"),
    );
    p
}
fn finish(
    entity: &mut GeoEntity,
    state: &str,
    scope: &str,
    levels: Value,
    analysis: Value,
    keys: Vec<String>,
) {
    let p = &mut entity.properties;
    p.insert("positioningState".into(), json!(state));
    p.insert("keyLevels".into(), levels);
    p.insert("marketStructureAnalysis".into(),json!({"alias":"MSA","scope":scope,"trendState":state,"analysis":analysis,"interpretation":"Use these aggregate liquidity, dominance, breadth, and sentiment inputs with exchange positioning, liquidations, volatility, and market news before inferring market direction."}));
    p.insert("correlationKeys".into(), json!(keys));
}
/// Parse merged CoinGecko global market data and Alternative.me fear/greed history.
pub fn parse_crypto_sentiment_positioning(
    payload: &Value,
    plugin_id: &str,
    context: &SourceContext,
) -> Vec<GeoEntity> {
    let global = payload
        .get("globalPayload")
        .and_then(|v| v.get("data"))
        .cloned()
        .unwrap_or(Value::Null);
    let fng = payload
        .get("fearGreedPayload")
        .and_then(|v| v.get("data"))
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let market_cap = num(global.get("total_market_cap").and_then(|v| v.get("usd"))).unwrap_or(0.);
    let volume = num(global.get("total_volume").and_then(|v| v.get("usd"))).unwrap_or(0.);
    let btc_dom = num(global
        .get("market_cap_percentage")
        .and_then(|v| v.get("btc")))
    .unwrap_or(0.);
    let eth_dom = num(global
        .get("market_cap_percentage")
        .and_then(|v| v.get("eth")))
    .unwrap_or(0.);
    let change24 = num(global.get("market_cap_change_percentage_24h_usd")).unwrap_or(0.);
    let active = num(global.get("active_cryptocurrencies")).unwrap_or(0.) as i64;
    let markets = num(global.get("markets")).unwrap_or(0.) as i64;
    if market_cap <= 0. || volume <= 0. {
        return vec![];
    }
    let timestamp = ts(global.get("updated_at"));
    let turnover = volume / market_cap;
    let liquidity_state = if turnover >= 0.12 {
        "high-turnover-liquidity"
    } else if turnover <= 0.05 {
        "thin-turnover-liquidity"
    } else {
        "balanced-market-liquidity"
    };
    let mut out = Vec::new();
    let mut e = entity_with_context(
        "crypto-global-market-liquidity".into(),
        plugin_id,
        context,
        timestamp,
        "Crypto Global Market Liquidity".into(),
    );
    e.properties = props(context, "crypto-market-liquidity");
    for (k, v) in [
        ("totalMarketCapUsd", json!(market_cap)),
        ("volumeUsd24h", json!(volume)),
        ("volumeToMarketCapRatio", json!(turnover)),
        ("marketCapChange24hPct", json!(change24)),
        ("activeCryptocurrencies", json!(active)),
        ("trackedExchangeCount", json!(markets)),
        ("bitcoinDominancePct", json!(btc_dom)),
        ("ethereumDominancePct", json!(eth_dom)),
    ] {
        e.properties.insert(k.into(), v);
    }
    finish(
        &mut e,
        liquidity_state,
        "global crypto market liquidity and breadth",
        json!([{"type":"market-cap","label":"Total crypto market capitalization","value":market_cap,"unit":"USD"},{"type":"volume","label":"24h traded volume","value":volume,"unit":"USD"},{"type":"turnover","label":"Volume to market capitalization","value":turnover,"unit":"ratio"}]),
        json!({"marketCapChange24hPct":change24,"volumeToMarketCapRatio":turnover,"bitcoinDominancePct":btc_dom,"ethereumDominancePct":eth_dom,"activeCryptocurrencies":active,"trackedExchangeCount":markets}),
        vec![
            "crypto".into(),
            "global-market".into(),
            "liquidity".into(),
            "aggregator:coingecko".into(),
        ],
    );
    out.push(e);
    for (id, asset, dom, key) in [
        ("bitcoin", "BTC", btc_dom, "bitcoin-dominance"),
        ("ethereum", "ETH", eth_dom, "ethereum-dominance"),
    ] {
        let state = if dom >= 55. {
            "dominant-capital-concentration"
        } else if dom <= 15. {
            "low-relative-dominance"
        } else {
            "balanced-relative-dominance"
        };
        let mut e = entity_with_context(
            format!("crypto-{id}-dominance"),
            plugin_id,
            context,
            timestamp,
            format!("{asset} Market Dominance"),
        );
        e.properties = props(context, "crypto-market-dominance");
        e.properties.insert("asset".into(), json!(asset));
        e.properties.insert("dominancePct".into(), json!(dom));
        e.properties
            .insert("totalMarketCapUsd".into(), json!(market_cap));
        e.properties
            .insert("marketCapChange24hPct".into(), json!(change24));
        finish(
            &mut e,
            state,
            "single-asset share of global crypto market capitalization",
            json!([{"type":"dominance","label":format!("{asset} dominance"),"value":dom,"unit":"percent"},{"type":"market-cap","label":"Total crypto market capitalization","value":market_cap,"unit":"USD"}]),
            json!({"dominancePct":dom,"marketCapChange24hPct":change24,"volumeToMarketCapRatio":turnover}),
            vec![
                "crypto".into(),
                format!("asset:{}", asset.to_ascii_lowercase()),
                key.into(),
                "aggregator:coingecko".into(),
            ],
        );
        out.push(e);
    }
    if let Some(latest) = fng.first() {
        let value = num(latest.get("value")).unwrap_or(0.);
        let classification = latest
            .get("value_classification")
            .and_then(Value::as_str)
            .unwrap_or("Unknown");
        let history = fng
            .iter()
            .filter_map(|row| num(row.get("value")))
            .collect::<Vec<_>>();
        let average = if history.is_empty() {
            value
        } else {
            history.iter().sum::<f64>() / history.len() as f64
        };
        let sentiment_ts = ts(latest.get("timestamp"));
        let state = classification.to_ascii_lowercase().replace(' ', "-");
        let mut e = entity_with_context(
            "bitcoin-fear-greed-index".into(),
            plugin_id,
            context,
            sentiment_ts,
            "Bitcoin Fear Greed Index".into(),
        );
        e.properties = props(context, "crypto-market-sentiment");
        e.properties.insert("indexValue".into(), json!(value));
        e.properties
            .insert("classification".into(), json!(classification));
        e.properties
            .insert("historicalAverage".into(), json!(average));
        e.properties
            .insert("deviationFromAverage".into(), json!(value - average));
        e.properties.insert("asset".into(), json!("BTC"));
        e.properties.insert(
            "sentimentAssetScope".into(),
            json!("Alternative.me calculates this index for Bitcoin, not the full crypto market"),
        );
        e.properties.insert(
            "dataCredit".into(),
            json!("Data: Alternative.me Bitcoin Fear & Greed Index"),
        );
        finish(
            &mut e,
            &state,
            "Bitcoin-only fear and greed sentiment index",
            json!([{"type":"sentiment","label":"Fear and greed index","value":value,"unit":"0-100"},{"type":"historical-average","label":"Available-history average","value":average,"unit":"0-100"},{"type":"deviation","label":"Deviation from average","value":value-average,"unit":"points"}]),
            json!({"indexValue":value,"classification":classification,"historicalAverage":average,"deviationFromAverage":value-average,"historyLength":history.len()}),
            vec![
                "crypto".into(),
                "market-sentiment".into(),
                "asset:bitcoin".into(),
                "ticker:btc".into(),
                "fear-greed".into(),
                "aggregator:alternativeme".into(),
            ],
        );
        out.push(e);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn context() -> SourceContext {
        SourceContext {
            latitude: 1.352,
            longitude: 103.819,
            anchor_label: "x".into(),
            theme: "crypto".into(),
            asset_class: "crypto".into(),
            keywords: vec![],
            related_layers: vec![],
        }
    }
    #[test]
    fn parses() {
        let p = json!({"globalPayload":{"data":{"active_cryptocurrencies":1000,"markets":100,"total_market_cap":{"usd":1000.0},"total_volume":{"usd":100.0},"market_cap_percentage":{"btc":50.0,"eth":18.0},"market_cap_change_percentage_24h_usd":1.0,"updated_at":1795923464}},"fearGreedPayload":{"data":[{"value":"20","value_classification":"Extreme Fear","timestamp":"1795920000"},{"value":"30"}]}});
        let e = parse_crypto_sentiment_positioning(&p, "x", &context());
        assert_eq!(e.len(), 4);
        assert_eq!(e[3].properties["indexValue"], json!(20.));
        assert_eq!(e[0].properties["volumeToMarketCapRatio"], json!(0.1));
        assert_eq!(e[3].properties["asset"], json!("BTC"));
        assert!(e[3]
            .label
            .as_deref()
            .is_some_and(|label| label.contains("Bitcoin")));
    }
}
