# SPDR XLY Holdings

WorldWideView Rust data-source package for `earth.spdr-xly-holdings`.

Official State Street/SPDR daily holdings for Consumer Discretionary Select Sector SPDR (XLY): full constituent weights, concentration metrics, top-ten share, and sector-composition structure parsed directly from the published XLSX.

- Upstream: https://www.ssga.com/library-content/products/fund-data/etfs
- Runtime contract: `plugin.json`
- Format adapter: `spdr-etf-holdings`
- Poll interval: 21600000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
