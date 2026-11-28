# NYISO Zonal Load Forecast

WorldWideView Rust data-source package for `earth.nyiso-load-forecast`.

Official NYISO hourly zonal load forecast for all New York power zones and system total with peak/trough timing, hourly ramps, key levels, and market-structure analysis for power, gas, congestion, and scarcity trading.

- Upstream: https://mis.nyiso.com/public/P-7list.htm
- Runtime contract: `plugin.json`
- Format adapter: `nyiso-load-forecast`
- Poll interval: 900000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
