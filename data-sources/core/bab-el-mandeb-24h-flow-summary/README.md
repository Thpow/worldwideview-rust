# Bab el-Mandeb 24h Flow Summary

WorldWideView Rust data-source package for `earth.bab-el-mandeb-24h-flow-summary`.

Live 24-hour Bab el-Mandeb oil-flow barrels, northbound/southbound crossings, vessel counts, and Suez-route traffic intelligence.

- Upstream: https://hormuz.data-tracking.net/
- Runtime contract: `plugin.json`
- Format adapter: `maritime-chokepoint`
- Poll interval: 300000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
