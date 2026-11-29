# ECB Euro AAA Yield Curve 10Y

WorldWideView Rust data-source package for `earth.ecb-euro-yield-10y`.

Official ECB euro-area AAA yield-curve 10-year spot rate with moving averages/MSA, momentum, support/resistance, and benchmark-rates correlations.

- Upstream: https://data-api.ecb.europa.eu/service/data
- Runtime contract: `plugin.json`
- Format adapter: `ecb-sdw-series`
- Poll interval: 3600000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
