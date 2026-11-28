# ISO-NE Real-Time Hourly Demand

WorldWideView Rust data-source package for `earth.isone-realtime-hourly-demand`.

Official ISO New England real-time hourly system demand with operating-day peak/trough timing, key levels, hourly ramps, demand structure, and market-structure analysis for power and natural-gas trading.

- Upstream: https://www.iso-ne.com/isoexpress/web/reports/load-and-demand
- Runtime contract: `plugin.json`
- Format adapter: `isone-hourly-system-demand`
- Poll interval: 3600000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
