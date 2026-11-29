# US Northeast Heating-Demand Weather Forecast

WorldWideView Rust data-source package for `earth.nws-northeast-heating-weather`.

National Weather Service seven-day forecast for the New York/Northeast heating-demand hub with freeze, heating-degree implications, natural-gas, power and transportation-disruption correlations.

- Upstream: https://www.weather.gov/
- Runtime contract: `plugin.json`
- Format adapter: `nws-weather`
- Poll interval: 1800000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
