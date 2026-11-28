# Elexon UK Energy Market Index

WorldWideView Rust data-source package for `earth.elexon-uk-power-market-index`.

Official Elexon Market Index Data for Great Britain wholesale electricity trading across APX and N2EX market-index providers, including half-hour prices/volumes, volume-weighted averages, UTC-day key levels, and market-structure analysis for UK power and gas trading correlation.

- Upstream: https://bmrs.elexon.co.uk/api-documentation/endpoint/balancing/pricing/market-index
- Runtime contract: `plugin.json`
- Format adapter: `elexon-market-index`
- Poll interval: 900000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
