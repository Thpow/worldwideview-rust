# FDA Device 510(k) Clearances

WorldWideView Rust data-source package for `earth.openfda-device-510k-clearances`.

Official FDA 510(k) medical-device clearance decisions with applicant, device, product code, advisory committee, regulatory-catalyst MSA, and medtech correlations.

- Upstream: https://api.fiscaldata.treasury.gov/services/api/fiscal_service
- Runtime contract: `plugin.json`
- Format adapter: `openfda-regulatory`
- Poll interval: 3600000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
