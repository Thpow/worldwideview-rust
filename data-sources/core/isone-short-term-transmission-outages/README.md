# ISO-NE Short-Term Transmission Outages

WorldWideView Rust data-source package for `earth.isone-short-term-transmission-outages`.

Official ISO New England short-term transmission outages aggregated by equipment type with active/emergency/economic/overrun counts, high-voltage concentration, key thresholds, and market-structure analysis for congestion and power-spread trading.

- Upstream: https://www.iso-ne.com/isoexpress/web/reports/operations
- Runtime contract: `plugin.json`
- Format adapter: `isone-transmission-outages`
- Poll interval: 3600000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
