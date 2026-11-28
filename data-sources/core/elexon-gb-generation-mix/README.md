# Elexon GB Energy Generation Mix

WorldWideView Rust data-source package for `earth.elexon-gb-generation-mix`.

Official Elexon five-minute Great Britain generation outturn by fuel type, including gas, coal, wind, nuclear, hydro, biomass, storage, and interconnector imports/exports with output key levels, net-generation shares, operating states, and market-structure analysis for power and gas trading correlation.

- Upstream: https://bmrs.elexon.co.uk/api-documentation/endpoint/datasets/FUELINST
- Runtime contract: `plugin.json`
- Format adapter: `elexon-generation-mix`
- Poll interval: 300000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
