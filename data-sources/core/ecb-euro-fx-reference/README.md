# ECB Euro FX Reference Rates

WorldWideView Rust data-source package for `earth.ecb-euro-fx-reference`.

Official European Central Bank daily euro foreign-exchange reference rates for major currencies, anchored to Frankfurt and correlated with FX key levels and central-bank news.

- Upstream: https://www.ecb.europa.eu/stats/eurofxref/eurofxref-daily.xml
- Runtime contract: `plugin.json`
- Format adapter: `ecb-fx`
- Poll interval: 21600000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
