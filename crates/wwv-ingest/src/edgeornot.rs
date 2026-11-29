use crate::yahoo::{entity_with_context, shared_correlation_properties, SourceContext};
use chrono::Utc;
use serde_json::{json, Value};
use wwv_core::GeoEntity;

fn number(value: Option<&Value>) -> Option<f64> {
    value.and_then(|value| {
        value
            .as_f64()
            .or_else(|| value.as_str()?.parse::<f64>().ok())
    })
}

fn text(value: Option<&Value>) -> Option<&str> {
    value.and_then(Value::as_str)
}

fn millis(value: Option<&Value>) -> Option<chrono::DateTime<Utc>> {
    let raw = value.and_then(Value::as_i64)?;
    let milliseconds = if raw < 1_000_000_000_000 {
        raw.checked_mul(1_000)?
    } else {
        raw
    };
    chrono::DateTime::from_timestamp_millis(milliseconds)
}

fn round2(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

fn base_properties(context: &SourceContext, category: &str) -> serde_json::Map<String, Value> {
    let mut properties = shared_correlation_properties(context);
    properties.insert("newsCategory".into(), json!(category));
    properties.insert(
        "locationType".into(),
        json!("crypto-derivatives-positioning"),
    );
    properties.insert("isEventLocation".into(), json!(false));
    properties.insert(
        "dataCredit".into(),
        json!("Data: Edge or Not — https://edgeornot.com"),
    );
    properties.insert("licenseName".into(), json!("CC BY 4.0"));
    let mut related_layers = context.related_layers.clone();
    for layer in [
        "earth.deribit-bitcoin-perpetual",
        "earth.deribit-ethereum-perpetual",
        "earth.kraken-crypto-perpetuals",
        "earth.okx-crypto-swap-liquidity",
    ] {
        if !related_layers.iter().any(|existing| existing == layer) {
            related_layers.push(layer.to_owned());
        }
    }
    properties.insert("relatedLayers".into(), json!(related_layers));
    properties
}

/// Parse Edge or Not's aggregated Binance/Bybit liquidation intelligence.
pub fn parse_edge_crypto_liquidations(
    payload: &Value,
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
) -> Vec<GeoEntity> {
    if limit == 0 {
        return vec![];
    }
    let timestamp = millis(payload.get("updated")).unwrap_or_else(Utc::now);
    let total = payload.get("total").and_then(Value::as_object);
    let long_usd = total
        .and_then(|value| number(value.get("long")))
        .unwrap_or(0.0);
    let short_usd = total
        .and_then(|value| number(value.get("short")))
        .unwrap_or(0.0);
    let combined = long_usd + short_usd;
    if combined <= 0.0 {
        return vec![];
    }
    let long_share = long_usd / combined;
    let liquidation_count = payload.get("count").and_then(Value::as_i64);
    let state = if long_share >= 0.65 {
        "long-liquidation-flush"
    } else if long_share <= 0.35 {
        "short-liquidation-squeeze"
    } else if combined >= 100_000_000.0 {
        "elevated-liquidation-stress"
    } else {
        "balanced-liquidation-pressure"
    };
    let biggest = payload
        .get("biggest")
        .and_then(Value::as_array)
        .and_then(|rows| rows.first());
    let mut entities = Vec::new();
    let mut aggregate = entity_with_context(
        "edge-crypto-liquidations-market".to_owned(),
        plugin_id,
        context,
        timestamp,
        "Crypto Liquidation Pressure".to_owned(),
    );
    let mut properties = base_properties(context, "crypto-liquidations");
    properties.insert(
        "market".into(),
        json!("Binance and Bybit perpetual liquidations"),
    );
    properties.insert("windowHours".into(), json!(number(payload.get("hours"))));
    properties.insert("longLiquidationsUsd".into(), json!(round2(long_usd)));
    properties.insert("shortLiquidationsUsd".into(), json!(round2(short_usd)));
    properties.insert("totalLiquidationsUsd".into(), json!(round2(combined)));
    properties.insert("longLiquidationShare".into(), json!(long_share));
    properties.insert("liquidationCount".into(), json!(liquidation_count));
    properties.insert(
        "largestLiquidationUsd".into(),
        json!(biggest.and_then(|row| number(row.get("usd")))),
    );
    properties.insert(
        "largestLiquidationCoin".into(),
        json!(biggest.and_then(|row| text(row.get("coin")))),
    );
    properties.insert(
        "largestLiquidationSide".into(),
        json!(biggest.and_then(|row| text(row.get("side")))),
    );
    properties.insert("liquidationState".into(), json!(state));
    properties.insert("keyLevels".into(), json!([
        {"type":"long-liquidations","label":"24-hour long liquidations","value":round2(long_usd),"unit":"USD"},
        {"type":"short-liquidations","label":"24-hour short liquidations","value":round2(short_usd),"unit":"USD"},
        {"type":"total-liquidations","label":"24-hour total liquidations","value":round2(combined),"unit":"USD"}
    ]));
    properties.insert("marketStructureAnalysis".into(), json!({
        "alias":"MSA",
        "scope":"24-hour Binance/Bybit forced liquidation balance",
        "trendState":state,
        "supportLevel":round2(short_usd),
        "resistanceLevel":round2(long_usd),
        "longLiquidationShare":long_share,
        "interpretation":"Long-dominant liquidations mark leveraged-long flushes and potential capitulation; short-dominant liquidations mark squeeze pressure. These are forced-flow aggregates, not proof that the move is complete."
    }));
    properties.insert(
        "correlationKeys".into(),
        json!([
            "crypto",
            "liquidations",
            "leverage",
            "market-microstructure"
        ]),
    );
    aggregate.properties = properties;
    entities.push(aggregate);

    let mut coins = payload
        .get("coins")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    coins.sort_by(|left, right| {
        let left_total =
            number(left.get("long")).unwrap_or(0.0) + number(left.get("short")).unwrap_or(0.0);
        let right_total =
            number(right.get("long")).unwrap_or(0.0) + number(right.get("short")).unwrap_or(0.0);
        right_total.total_cmp(&left_total)
    });
    for row in coins.into_iter().take(limit.saturating_sub(1)) {
        let Some(coin) = text(row.get("coin")) else {
            continue;
        };
        let long = number(row.get("long")).unwrap_or(0.0);
        let short = number(row.get("short")).unwrap_or(0.0);
        let coin_total = long + short;
        if coin_total <= 0.0 {
            continue;
        }
        let share = long / coin_total;
        let coin_state = if share >= 0.65 {
            "long-liquidation-cascade"
        } else if share <= 0.35 {
            "short-liquidation-cascade"
        } else {
            "balanced-coin-liquidations"
        };
        let mut entity = entity_with_context(
            format!("edge-liquidations-{}", coin.to_ascii_lowercase()),
            plugin_id,
            context,
            timestamp,
            format!("{coin} Liquidation Pressure"),
        );
        let mut properties = base_properties(context, "crypto-liquidations");
        properties.insert(
            "market".into(),
            json!("Binance and Bybit perpetual liquidations"),
        );
        properties.insert("asset".into(), json!(coin));
        properties.insert("longLiquidationsUsd".into(), json!(round2(long)));
        properties.insert("shortLiquidationsUsd".into(), json!(round2(short)));
        properties.insert("totalLiquidationsUsd".into(), json!(round2(coin_total)));
        properties.insert("longLiquidationShare".into(), json!(share));
        properties.insert(
            "liquidationCount".into(),
            json!(row.get("n").and_then(Value::as_i64)),
        );
        properties.insert("liquidationState".into(), json!(coin_state));
        properties.insert("keyLevels".into(), json!([
            {"type":"long-liquidations","label":"24-hour long liquidations","value":round2(long),"unit":"USD"},
            {"type":"short-liquidations","label":"24-hour short liquidations","value":round2(short),"unit":"USD"}
        ]));
        properties.insert("marketStructureAnalysis".into(), json!({
            "alias":"MSA",
            "scope":"asset-level forced liquidation balance",
            "trendState":coin_state,
            "supportLevel":round2(short),
            "resistanceLevel":round2(long),
            "longLiquidationShare":share,
            "interpretation":"Asset-level liquidation dominance highlights where leverage is being forcibly removed; compare with funding, open interest, order-book depth, and price key levels before inferring reversal."
        }));
        properties.insert(
            "correlationKeys".into(),
            json!([
                "crypto",
                "liquidations",
                "leverage",
                format!("asset:{}", coin.to_ascii_lowercase()),
                format!("ticker:{}", coin.to_ascii_lowercase())
            ]),
        );
        entity.properties = properties;
        entities.push(entity);
    }
    entities
}

/// Parse Edge or Not cross-exchange funding-rate arbitrage pairs.
pub fn parse_edge_funding_arbitrage(
    payload: &Value,
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
) -> Vec<GeoEntity> {
    if limit == 0 {
        return vec![];
    }
    let timestamp = millis(payload.get("updated")).unwrap_or_else(Utc::now);
    let mut pairs = payload
        .get("pairs")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    pairs.sort_by(|left, right| {
        number(right.get("spread8"))
            .unwrap_or(0.0)
            .total_cmp(&number(left.get("spread8")).unwrap_or(0.0))
    });
    if pairs.is_empty() {
        return vec![];
    }
    let max_spread = pairs
        .iter()
        .filter_map(|row| number(row.get("spread8")))
        .fold(0.0, f64::max);
    let state = if max_spread >= 0.01 {
        "severe-cross-exchange-funding-dislocation"
    } else if max_spread >= 0.005 {
        "elevated-cross-exchange-funding-dislocation"
    } else {
        "normal-cross-exchange-funding"
    };
    let mut entities = Vec::new();
    let mut aggregate = entity_with_context(
        "edge-funding-arbitrage-market".to_owned(),
        plugin_id,
        context,
        timestamp,
        "Cross-Exchange Funding Arbitrage".to_owned(),
    );
    let mut properties = base_properties(context, "crypto-funding-arbitrage");
    properties.insert(
        "market".into(),
        json!("Binance/Bybit/OKX/BingX perpetual funding"),
    );
    properties.insert("pairCount".into(), json!(pairs.len()));
    properties.insert("maxSpread8h".into(), json!(max_spread));
    properties.insert("maxSpread8hPct".into(), json!(round2(max_spread * 100.0)));
    properties.insert("fundingArbitrageState".into(), json!(state));
    properties.insert("keyLevels".into(), json!([
        {"type":"max-funding-spread","label":"Largest 8h-normalized funding spread","value":round2(max_spread * 100.0),"unit":"percent"},
        {"type":"pair-count","label":"Arbitrage pair count","value":pairs.len(),"unit":"markets"}
    ]));
    properties.insert("marketStructureAnalysis".into(), json!({
        "alias":"MSA",
        "scope":"cross-exchange perpetual funding spreads",
        "trendState":state,
        "supportLevel":0.0,
        "resistanceLevel":round2(max_spread * 100.0),
        "interpretation":"Funding-spread opportunities require simultaneous execution, borrow/transfer feasibility, fees, margin, and counterparty risk; raw spread is not free yield."
    }));
    properties.insert(
        "correlationKeys".into(),
        json!(["crypto", "funding-rate", "arbitrage", "perpetual-futures"]),
    );
    aggregate.properties = properties;
    entities.push(aggregate);

    for row in pairs.into_iter().take(limit.saturating_sub(1)) {
        let Some(coin) = text(row.get("coin")) else {
            continue;
        };
        let spread8 = number(row.get("spread8")).unwrap_or(0.0);
        let spread_apr = number(row.get("spread_apr"));
        let short_ex = text(row.get("short_ex")).unwrap_or("unknown");
        let long_ex = text(row.get("long_ex")).unwrap_or("unknown");
        let fees = number(row.get("fees"));
        let payback_days = number(row.get("payback_days"));
        let turnover = number(row.get("min_turnover"));
        let pair_state = if spread8 >= 0.01 {
            "severe-funding-dislocation"
        } else if spread8 >= 0.005 {
            "elevated-funding-dislocation"
        } else {
            "normal-funding-spread"
        };
        let legs = row.get("legs").and_then(Value::as_object);
        let short_rate8 = legs
            .and_then(|legs| legs.get(short_ex))
            .and_then(|leg| number(leg.get("rate8")));
        let long_rate8 = legs
            .and_then(|legs| legs.get(long_ex))
            .and_then(|leg| number(leg.get("rate8")));
        let mut entity = entity_with_context(
            format!("edge-funding-{}", coin.to_ascii_lowercase()),
            plugin_id,
            context,
            timestamp,
            format!("{coin} Funding Arbitrage"),
        );
        let mut properties = base_properties(context, "crypto-funding-arbitrage");
        properties.insert("market".into(), json!("cross-exchange perpetual funding"));
        properties.insert("asset".into(), json!(coin));
        properties.insert("shortExchange".into(), json!(short_ex));
        properties.insert("longExchange".into(), json!(long_ex));
        properties.insert("spread8h".into(), json!(spread8));
        properties.insert("spread8hPct".into(), json!(round2(spread8 * 100.0)));
        properties.insert("spreadAnnualized".into(), json!(spread_apr));
        properties.insert(
            "spreadAnnualizedPct".into(),
            json!(spread_apr.map(|value| value * 100.0)),
        );
        properties.insert("roundTripFees".into(), json!(fees));
        properties.insert("paybackDays".into(), json!(payback_days));
        properties.insert("minimumTurnoverUsd".into(), json!(turnover));
        properties.insert("shortVenueRate8h".into(), json!(short_rate8));
        properties.insert("longVenueRate8h".into(), json!(long_rate8));
        properties.insert("fundingArbitrageState".into(), json!(pair_state));
        properties.insert("keyLevels".into(), json!([
            {"type":"funding-spread","label":"8h-normalized funding spread","value":round2(spread8 * 100.0),"unit":"percent"},
            {"type":"roundtrip-fees","label":"Estimated round-trip fees","value":fees.map(|value| value * 100.0),"unit":"percent"},
            {"type":"payback","label":"Estimated fee payback","value":payback_days,"unit":"days"}
        ]));
        properties.insert("marketStructureAnalysis".into(), json!({
            "alias":"MSA",
            "scope":"single-coin cross-exchange perpetual funding spread",
            "trendState":pair_state,
            "supportLevel":fees.map(|value| value * 100.0),
            "resistanceLevel":round2(spread8 * 100.0),
            "spread8hPct":round2(spread8 * 100.0),
            "paybackDays":payback_days,
            "interpretation":"The named long/short venues are the spread legs supplied by the source. Profitability depends on execution quality, margin requirements, transfer constraints, funding persistence, and whether the spread exceeds estimated round-trip fees."
        }));
        properties.insert(
            "correlationKeys".into(),
            json!([
                "crypto",
                "funding-rate",
                "arbitrage",
                format!("asset:{}", coin.to_ascii_lowercase()),
                format!("ticker:{}", coin.to_ascii_lowercase())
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

    fn context() -> SourceContext {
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
    fn parses_liquidation_balance() {
        let payload = json!({"updated":1794965124236i64,"hours":24,"total":{"long":80.0,"short":20.0},"count":10,"coins":[{"coin":"BTC","long":70.0,"short":10.0,"n":5}],"biggest":[{"coin":"BTC","side":"long","usd":50.0}]});
        let entities = parse_edge_crypto_liquidations(&payload, "test.edge", &context(), 2);
        assert_eq!(entities.len(), 2);
        assert_eq!(
            entities[0].properties["liquidationState"],
            json!("long-liquidation-flush")
        );
        assert_eq!(entities[1].properties["asset"], json!("BTC"));
    }

    #[test]
    fn parses_funding_arbitrage() {
        let payload = json!({"updated":1795266940000i64,"pairs":[{"coin":"BTC","short_ex":"Binance","long_ex":"Bybit","spread8":0.012,"spread_apr":13.14,"fees":0.002,"payback_days":0.05,"min_turnover":1000.0,"legs":{"Binance":{"rate8":0.01},"Bybit":{"rate8":-0.002}}}]});
        let entities = parse_edge_funding_arbitrage(&payload, "test.edge", &context(), 2);
        assert_eq!(entities.len(), 2);
        assert_eq!(
            entities[0].properties["fundingArbitrageState"],
            json!("severe-cross-exchange-funding-dislocation")
        );
        assert_eq!(entities[1].properties["spread8hPct"], json!(1.2));
    }
}
