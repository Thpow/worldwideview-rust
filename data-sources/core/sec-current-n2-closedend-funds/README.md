# SEC Current N-2 Closed-End Fund Filings

WorldWideView Rust data-source package for `earth.sec-current-n2-closedend-funds`.

Near-real-time SEC EDGAR closed-end fund registration filings for investment-product supply, income funds, leverage, discounts, and asset-management correlation.

- Upstream: https://www.sec.gov/edgar/search/
- Runtime contract: `plugin.json`
- Format adapter: `sec-current-filings-atom`
- Poll interval: 3600000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
