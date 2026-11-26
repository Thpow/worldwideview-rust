# AQVI — Higways

WorldWideView Rust data-source package for `arcgis.472495447826.l0`.

ArcGIS FeatureServer layer 'Higways' from 'AQVI_WFL1'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=472495447826492d8f99dd99e574f76b
- Service: https://services3.arcgis.com/FsUrhUGHe9VfghT8/arcgis/rest/services/AQVI_WFL1/FeatureServer
- Layer: `Higways` (`esriGeometryPolyline`)
- Owner: `PHES_Admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
