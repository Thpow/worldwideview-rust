# IESO Real-Time Intertie Power Prices

WorldWideView Rust data-source package for `earth.ieso-realtime-intertie-lmp`.

Official IESO five-minute real-time intertie energy LMPs across Quebec, New York, Michigan, Minnesota, and Manitoba interfaces with loss/congestion components, current-hour key levels, and market-structure analysis for power arbitrage trading.

- Upstream: https://reports-public.ieso.ca/public/RealTimeIntertieLMP/
- Runtime contract: `plugin.json`
- Format adapter: `ieso-rt-intertie-lmp`
- Poll interval: 300000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
