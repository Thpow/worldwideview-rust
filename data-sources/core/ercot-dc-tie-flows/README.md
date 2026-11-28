# ERCOT DC Tie Flows

WorldWideView Rust data-source package for `earth.ercot-dc-tie-flows`.

Official ERCOT five-minute DC tie interchange flows across northern, eastern, Laredo, and Rio Grande interfaces with signed flow ranges, reversal counts, key levels, and market-structure analysis for regional power arbitrage and scarcity trading.

- Upstream: https://www.ercot.com/gridinfo/dctie
- Runtime contract: `plugin.json`
- Format adapter: `ercot-dc-tie-flows`
- Poll interval: 300000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
