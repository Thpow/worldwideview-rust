# Cross-Exchange Funding Arbitrage

WorldWideView Rust data-source package for `earth.edge-funding-arbitrage`.

Edge or Not cross-exchange perpetual funding spreads across Binance, Bybit, OKX, and BingX: normalized 8h spreads, annualized carry, fees, payback periods, turnover, key levels, MSA, and execution-risk context. Data: Edge or Not.

- Upstream: https://edgeornot.com
- Runtime contract: `plugin.json`
- Format adapter: `edge-funding-arbitrage`
- Poll interval: 30000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
