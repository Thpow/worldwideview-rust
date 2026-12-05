# FRED State and Local Government Management Professional and Related Occupations Total Compensation Employment Cost Index

WorldWideView Rust data-source package for `earth.fred-ciu3010000100000i`.

Official FRED CIU3010000100000I series for fred state and local government management professional and related occupations total compensation employment cost index with latest observation, momentum, moving averages, rolling support/resistance key levels, MSA-style macro trend metadata, and trading-correlation keys.

- Upstream: https://fred.stlouisfed.org/series/CIU3010000100000I
- Runtime contract: `plugin.json`
- Format adapter: `fred-series`
- Poll interval: 21600000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
