# Kalshi 30Y Treasury Yield Event Markets

WorldWideView Rust data-source package for `earth.kalshi-treasury-30y-event-yields`.

Live regulated 30-year Treasury yield event prediction markets with probability levels, long-end rates correlations, and MSA.

- Upstream: https://api.elections.kalshi.com/trade-api
- Runtime contract: `plugin.json`
- Format adapter: `kalshi-markets`
- Poll interval: 300000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
