# WRI Global Power Plants

WorldWideView Rust data-source package for `earth.wri-power-plants`.

Global power plants with capacity, fuel, owner, and generation metadata from the World Resources Institute database mirror.

- Upstream: https://github.com/wri/global-power-plant-database
- Runtime contract: `plugin.json`
- Format adapter: `csv`
- Poll interval: 604800000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
