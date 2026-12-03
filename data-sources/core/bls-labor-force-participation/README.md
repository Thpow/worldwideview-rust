# BLS Labor Force Participation

WorldWideView Rust data-source package for `earth.bls-labor-force-participation`.

Official BLS labor-force participation rate with monthly changes, labor-supply context, and rates correlations.

- Upstream: https://www.bls.gov/developers/api_signature_v1.htm
- Runtime contract: `plugin.json`
- Format adapter: `bls-series`
- Poll interval: 43200000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
