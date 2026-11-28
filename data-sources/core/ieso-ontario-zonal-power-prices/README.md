# IESO Ontario Energy Zonal Prices

WorldWideView Rust data-source package for `earth.ieso-ontario-zonal-power-prices`.

Official IESO real-time five-minute virtual zonal electricity prices across nine Ontario transaction zones, including loss/congestion components, same-interval cross-zone spreads, current-hour key levels, and market-structure analysis for Canadian energy trading.

- Upstream: https://reports-public.ieso.ca/public/RealtimeZonalEnergyPrices/
- Runtime contract: `plugin.json`
- Format adapter: `ieso-zonal-prices`
- Poll interval: 300000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
