# Clinical Trials Cardiovascular Phase 3 Catalysts

WorldWideView Rust data-source package for `earth.clinicaltrials-cardiovascular-phase3`.

ClinicalTrials.gov cardiovascular disease PHASE3 recruiting studies with sponsor, enrollment, intervention, completion timing, FDA-regulated flags, results status, biotech-catalyst key levels, MSA, and healthcare correlations.

- Upstream: https://clinicaltrials.gov/api
- Runtime contract: `plugin.json`
- Format adapter: `clinicaltrials-study`
- Poll interval: 21600000 ms

This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.

No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.
