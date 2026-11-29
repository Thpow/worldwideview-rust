# NOAA Los Angeles Port Water Level

WorldWideView Rust data-source package for `earth.noaa-water-losangeles`.

Live NOAA water-level observations at Los Angeles for San Pedro Bay port operations, coastal flooding, shipping access and logistics risk.

- Upstream: https://tidesandcurrents.noaa.gov/
- Runtime contract: `plugin.json`
- Format adapter: `noaa-coops`
- Poll interval: 300000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
