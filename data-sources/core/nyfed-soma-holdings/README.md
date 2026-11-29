# NY Fed SOMA Holdings

WorldWideView Rust data-source package for `earth.nyfed-soma-holdings`.

Official Federal Reserve SOMA balance-sheet holdings with total size, weekly/four-week runoff or expansion, bills, notes/bonds, TIPS, MBS, agencies, key levels, MSA, and liquidity correlations.

- Upstream: https://markets.newyorkfed.org/static/docs/markets-api.html
- Runtime contract: `plugin.json`
- Format adapter: `nyfed-soma-holdings`
- Poll interval: 21600000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
