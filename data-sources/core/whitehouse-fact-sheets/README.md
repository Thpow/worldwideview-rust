# White House Fact Sheets

WorldWideView Rust data-source package for `earth.whitehouse-fact-sheets`.

Official White House fact sheets detailing policy implementations — infrastructure, energy, industrial policy, and legislation — providing specificity behind presidential actions.

- Upstream: https://www.whitehouse.gov/fact-sheets
- Runtime contract: `plugin.json`
- Format adapter: `news-rss`
- Poll interval: 900000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
