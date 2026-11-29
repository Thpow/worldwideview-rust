# FRED US Nonfarm Business Unit Labor Costs

WorldWideView Rust data-source package for `earth.fred-prs85006092`.

Official FRED PRS85006092 series for fred us nonfarm business unit labor costs with latest observation, momentum, moving averages, rolling support/resistance key levels, MSA-style macro trend metadata, and trading-correlation keys.

- Upstream: https://fred.stlouisfed.org/series/PRS85006092
- Runtime contract: `plugin.json`
- Format adapter: `fred-series`
- Poll interval: 21600000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
