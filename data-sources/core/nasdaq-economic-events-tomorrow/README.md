# Nasdaq Economic Events Tomorrow

WorldWideView Rust data-source package for `earth.nasdaq-economic-events-tomorrow`.

Global macroeconomic events scheduled tomorrow with GMT timing, consensus, actual/previous values, surprise framing, MSA, and cross-asset correlations.

- Upstream: https://www.nasdaq.com/market-activity
- Runtime contract: `plugin.json`
- Format adapter: `nasdaq-calendar`
- Poll interval: 3600000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
