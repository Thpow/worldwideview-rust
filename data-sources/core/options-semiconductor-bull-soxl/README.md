# SOXL Direxion Daily Semiconductor Bull 3X ETF Options Positioning

WorldWideView Rust data-source package for `earth.options-semiconductor-bull-soxl`.

Nearest-expiry options positioning for SOXL: open-interest support/resistance, max pain, put/call ratios, ATM implied volatility, expected move, and options key levels for market-structure analysis (MSA).

- Upstream: https://finance.yahoo.com/quote/SOXL/options/
- Runtime contract: `plugin.json`
- Format adapter: `yahoo-options`
- Poll interval: 1800000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
