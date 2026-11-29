# FDA MedWatch Safety Alerts

WorldWideView Rust data-source package for `earth.fda-medwatch`.

US FDA MedWatch drug, device, and medical-product safety alerts for healthcare risk events, liability monitoring, and biotech/pharma trading correlation.

- Upstream: https://www.fda.gov/about-fda/contact-fda/stay-informed/rss-feeds
- Runtime contract: `plugin.json`
- Format adapter: `news-rss`
- Poll interval: 900000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
