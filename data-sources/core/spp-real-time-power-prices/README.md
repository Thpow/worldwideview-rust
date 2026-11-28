# SPP Energy Hub Prices

WorldWideView Rust data-source package for `earth.spp-real-time-power-prices`.

Official Southwest Power Pool real-time five-minute hub and seam-interface electricity prices, including loss/congestion/energy components, north-south hub spreads, ERCOT and MISO seam divergence, spatial key levels, and market-structure analysis for Plains power and natural-gas trading.

- Upstream: https://portal.spp.org/pages/rtbm-lmp-by-location
- Runtime contract: `plugin.json`
- Format adapter: `spp-realtime-prices`
- Poll interval: 300000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
