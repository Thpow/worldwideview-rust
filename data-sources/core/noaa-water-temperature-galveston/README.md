# NOAA Galveston Houston Ship Channel Water Temperature

WorldWideView Rust data-source package for `earth.noaa-water-temperature-galveston`.

Live NOAA water temperature observations at Galveston Houston Ship Channel for water temperature affecting port biology, fog formation, storm intensity and coastal operations, with exact station coordinates, quality flags, MSA and shipping correlations.

- Upstream: https://tidesandcurrents.noaa.gov/
- Runtime contract: `plugin.json`
- Format adapter: `noaa-coops`
- Poll interval: 300000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
