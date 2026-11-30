# SEC Current F-1 Foreign IPO Amendments

WorldWideView Rust data-source package for `earth.sec-current-f1-amendments`.

Near-real-time SEC EDGAR amended F-1 foreign-private-issuer registration statements for cross-border IPO pricing, disclosure updates, ADR listings, and capital-markets correlation.

- Upstream: https://www.sec.gov/edgar/search/
- Runtime contract: `plugin.json`
- Format adapter: `sec-current-filings-atom`
- Poll interval: 1800000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
