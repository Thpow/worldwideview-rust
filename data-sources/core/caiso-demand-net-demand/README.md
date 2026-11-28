# CAISO Demand and Net Demand

WorldWideView Rust data-source package for `earth.caiso-demand-net-demand`.

Official CAISO five-minute current demand and net demand with hour-ahead forecast error, renewable demand reduction, demand response, duck-curve ramps, operating-day key levels, and market-structure analysis for California power and natural-gas trading.

- Upstream: https://www.caiso.com/todays-outlook/demand
- Runtime contract: `plugin.json`
- Format adapter: `caiso-net-demand`
- Poll interval: 300000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
