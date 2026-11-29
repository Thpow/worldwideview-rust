# Il Sole 24 Ore Economy News

WorldWideView Rust data-source package for `earth.ilsole24ore-economy-news`.

Il Sole 24 Ore coverage of Italian and European economics, finance, banking, industrial policy, taxation, regulation, and market catalysts.

- Upstream: https://www.ilsole24ore.com
- Runtime contract: `plugin.json`
- Format adapter: `news-rss`
- Poll interval: 900000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
