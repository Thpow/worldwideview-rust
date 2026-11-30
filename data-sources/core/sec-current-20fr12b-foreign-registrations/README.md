# SEC Current 20-F Foreign Registrations

WorldWideView Rust data-source package for `earth.sec-current-20fr12b-foreign-registrations`.

Near-real-time SEC EDGAR Form 20-F foreign-private-issuer registration filings for ADR listings, cross-border listings, exchange access, and international-equity correlation.

- Upstream: https://www.sec.gov/edgar/search/
- Runtime contract: `plugin.json`
- Format adapter: `sec-current-filings-atom`
- Poll interval: 3600000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
