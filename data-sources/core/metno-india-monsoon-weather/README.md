# India Monsoon Crop Weather Forecast

WorldWideView Rust data-source package for `earth.metno-india-monsoon-weather`.

MET Norway forecast for Maharashtra/India monsoon crop production with extreme heat, rainfall, flood/drought, rice/cotton/sugar and energy-demand correlations.

- Upstream: https://www.met.no/en/free-meteorological-data
- Runtime contract: `plugin.json`
- Format adapter: `metno-weather`
- Poll interval: 3600000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
