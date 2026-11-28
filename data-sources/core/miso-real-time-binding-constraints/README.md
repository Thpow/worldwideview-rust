# MISO Real-Time Binding Constraints

WorldWideView Rust data-source package for `earth.miso-real-time-binding-constraints`.

Official MISO real-time binding transmission constraint intelligence with signed and absolute shadow prices, congestion severity states, constraint rankings, analytical key levels, and market-structure analysis for power-spread and volatility trading.

- Upstream: https://www.misoenergy.org/markets-and-operations/rtdataapis/
- Runtime contract: `plugin.json`
- Format adapter: `miso-binding-constraints`
- Poll interval: 300000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
