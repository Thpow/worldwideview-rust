# World Bank Current Account Balance

WorldWideView Rust data-source package for `earth.worldbank-current-account`.

Current-account balance as a share of GDP across World Bank economies for external imbalance, FX, sovereign-credit, and capital-flow correlation.

- Upstream: https://api.worldbank.org/v2/country/all
- Runtime contract: `plugin.json`
- Format adapter: `worldbank-indicator`
- Poll interval: 86400000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
