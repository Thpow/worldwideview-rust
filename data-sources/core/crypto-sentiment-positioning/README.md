# Crypto Sentiment Liquidity

WorldWideView Rust data-source package for `earth.crypto-sentiment-positioning`.

Live global crypto market capitalization, turnover liquidity, Bitcoin/Ethereum dominance, breadth, and Bitcoin-specific fear/greed sentiment with key levels, MSA, and cross-market trading correlations.

- Upstream: https://api.coingecko.com
- Runtime contract: `plugin.json`
- Format adapter: `crypto-sentiment-positioning`
- Poll interval: 300000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
