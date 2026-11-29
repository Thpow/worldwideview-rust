# Fujairah Ship-to-Ship Transfers

WorldWideView Rust data-source package for `earth.fujairah-sts-transfers`.

Exact-location live and recent ship-to-ship transfer events around Fujairah/Khor Fakkan with vessel pairs, estimated barrels, duration, closest approach, open status, and sanctions exposure.

- Upstream: https://hormuz.data-tracking.net/
- Runtime contract: `plugin.json`
- Format adapter: `maritime-chokepoint`
- Poll interval: 300000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
