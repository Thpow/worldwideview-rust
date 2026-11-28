# ISO-NE Real-Time System Load

WorldWideView Rust data-source package for `earth.isone-real-time-system-load`.

Official ISO New England five-minute total, native, asset-related, and estimated-solar-inclusive system load with operating-day key levels, demand momentum, ramp analytics, and market-structure analysis for power and natural-gas trading.

- Upstream: https://www.iso-ne.com/isoexpress/web/reports/load-and-demand
- Runtime contract: `plugin.json`
- Format adapter: `isone-fiveminute-system-load`
- Poll interval: 300000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
