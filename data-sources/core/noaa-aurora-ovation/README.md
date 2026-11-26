# NOAA Aurora Ovation

WorldWideView Rust data-source package for `earth.noaa-aurora-ovation`.

NOAA SWPC OVATION auroral oval probability/intensity grid sampled as point entities.

- Upstream: https://www.swpc.noaa.gov/products/aurora-30-minute-forecast
- Runtime contract: `plugin.json`
- Format adapter: `json`
- Poll interval: 300000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
