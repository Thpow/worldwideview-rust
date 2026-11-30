# SEC Current 6-K Foreign Issuer Reports

WorldWideView Rust data-source package for `earth.sec-current-6k-foreign`.

Near-real-time SEC EDGAR Form 6-K foreign-private-issuer reports for overseas corporate events, earnings, ADR catalysts, and cross-border market correlation.

- Upstream: https://www.sec.gov/edgar/search/
- Runtime contract: `plugin.json`
- Format adapter: `sec-current-filings-atom`
- Poll interval: 300000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
