# IESO Ontario Wind Solar Forecast

WorldWideView Rust data-source package for `earth.ieso-variable-generation-forecast`.

Official IESO hourly wind and solar generation forecasts by market participant/embedded organization type and Ontario zone with peak timing, 24-hour energy, ramp risk, forecast key levels, and market-structure analysis for power and gas trading.

- Upstream: https://reports-public.ieso.ca/public/VGForecastSummary/
- Runtime contract: `plugin.json`
- Format adapter: `ieso-variable-generation-forecast`
- Poll interval: 900000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
