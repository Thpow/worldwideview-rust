# Kraken Ethereum Order-Book Liquidity

WorldWideView Rust data-source package for `earth.kraken-ethereum-orderbook`.

Live Kraken ETH/USD order-book spread, one-percent depth, imbalance, and visible bid/ask walls.

- Upstream: https://api.kraken.com/0/public/Depth?pair=ETHUSD&count=100
- Runtime contract: `plugin.json`
- Format adapter: `kraken-orderbook`
- Poll interval: 10000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
