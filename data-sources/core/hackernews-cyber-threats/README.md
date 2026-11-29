# The Hacker News Cyber Threats

WorldWideView Rust data-source package for `earth.hackernews-cyber-threats`.

The Hacker News coverage of vulnerabilities, malware, ransomware, exploit chains, data breaches, enterprise exposure, and fast-moving cybersecurity catalysts.

- Upstream: https://thehackernews.com/feeds
- Runtime contract: `plugin.json`
- Format adapter: `news-rss`
- Poll interval: 900000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
