# US Dollar Index Premarket Momentum

WorldWideView Rust data-source package for `earth.premarket-dx-y-nyb`.

Premarket tactical momentum for the US Dollar Index: gap versus prior close, premarket VWAP, high/low, volume, 5/20-bar momentum, session state, and data freshness derived from Yahoo Finance 5-minute pre/post-market bars. The direct dollar reference for testing whether overnight metals/commodity moves are weak-dollar momentum or independent defensive flow.

- Upstream: https://finance.yahoo.com/quote/DX-Y.NYB
- Runtime contract: `plugin.json`
- Format adapter: `yahoo-premarket-momentum`
- Poll interval: 300000 ms

No credentials are committed here. This source is read-only market context; it
never places trades and must be validated against liquidity, catalyst, and
option-chain pricing before use.
