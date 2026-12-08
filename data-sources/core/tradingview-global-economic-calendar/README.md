# TradingView Global Economic Calendar

WorldWideView Rust data-source package for `earth.tradingview-global-economic-calendar`.

European, Japanese, Chinese, UK, Canadian, and Australian macroeconomic calendar from TradingView with scheduled UTC timing, consensus, actual, and surprise normalization for ex-US catalyst correlation.

- Upstream: https://www.tradingview.com/economic-calendar/
- Runtime contract: `plugin.json`
- Format adapter: `tradingview-economic-calendar`
- Poll interval: 300000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
