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
fn slug(value: &str) -> String {
    value
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect::<String>()
        .split('-')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}
fn props(context: &SourceContext) -> serde_json::Map<String, Value> {
    let mut p = shared_correlation_properties(context);
    p.insert(
        "newsCategory".into(),
        json!("crypto-derivatives-positioning"),
    );
    p.insert(
        "locationType".into(),
        json!("crypto-derivatives-aggregator"),
    );
    p.insert("isEventLocation".into(), json!(false));
    p.insert(
        "market".into(),
        json!("CoinGecko global crypto derivatives"),
    );
    p.insert("dataCredit".into(), json!("Data: CoinGecko public API"));
    p
}

/// Parse CoinGecko cross-exchange derivatives into perpetual positioning and liquidity intelligence.
pub fn parse_coingecko_derivatives_positioning(
    payload: &Value,
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
) -> Vec<GeoEntity> {
    if limit == 0 {
        return vec![];
    }
    let mut rows = payload
        .as_array()
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .filter_map(|row| {
            if row.get("contract_type").and_then(Value::as_str) != Some("perpetual")
                || !row.get("expired_at").is_none_or(Value::is_null)
                || !row.get("rwa_id").is_none_or(Value::is_null)
            {
                return None;
            }
            let symbol = row.get("symbol").and_then(Value::as_str)?.to_owned();
            let asset = row.get("index_id").and_then(Value::as_str)?.to_owned();
            let exchange = row.get("market").and_then(Value::as_str)?.to_owned();
            let price = num(row.get("price"))?;
            let volume = num(row.get("volume_24h")).unwrap_or(0.);
            let oi = num(row.get("open_interest")).unwrap_or(0.);
            if price <= 0. || volume <= 0. || oi <= 0. {
                return None;
            }
            let ts = num(row.get("last_traded_at"))
                .and_then(|v| chrono::DateTime::from_timestamp(v as i64, 0))
                .unwrap_or_else(Utc::now);
            Some((symbol, asset, exchange, price, volume, oi, ts, row))
        })
        .collect::<Vec<_>>();
    rows.sort_by(|a, b| b.4.total_cmp(&a.4));
    rows.truncate(limit.saturating_sub(1));
    if rows.is_empty() {
        return vec![];
    }
    let total_volume: f64 = rows.iter().map(|r| r.4).sum();
    let total_oi: f64 = rows.iter().map(|r| r.5).sum();
    let concentration = rows.iter().map(|r| r.5 / total_oi).fold(0.0, f64::max);
    let positive_basis = rows
        .iter()
        .filter(|r| num(r.7.get("basis")).unwrap_or(0.) > 0.05)
        .count();
    let state = if concentration >= 0.35 {
        "concentrated-open-interest"
    } else if positive_basis * 2 >= rows.len() {
        "broad-positive-basis"
    } else {
        "mixed-cross-exchange-positioning"
    };
    let ts = rows.iter().map(|r| r.6).max().unwrap_or_else(Utc::now);
    let mut out = Vec::new();
    let mut aggregate = entity_with_context(
        "coingecko-derivatives-positioning-market".into(),
        plugin_id,
        context,
        ts,
        "CoinGecko Derivatives Positioning".into(),
    );
    let mut p = props(context);
    p.insert("trackedMarketCount".into(), json!(rows.len()));
    p.insert("tracked24hVolumeUsd".into(), json!(round2(total_volume)));
    p.insert(
        "trackedEstimatedOpenInterestUsd".into(),
        json!(round2(total_oi)),
    );
    p.insert("topMarketOpenInterestShare".into(), json!(concentration));
    p.insert("positiveBasisMarketCount".into(), json!(positive_basis));
    p.insert("positioningState".into(), json!(state));
    p.insert("fundingSemantics".into(),json!("CoinGecko publishes venue funding rates as percentages without a common interval field; no cross-venue funding normalization is applied."));
    p.insert("openInterestSemantics".into(),json!("Open interest and 24h volume are CoinGecko-normalized dollar-denominated estimates aggregated across venues."));
    p.insert("keyLevels".into(),json!([{"type":"estimated-open-interest","label":"Tracked estimated open interest","value":round2(total_oi),"unit":"USD"},{"type":"volume","label":"Tracked 24h volume","value":round2(total_volume),"unit":"USD"},{"type":"positive-basis-count","label":"Markets with positive basis above 0.05%","value":positive_basis,"unit":"markets"}]));
    p.insert("marketStructureAnalysis".into(),json!({"alias":"MSA","scope":"cross-exchange perpetual positioning across high-turnover CoinGecko derivatives markets","trendState":state,"supportLevel":round2(total_volume),"resistanceLevel":round2(total_oi),"topMarketOpenInterestShare":concentration,"positiveBasisMarketCount":positive_basis,"interpretation":"Cross-exchange open interest, turnover, basis, spread, and funding reveal leverage and liquidity pressure. Funding intervals are venue-specific and should be compared only after confirmation from exchange-native layers."}));
    p.insert(
        "correlationKeys".into(),
        json!([
            "crypto",
            "open-interest",
            "perpetual-futures",
            "cross-exchange-derivatives",
            "aggregator:coingecko"
        ]),
    );
    aggregate.properties = p;
    out.push(aggregate);

    for (rank, (symbol, asset, exchange, price, volume, oi, ts, row)) in
        rows.into_iter().enumerate()
    {
        let funding_pct = num(row.get("funding_rate"));
        let basis_pct = num(row.get("basis"));
        let spread_pct = num(row.get("spread"));
        let index = num(row.get("index"));
        let change = num(row.get("price_percentage_change_24h"));
        let exchange_slug = slug(&exchange);
        let state = if basis_pct.unwrap_or(0.) >= 0.15 {
            "elevated-positive-basis"
        } else if basis_pct.unwrap_or(0.) <= -0.15 {
            "elevated-negative-basis"
        } else if spread_pct.is_some_and(|spread| spread >= 0.2) {
            "wide-spread-liquidity"
        } else {
            "balanced-perpetual-positioning"
        };
        let mut entity = entity_with_context(
            format!("coingecko-perp-{}-{}", exchange_slug, slug(&symbol)),
            plugin_id,
            context,
            ts,
            format!("{asset} {exchange} Perpetual Positioning"),
        );
        let mut p = props(context);
        for (key, value) in [
            ("symbol", json!(symbol)),
            ("asset", json!(asset)),
            ("exchange", json!(exchange)),
            ("liquidityRank", json!(rank + 1)),
            ("lastPrice", json!(price)),
            ("indexPrice", json!(index)),
            ("basisPct", json!(basis_pct)),
            ("spreadPct", json!(spread_pct)),
            ("fundingRatePct", json!(funding_pct)),
            ("fundingIntervalHours", json!(Value::Null)),
            ("openInterestUsd", json!(round2(oi))),
            ("volumeUsd24h", json!(round2(volume))),
            ("change24hPct", json!(change)),
            ("positioningState", json!(state)),
            ("priceUnit", json!("USD")),
        ] {
            p.insert(key.into(), value);
        }
        p.insert("fundingSemantics".into(),json!("Funding rate is the venue-reported percentage surfaced by CoinGecko. The endpoint does not provide a settlement interval, so this value is not normalized across venues."));
        p.insert(
            "openInterestSemantics".into(),
            json!(
                "Open interest and volume are CoinGecko-normalized dollar-denominated estimates."
            ),
        );
        p.insert("keyLevels".into(),json!([{"type":"open-interest","label":"Estimated open interest","value":round2(oi),"unit":"USD"},{"type":"volume","label":"24h volume","value":round2(volume),"unit":"USD"},{"type":"basis","label":"Basis","value":basis_pct,"unit":"percent"}]));
        p.insert("marketStructureAnalysis".into(),json!({"alias":"MSA","scope":"single cross-exchange perpetual contract","trendState":state,"supportLevel":round2(volume),"resistanceLevel":round2(oi),"basisPct":basis_pct,"spreadPct":spread_pct,"fundingRatePct":funding_pct,"estimatedOpenInterestUsd":round2(oi),"interpretation":"Compare this venue contract with exchange-native positioning, liquidations, spot liquidity, and crypto news before inferring crowding or reversal risk."}));
        p.insert(
            "correlationKeys".into(),
            json!([
                format!("exchange:{}", exchange_slug),
                format!("asset:{}", asset.to_ascii_lowercase()),
                format!("ticker:{}", asset.to_ascii_lowercase())
            ]),
        );
        entity.properties = p;
        out.push(entity);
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
            anchor_label: "CoinGecko Singapore crypto derivatives aggregation".into(),
            theme: "crypto".into(),
            asset_class: "crypto".into(),
            keywords: vec![],
            related_layers: vec![],
        }
    }
    #[test]
    fn parses() {
        let payload = json!([
            {"market":"Binance (Futures)","symbol":"BTCUSDT","index_id":"BTC","rwa_id":null,"price":"100.0","price_percentage_change_24h":2.0,"contract_type":"perpetual","index":99.0,"basis":1.01,"spread":0.01,"funding_rate":0.005,"open_interest":20000.0,"volume_24h":10000.0,"last_traded_at":1795923464,"expired_at":null},
            {"market":"Bybit (Futures)","symbol":"ETHUSDT","index_id":"ETH","rwa_id":null,"price":"10.0","contract_type":"perpetual","index":10.0,"basis":0.0,"spread":0.02,"funding_rate":0.001,"open_interest":30000.0,"volume_24h":5000.0,"last_traded_at":1795923464,"expired_at":null},
            {"market":"StockX","symbol":"TSLAUSDT","index_id":"TSLA","rwa_id":"tesla","price":"100.0","contract_type":"perpetual","open_interest":999999.0,"volume_24h":999999.0,"last_traded_at":1795923464,"expired_at":null}
        ]);
        let entities = parse_coingecko_derivatives_positioning(&payload, "x", &context(), 4);
        assert_eq!(entities.len(), 3);
        assert_eq!(entities[1].properties["asset"], json!("BTC"));
        assert_eq!(entities[0].properties["trackedMarketCount"], json!(2));
        assert_eq!(
            entities[0].properties["topMarketOpenInterestShare"],
            json!(0.6)
        );
        assert!(!entities
            .iter()
            .any(|entity| entity.properties.get("asset") == Some(&json!("TSLA"))));
        let duplicate_quote = json!([
            {"market":"Binance (Futures)","symbol":"BTCUSDT","index_id":"BTC","rwa_id":null,"price":"100.0","contract_type":"perpetual","open_interest":100.0,"volume_24h":200.0,"last_traded_at":1795923464,"expired_at":null},
            {"market":"Binance (Futures)","symbol":"BTCUSDC","index_id":"BTC","rwa_id":null,"price":"100.0","contract_type":"perpetual","open_interest":90.0,"volume_24h":100.0,"last_traded_at":1795923464,"expired_at":null}
        ]);
        let contracts =
            parse_coingecko_derivatives_positioning(&duplicate_quote, "x", &context(), 3);
        assert_eq!(contracts.len(), 3);
        assert_ne!(contracts[1].id, contracts[2].id);
    }
}
