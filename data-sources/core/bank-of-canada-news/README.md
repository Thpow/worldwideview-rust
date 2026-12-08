# Bank of Canada News Coverage

WorldWideView Rust data-source package for `earth.bank-of-canada-news`.

Bank of Canada policy announcements, speeches, research, and market notices via Google News indexing of bankofcanada.ca and financial-press coverage — the direct BoC RSS feeds 403 all non-Googlebot automated access, so coverage is sourced through the index rather than by spoofing.

- Upstream: https://news.google.com/
- Runtime contract: `plugin.json`
- Format adapter: `news-rss`
- Poll interval: 900000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
