# SEC Taiwan Semiconductor Manufacturing Co. Ltd. Corporate Filings

WorldWideView Rust data-source package for `earth.sec-tsmc-filings`.

Official SEC EDGAR corporate filings for Taiwan Semiconductor Manufacturing Co. Ltd. (TSM): material 8-K events, annual/quarterly results, ownership disclosures, insider filings, offering documents, report dates, accession identifiers, and filing links for event-driven trading correlation.

- Upstream: https://www.sec.gov/edgar/browse/?CIK=1046179&owner=exclude
- Runtime contract: `plugin.json`
- Format adapter: `sec-company-filings`
- Poll interval: 3600000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
