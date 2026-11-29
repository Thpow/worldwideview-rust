# Hormuz Transit Crossings

WorldWideView Rust data-source package for `earth.hormuz-transit-crossings`.

Detected vessel transits through the Strait of Hormuz with direction, zone sequence, crossing gap, vessel class, tonnage, destination, and energy-chokepoint correlations.

- Upstream: https://hormuz.data-tracking.net/
- Runtime contract: `plugin.json`
- Format adapter: `hormuz-crossings`
- Poll interval: 300000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
