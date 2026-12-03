# EIA Weekly Gas Storage Summary

WorldWideView Rust data-source package for `earth.eia-weekly-gas-storage`.

Official EIA weekly Lower-48 working natural-gas storage, regional withdrawals/injections, year and five-year comparisons, MSA, and heating-demand correlations.

- Upstream: https://ir.eia.gov/ngs/ngs.html
- Runtime contract: `plugin.json`
- Format adapter: `eia-weekly-gas-storage`
- Poll interval: 1800000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
