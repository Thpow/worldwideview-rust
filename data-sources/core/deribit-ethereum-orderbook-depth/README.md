# Deribit Ethereum Perpetual Order Book

WorldWideView Rust data-source package for `earth.deribit-ethereum-orderbook-depth`.

Live Deribit ETH perpetual top-ten order-book depth, bid/ask imbalance, spread, mark/index relation, open interest, key levels, and short-horizon microstructure metadata.

- Upstream: https://www.deribit.com
- Runtime contract: `plugin.json`
- Format adapter: `deribit-orderbook-depth`
- Poll interval: 10000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
