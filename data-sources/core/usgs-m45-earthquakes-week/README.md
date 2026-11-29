# USGS M4.5+ Earthquakes Week

WorldWideView Rust data-source package for `earth.usgs-m45-earthquakes-week`.

Magnitude 4.5+ earthquakes worldwide in the latest week from USGS, including exact epicenters, tsunami flags, significance, and infrastructure-risk correlations.

- Upstream: https://earthquake.usgs.gov/
- Runtime contract: `plugin.json`
- Format adapter: `geojson`
- Poll interval: 300000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
