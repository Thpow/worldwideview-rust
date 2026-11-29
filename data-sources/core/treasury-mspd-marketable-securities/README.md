# Treasury Marketable Securities Detail

WorldWideView Rust data-source package for `earth.treasury-mspd-marketable-securities`.

Monthly CUSIP-level marketable Treasury security detail with rates/yields, issue/maturity dates, issued/outstanding/redeemed amounts, rates key levels, MSA, and bond-market correlations.

- Upstream: https://api.fiscaldata.treasury.gov/services/api/fiscal_service/v1/debt
- Runtime contract: `plugin.json`
- Format adapter: `treasury-fiscal`
- Poll interval: 3600000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
