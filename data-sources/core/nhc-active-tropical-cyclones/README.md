# NHC Active Tropical Cyclones

WorldWideView Rust data-source package for `earth.nhc-active-tropical-cyclones`.

Currently active Atlantic and Pacific tropical cyclones from the National Hurricane Center with classification, intensity, pressure, movement, exact position, and advisory-product metadata.

- Upstream: https://www.nhc.noaa.gov/
- Runtime contract: `plugin.json`
- Format adapter: `json-mapped`
- Poll interval: 300000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
