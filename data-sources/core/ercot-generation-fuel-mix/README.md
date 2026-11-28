# ERCOT Texas Generation Fuel Mix

WorldWideView Rust data-source package for `earth.ercot-generation-fuel-mix`.

Official ERCOT five-minute generation output by fuel type with wind/solar/gas/storage output, monthly capacity utilization, operating-day key levels, output shares, and market-structure analysis for Texas power and natural-gas trading.

- Upstream: https://www.ercot.com/gridinfo/fuelmix
- Runtime contract: `plugin.json`
- Format adapter: `ercot-fuel-mix`
- Poll interval: 300000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
