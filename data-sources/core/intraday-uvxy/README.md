# UVXY Ultra VIX Short-Term Futures ETF Intraday Momentum

WorldWideView Rust data-source package for `earth.intraday-uvxy`.

Intraday tactical momentum for Ultra VIX Short-Term Futures ETF: first-30-minute opening range, VWAP, same-time relative volume versus five days, 5/20-bar momentum, intraday moving averages, session high/low, and regular-hours data freshness derived from Yahoo Finance 5-minute bars.

- Upstream: https://finance.yahoo.com/quote/UVXY
- Runtime contract: `plugin.json`
- Format adapter: `yahoo-intraday-momentum`
- Poll interval: 300000 ms

No credentials are committed here. This source is read-only market context; it
never places trades and must be validated against liquidity, catalyst, and
option-chain pricing before use.
