# US Treasury TIPS Auctions

WorldWideView Rust data-source package for `earth.treasury-tips-auctions`.

Official US Treasury FiscalData inflation-protected auction calendar/results: CUSIP, auction maturity, competitive closing time, high yield/rate, bid-to-cover demand, accepted/tendered amounts, indirect/direct/primary-dealer takedown, auction key levels, and MSA-style demand metadata.

- Upstream: https://fiscaldata.treasury.gov/datasets/treasury-securities-auctions/auctions-query
- Runtime contract: `plugin.json`
- Format adapter: `treasury-auctions`
- Poll interval: 21600000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
