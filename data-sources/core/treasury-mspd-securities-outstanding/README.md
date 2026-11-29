# Treasury Securities Outstanding Summary

WorldWideView Rust data-source package for `earth.treasury-mspd-securities-outstanding`.

Monthly official Treasury securities outstanding by marketability and security class with public/intragovernmental/total amounts, sovereign-debt key levels, MSA, and rates correlations.

- Upstream: https://api.fiscaldata.treasury.gov/services/api/fiscal_service/v1/debt
- Runtime contract: `plugin.json`
- Format adapter: `treasury-fiscal`
- Poll interval: 3600000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
