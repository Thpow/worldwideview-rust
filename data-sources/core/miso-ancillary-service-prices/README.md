# MISO Ancillary Service Prices

WorldWideView Rust data-source package for `earth.miso-ancillary-service-prices`.

Official MISO real-time five-minute ancillary-service market clearing prices by reserve zone, including regulation, spinning, supplemental, short-term, ramp-up, and ramp-down reserves with cross-zone scarcity key levels and market-structure analysis for power and gas trading.

- Upstream: https://www.misoenergy.org/markets-and-operations/rtdataapis/
- Runtime contract: `plugin.json`
- Format adapter: `miso-ancillary-prices`
- Poll interval: 300000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
