# Deribit Ethereum Futures Term Structure

WorldWideView Rust data-source package for `earth.deribit-ethereum-futures-term-structure`.

Live Deribit ETH dated-futures curve versus perpetual reference: contango/backwardation, front/back basis, annualized carry, expiry-level open interest/volume, key levels, and MSA.

- Upstream: https://www.deribit.com
- Runtime contract: `plugin.json`
- Format adapter: `deribit-futures-term-structure`
- Poll interval: 10000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
