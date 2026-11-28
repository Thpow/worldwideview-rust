# EIA Weekly Natural Gas Storage

WorldWideView Rust data-source package for `earth.eia-weekly-natural-gas-storage`.

Official EIA Weekly Natural Gas Storage Report observations by Lower-48 and regional storage geography, including current stocks, prior-week/year-ago/five-year-average levels, net injections or withdrawals, implied flows, storage surpluses/deficits, key levels, and market-structure analysis for natural-gas trading correlation.

- Upstream: https://ir.eia.gov/ngs/ngs.html
- Runtime contract: `plugin.json`
- Format adapter: `eia-natural-gas-storage`
- Poll interval: 21600000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
