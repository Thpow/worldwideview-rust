# Plan Areas — Town Roads

WorldWideView Rust data-source package for `arcgis.cf7837d6d40d.l1`.

ArcGIS FeatureServer layer 'Town Roads' from 'Plan Areas_WFL1'. Overview of Plan Areas

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cf7837d6d40d4d16a766baa5b5b618ed
- Service: https://services6.arcgis.com/YMpTviDVFIDyQwRm/arcgis/rest/services/Plan_Areas_WFL1/FeatureServer
- Layer: `Town Roads` (`esriGeometryPolyline`)
- Owner: `cjordan_TOA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
