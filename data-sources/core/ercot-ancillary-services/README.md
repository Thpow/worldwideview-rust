# ERCOT Frequency and Ancillary Reserves

WorldWideView Rust data-source package for `earth.ercot-ancillary-services`.

Official ERCOT ten-second grid frequency plus regulation, responsive, non-spinning, and contingency reserve posture with frequency excursions, reserve totals, key levels, and market-structure analysis for power scarcity trading.

- Upstream: https://www.ercot.com/gridinfo/frequency
- Runtime contract: `plugin.json`
- Format adapter: `ercot-ancillary-services`
- Poll interval: 60000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
