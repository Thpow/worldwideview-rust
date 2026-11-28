# CAISO Real-Time Power Prices

WorldWideView Rust data-source package for `earth.caiso-real-time-power-prices`.

Official CAISO five-minute real-time locational marginal prices for the NP15, SP15, and ZP26 California trading hubs, including energy/congestion/loss components, UTC-day ranges, latest price levels, power-market key levels, and market-structure analysis for energy trading correlation.

- Upstream: https://oasis.caiso.com/mrioasis/logon.do
- Runtime contract: `plugin.json`
- Format adapter: `caiso-lmp`
- Poll interval: 300000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
