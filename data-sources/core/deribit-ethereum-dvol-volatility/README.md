# Deribit Ethereum DVOL Volatility

WorldWideView Rust data-source package for `earth.deribit-ethereum-dvol-volatility`.

Deribit Ethereum DVOL implied-volatility index with daily range, close momentum, volatility compression/expansion state, key levels, MSA, and crypto/options correlations.

- Upstream: https://www.deribit.com
- Runtime contract: `plugin.json`
- Format adapter: `deribit-volatility-index`
- Poll interval: 60000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
