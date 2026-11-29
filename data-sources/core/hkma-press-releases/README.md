# Hong Kong Monetary Authority Releases

WorldWideView Rust data-source package for `earth.hkma-press-releases`.

Hong Kong Monetary Authority press releases covering currency-board operations, Exchange Fund bills, banking regulation, digital assets, and Hong Kong financial-system liquidity.

- Upstream: https://www.hkma.gov.hk/eng/other-information
- Runtime contract: `plugin.json`
- Format adapter: `news-rss`
- Poll interval: 900000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
