# MISO Regional Directional Transfer

WorldWideView Rust data-source package for `earth.miso-regional-directional-transfer`.

Official MISO real-time North/South regional directional transfer flow with directional limits, utilization, headroom, ramp rates, key levels, and market-structure analysis for internal power-congestion and spread trading.

- Upstream: https://www.misoenergy.org/markets-and-operations/rtdataapis/
- Runtime contract: `plugin.json`
- Format adapter: `miso-regional-transfer`
- Poll interval: 300000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
