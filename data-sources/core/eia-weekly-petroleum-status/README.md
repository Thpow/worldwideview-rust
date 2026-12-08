# EIA Weekly Petroleum Status

WorldWideView Rust data-source package for `earth.eia-weekly-petroleum-status`.

Official EIA weekly US commercial crude, SPR, gasoline, distillate, production, imports, exports, refinery-input inventory and supply balance with MSA and energy correlations.

- Upstream: https://www.eia.gov/petroleum/supply/weekly/
- Runtime contract: `plugin.json`
- Format adapter: `eia-weekly-petroleum`
- Poll interval: 1800000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
