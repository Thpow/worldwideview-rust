# UVXY Ultra VIX Short-Term Futures ETF Premarket Momentum

WorldWideView Rust data-source package for `earth.premarket-uvxy`.

Premarket tactical momentum for Ultra VIX Short-Term Futures ETF: gap versus prior close, premarket VWAP, high/low, volume, 5/20-bar momentum, session state, and data freshness derived from Yahoo Finance 5-minute pre/post-market bars.

- Upstream: https://finance.yahoo.com/quote/UVXY
- Runtime contract: `plugin.json`
- Format adapter: `yahoo-premarket-momentum`
- Poll interval: 300000 ms

No credentials are committed here. This source is read-only market context; it
never places trades and must be validated against liquidity, catalyst, and
option-chain pricing before use.
