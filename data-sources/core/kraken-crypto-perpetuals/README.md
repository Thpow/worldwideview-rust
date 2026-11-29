# Kraken Crypto Perpetual Positioning

WorldWideView Rust data-source package for `earth.kraken-crypto-perpetuals`.

Live Kraken Futures perpetual positioning across the most liquid crypto markets: funding rates and predictions, mark/index basis, spread, volume, open interest, liquidation-risk states, key levels, and MSA metadata.

- Upstream: https://futures.kraken.com/derivatives
- Runtime contract: `plugin.json`
- Format adapter: `kraken-perpetuals`
- Poll interval: 10000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
