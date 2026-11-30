# SOXL Direxion Daily Semiconductor Bull 3X ETF Key Levels

WorldWideView Rust data-source package for `earth.keylevels-semiconductor-bull-soxl`.

Daily market key levels for SOXL: moving averages (MSA), market-structure trend, 20-day and 52-week support/resistance, ATR, volatility, volume context, and pivot levels derived from one year of Yahoo Finance daily bars.

- Upstream: https://finance.yahoo.com/quote/SOXL
- Runtime contract: `plugin.json`
- Format adapter: `yahoo-chart-levels`
- Poll interval: 900000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
