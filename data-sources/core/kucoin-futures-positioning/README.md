# KuCoin Futures Positioning

WorldWideView Rust data-source package for `earth.kucoin-futures-positioning`.

Live KuCoin USDT-perpetual funding, mark/index basis, contract-multiplier open interest, exact quote turnover, 24h ranges, key levels, MSA, and cross-exchange derivatives positioning across high-turnover crypto markets.

- Upstream: https://api-futures.kucoin.com
- Runtime contract: `plugin.json`
- Format adapter: `kucoin-futures-positioning`
- Poll interval: 30000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
