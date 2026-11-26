# Smithsonian Weekly Volcanic Activity

WorldWideView Rust data-source package for `earth.smithsonian-volcanic-activity`.

Weekly volcanic unrest and eruption reports with coordinates from the Smithsonian Global Volcanism Program and USGS.

- Upstream: https://volcano.si.edu/reports_weekly.cfm
- Runtime contract: `plugin.json`
- Format adapter: `georss`
- Poll interval: 86400000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
