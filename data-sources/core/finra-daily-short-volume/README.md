# FINRA Daily Short Sale Volume

WorldWideView Rust data-source package for `earth.finra-daily-short-volume`.

Official FINRA consolidated daily short-sale volume across NMS securities, including aggregate market flow and the highest-volume symbols with short ratios, exempt volume, market facilities, key thresholds, ticker correlation keys, and market-structure analysis.

- Upstream: https://www.finra.org/finra-data/browse-catalog/short-sale-volume-data/daily-short-sale-volume-files
- Runtime contract: `plugin.json`
- Format adapter: `finra-short-volume`
- Poll interval: 3600000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
