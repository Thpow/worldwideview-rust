# Finland Live Freight and Passenger Trains

WorldWideView Rust data-source package for `earth.digitraffic-live-trains`.

Live train positions across the Finnish rail network from Digitraffic, including train number, speed, timestamp, and GPS accuracy.

- Upstream: https://www.digitraffic.fi/en/railway-traffic/
- Runtime contract: `plugin.json`
- Format adapter: `geojson`
- Poll interval: 30000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
