# Elexon GB Energy System Prices

WorldWideView Rust data-source package for `earth.elexon-gb-system-prices`.

Official Elexon Great Britain balancing-system Sell and Buy Prices with net imbalance volume, accepted offer/bid volumes, scarcity/defaulting flags, settlement-period key levels, and market-structure analysis for UK power and gas trading correlation.

- Upstream: https://bmrs.elexon.co.uk/system-prices
- Runtime contract: `plugin.json`
- Format adapter: `elexon-system-prices`
- Poll interval: 900000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
