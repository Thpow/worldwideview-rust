# IESO Day-Ahead Ontario Power Price

WorldWideView Rust data-source package for `earth.ieso-dayahead-zonal-power-price`.

Official IESO hourly day-ahead Ontario zonal electricity prices with peak/trough timing, loss and congestion components, hourly ramp risk, key levels, and market-structure analysis for power and gas trading.

- Upstream: https://reports-public.ieso.ca/public/DAHourlyOntarioZonalPrice/
- Runtime contract: `plugin.json`
- Format adapter: `ieso-da-zonal-price`
- Poll interval: 900000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
