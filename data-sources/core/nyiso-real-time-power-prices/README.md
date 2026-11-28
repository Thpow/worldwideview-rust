# NYISO Real-Time Power Prices

WorldWideView Rust data-source package for `earth.nyiso-real-time-power-prices`.

Official NYISO integrated hourly real-time zonal LBMP for New York power zones and neighboring market interfaces, including marginal loss/congestion components, cross-zone spreads, operating-day key levels, and market-structure analysis for power trading correlation.

- Upstream: https://mis.nyiso.com/public/P-24Alist.htm
- Runtime contract: `plugin.json`
- Format adapter: `nyiso-lbmp`
- Poll interval: 300000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
