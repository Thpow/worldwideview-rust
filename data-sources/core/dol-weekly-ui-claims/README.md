# DOL Weekly UI Claims

WorldWideView Rust data-source package for `earth.dol-weekly-ui-claims`.

US Department of Labor ETA-539 state-reported weekly unemployment-insurance initial claims, continued weeks claimed, covered employment, insured unemployment rate, state breadth, and labor-market MSA.

- Upstream: https://oui.doleta.gov/unemploy/DataDownloads.asp
- Runtime contract: `plugin.json`
- Format adapter: `dol-weekly-claims`
- Poll interval: 21600000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
