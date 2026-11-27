# CFTC Nasdaq 100 Futures+Options Positioning

WorldWideView Rust data-source package for `earth.cftc-combined-nasdaq-positioning`.

Weekly CFTC futures-plus-options commitments-of-traders positioning for NASDAQ MINI -, NASDAQ-100 Consolidated, MICRO E-MINI NASDAQ-100 contracts: open interest plus speculative/commercial long-short-net positioning for cross-asset correlation.

- Upstream: https://www.cftc.gov/MarketReports/CommitmentsofTraders/index.htm
- Runtime contract: `plugin.json`
- Format adapter: `cftc-cot-socrata`
- Poll interval: 21600000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
