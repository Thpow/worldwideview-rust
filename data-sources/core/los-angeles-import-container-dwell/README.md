# Los Angeles Import Container Dwell

WorldWideView Rust data-source package for `earth.los-angeles-import-container-dwell`.

Daily share of import containers dwelling nine days or longer at the Port of Los Angeles, with aging-container and terminal-congestion correlations.

- Upstream: https://the-dwell.com/
- Runtime contract: `plugin.json`
- Format adapter: `dwell-port-logistics`
- Poll interval: 3600000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
