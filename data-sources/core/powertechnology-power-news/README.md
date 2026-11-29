# Power Technology Global Power News

WorldWideView Rust data-source package for `earth.powertechnology-power-news`.

Power Technology generation, grid, nuclear, renewables, power-market and utility-infrastructure news correlated with energy prices, weather and power-demand layers.

- Upstream: https://www.power-technology.com
- Runtime contract: `plugin.json`
- Format adapter: `news-rss`
- Poll interval: 900000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
