# MISO Energy Hub Prices

WorldWideView Rust data-source package for `earth.miso-real-time-power-prices`.

Official MISO real-time five-minute consolidated hub electricity prices across major Midwest, North, and South trading hubs, including loss/congestion components, ancillary reserve prices, cross-hub spatial key levels, and market-structure analysis for US energy trading.

- Upstream: https://www.misoenergy.org/markets-and-operations/rtdataapis/
- Runtime contract: `plugin.json`
- Format adapter: `miso-hub-prices`
- Poll interval: 300000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
