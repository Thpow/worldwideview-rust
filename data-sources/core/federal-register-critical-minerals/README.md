# Federal Register Critical Minerals Policy

WorldWideView Rust data-source package for `earth.federal-register-critical-minerals`.

Cross-agency Federal Register critical-minerals, mining, battery-materials, defense-supply-chain and resource-security documents for metals and industrial-policy correlation.

- Upstream: https://www.federalregister.gov/developers/documentation/api/v1
- Runtime contract: `plugin.json`
- Format adapter: `federal-register`
- Poll interval: 3600000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
