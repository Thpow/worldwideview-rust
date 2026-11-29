# SEC Market Fails-To-Deliver

WorldWideView Rust data-source package for `earth.sec-fails-to-deliver`.

Official SEC NSCC fails-to-deliver settlement balances: aggregate market settlement stress, top failed securities, dollar exposure, concentration, daily balance momentum, key levels, MSA, and short-selling correlations.

- Upstream: https://www.sec.gov/data-research/sec-markets-data/fails-deliver-data
- Runtime contract: `plugin.json`
- Format adapter: `sec-ftd`
- Poll interval: 21600000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
