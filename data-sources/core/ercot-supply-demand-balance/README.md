# ERCOT Texas Supply-Demand Balance

WorldWideView Rust data-source package for `earth.ercot-supply-demand-balance`.

Official ERCOT five-minute demand, committed capacity, reserve margin, and seven-day hourly supply-demand forecast with scarcity state, forward reserve floors, demand key levels, and market-structure analysis for power and gas trading.

- Upstream: https://www.ercot.com/gridinfo/supply-demand
- Runtime contract: `plugin.json`
- Format adapter: `ercot-supply-demand`
- Poll interval: 300000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
