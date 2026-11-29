# Cboe Volatility Term Structure

WorldWideView Rust data-source package for `earth.cboe-volatility-term-structure`.

Official Cboe end-of-day volatility-index intelligence across VIX, VIX9D, VIX3M, VVIX, VXN, VXD, and SKEW with term-structure state, volatility regimes, momentum, moving averages, rolling support/resistance key levels, MSA, and options-trading correlations.

- Upstream: https://www.cboe.com/tradable_products/vix/vix_historical_data
- Runtime contract: `plugin.json`
- Format adapter: `cboe-volatility-term-structure`
- Poll interval: 21600000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
