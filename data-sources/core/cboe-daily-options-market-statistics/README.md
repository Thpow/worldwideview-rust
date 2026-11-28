# Cboe Daily Options Market Statistics

WorldWideView Rust data-source package for `earth.cboe-daily-options-market-statistics`.

Official Cboe daily options market statistics covering total/index/ETF/equity market segments and major index products, including call/put/total volume and open interest, product-level positioning ratios, market-wide put/call ratios, key thresholds, and market-structure analysis.

- Upstream: https://www.cboe.com/markets/us/options/market-statistics/
- Runtime contract: `plugin.json`
- Format adapter: `cboe-daily-options-statistics`
- Poll interval: 21600000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
