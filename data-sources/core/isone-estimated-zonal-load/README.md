# ISO-NE Estimated Zonal Load

WorldWideView Rust data-source package for `earth.isone-estimated-zonal-load`.

Official ISO New England five-minute estimated native load and behind-the-meter solar for all eight load zones, with operating-day key levels, zonal demand shares, momentum, trend states, and market-structure analysis for locational power trading.

- Upstream: https://www.iso-ne.com/isoexpress/web/reports/load-and-demand
- Runtime contract: `plugin.json`
- Format adapter: `isone-zonal-load`
- Poll interval: 300000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
