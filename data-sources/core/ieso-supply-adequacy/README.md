# IESO Ontario Supply Adequacy

WorldWideView Rust data-source package for `earth.ieso-supply-adequacy`.

Official IESO hourly supply-adequacy outlook with forecast demand, total requirements, excess capacity/energy, reserve requirements, fuel capacity and outage risk, scarcity states, key levels, and market-structure analysis for Ontario power trading.

- Upstream: https://reports-public.ieso.ca/public/Adequacy3/
- Runtime contract: `plugin.json`
- Format adapter: `ieso-adequacy`
- Poll interval: 900000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
