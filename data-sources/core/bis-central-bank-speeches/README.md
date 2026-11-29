# BIS Central Bank Speeches

WorldWideView Rust data-source package for `earth.bis-central-bank-speeches`.

Central-bank governor and official speeches republished by the Bank for International Settlements covering monetary policy, inflation, financial stability, payments, and global rates.

- Upstream: https://www.bis.org
- Runtime contract: `plugin.json`
- Format adapter: `news-rss`
- Poll interval: 900000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
