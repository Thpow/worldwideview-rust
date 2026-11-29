# Treasury Cash-Basis Debt Adjustments

WorldWideView Rust data-source package for `earth.treasury-dts-cash-basis-adjustments`.

Daily adjustment of Treasury public-debt transactions to cash-basis financing with official same-day/month/fiscal-year amounts, liquidity key levels, MSA, and fiscal-flow correlations.

- Upstream: https://api.fiscaldata.treasury.gov/services/api/fiscal_service/v1/accounting
- Runtime contract: `plugin.json`
- Format adapter: `treasury-fiscal`
- Poll interval: 3600000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
