# Hormuz Crude Oil Tankers

WorldWideView Rust data-source package for `earth.hormuz-crude-oil-tankers`.

Live crude-oil tankers around the Persian Gulf, Gulf of Oman, and Strait of Hormuz with positions, speed, course, destination, flag, and energy-logistics correlations.

- Upstream: https://hormuz.data-tracking.net/
- Runtime contract: `plugin.json`
- Format adapter: `json-mapped`
- Poll interval: 300000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
