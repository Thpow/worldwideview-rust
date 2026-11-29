# AEMO Australian NEM Power Market

WorldWideView Rust data-source package for `earth.aemo-nem-power-market`.

Official AEMO five-minute National Electricity Market regional power prices, frequency-control ancillary-service prices, and signed interconnector flows across NSW, Queensland, South Australia, Tasmania, and Victoria with scarcity states, key levels, MSA, and energy-trading correlations.

- Upstream: https://nemweb.com.au/Reports/CURRENT/TradingIS_Reports/
- Runtime contract: `plugin.json`
- Format adapter: `aemo-tradingis`
- Poll interval: 300000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
