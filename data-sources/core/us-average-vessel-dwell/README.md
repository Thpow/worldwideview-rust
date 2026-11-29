# US Average Vessel Dwell History

WorldWideView Rust data-source package for `earth.us-average-vessel-dwell`.

Historical average vessel dwell time at berth across US ports through the final published 2023 reading, with rolling port-efficiency key levels and maritime supply-chain baseline correlations.

- Upstream: https://the-dwell.com/
- Runtime contract: `plugin.json`
- Format adapter: `dwell-port-logistics`
- Poll interval: 3600000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
