# ISO-NE Day-Ahead Power Prices

WorldWideView Rust data-source package for `earth.isone-dayahead-power-prices`.

Official ISO New England final hourly day-ahead LMPs for the Internal Hub, eight load zones, and major external interfaces with energy/loss/congestion components, hub basis, cross-location key levels, and market-structure analysis for forward power-spread trading.

- Upstream: https://www.iso-ne.com/isoexpress/web/reports/pricing
- Runtime contract: `plugin.json`
- Format adapter: `isone-dayahead-lmp`
- Poll interval: 300000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
