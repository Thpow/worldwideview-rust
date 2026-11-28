# MISO Net Scheduled Interchange

WorldWideView Rust data-source package for `earth.miso-net-scheduled-interchange`.

Official MISO five-minute net scheduled interchange by external market seam and system aggregate, with flow momentum, volatility, zero-crossing, key-level, and market-structure analysis for cross-market power-spread trading.

- Upstream: https://www.misoenergy.org/markets-and-operations/rtdataapis/
- Runtime contract: `plugin.json`
- Format adapter: `miso-scheduled-interchange`
- Poll interval: 300000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
