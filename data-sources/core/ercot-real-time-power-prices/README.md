# ERCOT Texas Energy Hub Prices

WorldWideView Rust data-source package for `earth.ercot-real-time-power-prices`.

Official ERCOT real-time fifteen-minute hub electricity settlement prices across Texas trading hubs, including hub-average benchmarks, cross-hub congestion spreads, negative-price renewable stress, operating-day key levels, volatility, and market-structure analysis for US energy trading.

- Upstream: https://www.ercot.com/marketinfo/prices
- Runtime contract: `plugin.json`
- Format adapter: `ercot-realtime-prices`
- Poll interval: 300000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
