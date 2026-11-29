# AEMO Australian NEM Predispatch Curves

WorldWideView Rust data-source package for `earth.aemo-nem-predispatch-curves`.

Official AEMO half-hour predispatch forward power prices, demand, renewable output, storage dispatch, net interchange, and interconnector congestion curves with scarcity states, key levels, MSA, and energy-trading correlations.

- Upstream: https://nemweb.com.au/Reports/CURRENT/PredispatchIS_Reports/
- Runtime contract: `plugin.json`
- Format adapter: `aemo-predispatch`
- Poll interval: 1800000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
