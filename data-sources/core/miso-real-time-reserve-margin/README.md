# MISO Real-Time Reserve Margin

WorldWideView Rust data-source package for `earth.miso-real-time-reserve-margin`.

Official MISO CSAT real-time reserve-margin intelligence for system, North/Central, and South regions with load forecasts, dispatchable capacity, reserve scarcity ratios, operating-day key levels, and market-structure analysis for power volatility trading.

- Upstream: https://www.misoenergy.org/markets-and-operations/rtdataapis/
- Runtime contract: `plugin.json`
- Format adapter: `miso-reserve-margin`
- Poll interval: 300000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
