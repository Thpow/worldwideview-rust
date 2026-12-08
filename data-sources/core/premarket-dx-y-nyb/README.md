# US Dollar Index Premarket Momentum

WorldWideView Rust data-source package for `earth.premarket-dx-y-nyb`.

Premarket tactical momentum for the US Dollar Index: gap versus prior close, premarket VWAP, high/low, volume, 5/20-bar momentum, session state, and data freshness derived from Yahoo Finance 5-minute pre/post-market bars. The direct dollar reference for testing whether overnight metals/commodity moves are weak-dollar momentum or independent defensive flow.

- Upstream: https://finance.yahoo.com/quote/DX-Y.NYB
- Runtime contract: `plugin.json`
- Format adapter: `yahoo-premarket-momentum`
- Poll interval: 300000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
