# UVXY Ultra VIX Short-Term Futures ETF Intraday Momentum

WorldWideView Rust data-source package for `earth.intraday-uvxy`.

Intraday tactical momentum for Ultra VIX Short-Term Futures ETF: first-30-minute opening range, VWAP, same-time relative volume versus five days, 5/20-bar momentum, intraday moving averages, session high/low, and regular-hours data freshness derived from Yahoo Finance 5-minute bars.

- Upstream: https://finance.yahoo.com/quote/UVXY
- Runtime contract: `plugin.json`
- Format adapter: `yahoo-intraday-momentum`
- Poll interval: 300000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
