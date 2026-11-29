# NY/NJ Truck Planning Index

WorldWideView Rust data-source package for `earth.new-york-new-jersey-truck-planning-index`.

Monthly truck planning-time index for New York/New Jersey, measuring highway reliability and port-area trucking friction relevant to importers and retailers.

- Upstream: https://the-dwell.com/
- Runtime contract: `plugin.json`
- Format adapter: `dwell-port-logistics`
- Poll interval: 3600000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
