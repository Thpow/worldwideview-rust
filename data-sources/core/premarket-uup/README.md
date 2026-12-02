# UUP Dollar Bull ETF Premarket Momentum

WorldWideView Rust data-source package for `earth.premarket-uup`.

Premarket tactical momentum for the dollar bull ETF: gap versus prior close, premarket VWAP, high/low, volume, 5/20-bar momentum, session state, and data freshness derived from Yahoo Finance 5-minute pre/post-market bars. The dollar-control reference for testing whether metals/commodity moves are weak-dollar momentum or independent defensive flow.

- Upstream: https://finance.yahoo.com/quote/UUP
- Runtime contract: `plugin.json`
- Format adapter: `yahoo-premarket-momentum`
- Poll interval: 300000 ms

No credentials are committed here. This source is read-only market context; it
never places trades and must be validated against liquidity, catalyst, and
option-chain pricing before use.
