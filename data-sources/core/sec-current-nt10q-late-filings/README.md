# SEC NT 10-Q Late Filing Notifications

WorldWideView Rust data-source package for `earth.sec-current-nt10q-late-filings`.

Near-real-time SEC EDGAR NT 10-Q 12b-25 late-filing notifications — among the most material disclosures a company can make, frequently carrying control-weakness and investigation admissions (NVDA 2026-12-04 reference case).

- Upstream: https://www.sec.gov/edgar/search/
- Runtime contract: `plugin.json`
- Format adapter: `sec-current-filings-atom`
- Poll interval: 900000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
