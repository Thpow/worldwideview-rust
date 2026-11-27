# GDELT Global Geolocated News Events

WorldWideView Rust data-source package for `earth.gdelt-global-news-events`.

Fifteen-minute GDELT Event Database snapshots covering global news events with action locations, actors, CAMEO event families, tone, mention/article counts, source URLs, and conflict/cooperation scoring for cross-layer trading correlation.

- Upstream: https://www.gdeltproject.org/
- Runtime contract: `plugin.json`
- Format adapter: `gdelt-events`
- Poll interval: 900000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
