# NOAA NDBC Western Hawaii - 205 NM SW of Honolulu, HI Marine Conditions

WorldWideView Rust data-source package for `earth.ndbc-51003-marine`.

Live NOAA buoy 51003 wind, gust, wave, pressure, air-temperature and sea-temperature observations at WESTERN HAWAII - 205 NM SW of Honolulu, HI for offshore energy, shipping, port-approach, hurricane, fisheries and insurance-risk correlation.

- Upstream: https://www.ndbc.noaa.gov/
- Runtime contract: `plugin.json`
- Format adapter: `ndbc-realtime`
- Poll interval: 300000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
