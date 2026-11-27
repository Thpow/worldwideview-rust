# CFTC Natural Gas Futures Positioning

WorldWideView Rust data-source package for `earth.cftc-naturalgas-positioning`.

Weekly CFTC futures-only commitments-of-traders positioning for HENRY HUB -, HENRY HUB LAST DAY FIN -, HENRY HUB PENULTIMATE NAT GAS - contracts: open interest plus speculative/commercial long-short-net positioning for cross-asset correlation.

- Upstream: https://www.cftc.gov/MarketReports/CommitmentsofTraders/index.htm
- Runtime contract: `plugin.json`
- Format adapter: `cftc-cot-socrata`
- Poll interval: 21600000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
