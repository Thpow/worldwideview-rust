# Kalshi December 2026 Fed Rate Markets

WorldWideView Rust data-source package for `earth.kalshi-dec2026-fed-rate-markets`.

Live regulated probabilities for the December 2026 FOMC rate decision, with yes/no pricing, liquidity, open interest, key probability levels, and payroll-reaction context.

- Upstream: https://api.elections.kalshi.com/trade-api
- Runtime contract: `plugin.json`
- Format adapter: `kalshi-markets`
- Poll interval: 300000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
