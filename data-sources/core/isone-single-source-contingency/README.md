# ISO-NE Single-Source Contingency Margins

WorldWideView Rust data-source package for `earth.isone-single-source-contingency`.

Official ISO New England five-minute single-source contingency monitoring by nuclear plant and external transmission interface, with actual/authorized margins, real-time Phase II flow, operating-day key levels, margin stress states, and market-structure analysis for power-grid-risk trading.

- Upstream: https://www.iso-ne.com/isoexpress/web/reports/operations
- Runtime contract: `plugin.json`
- Format adapter: `isone-single-source-contingency`
- Poll interval: 300000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
