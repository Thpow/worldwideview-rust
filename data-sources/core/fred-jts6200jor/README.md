# FRED Health Care and Social Assistance Job Openings Rate

WorldWideView Rust data-source package for `earth.fred-jts6200jor`.

Official FRED JTS6200JOR series for fred health care and social assistance job openings rate with latest observation, momentum, moving averages, rolling support/resistance key levels, MSA-style macro trend metadata, and trading-correlation keys.

- Upstream: https://fred.stlouisfed.org/series/JTS6200JOR
- Runtime contract: `plugin.json`
- Format adapter: `fred-series`
- Poll interval: 21600000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
