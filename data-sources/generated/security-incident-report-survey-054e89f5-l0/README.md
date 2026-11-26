# Security Incident Report — survey

WorldWideView Rust data-source package for `arcgis.054e89f58ed3.l0`.

ArcGIS FeatureServer layer 'survey' from 'Security Incident Report'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=054e89f58ed343df8ed7c0f4bfe0d4f5
- Service: https://services1.arcgis.com/hhmcFCfcrrEc26ex/arcgis/rest/services/service_0ad9ffa218e7442c98763dae46889fe5/FeatureServer
- Layer: `survey` (`esriGeometryPoint`)
- Owner: `IEUA_ADMIN`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
