# Nasdaq Trader Current Headlines

WorldWideView Rust data-source package for `earth.nasdaq-current-headlines`.

Official Nasdaq Trader operational, market-data, connectivity, corporate-action, technical-alert, and market-notice headlines with alert metadata and equity/options microstructure correlations.

- Upstream: https://www.nasdaqtrader.com/Trader.aspx
- Runtime contract: `plugin.json`
- Format adapter: `nasdaq-trader-rss`
- Poll interval: 300000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
