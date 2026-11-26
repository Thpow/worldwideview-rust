# system map alco pgh boundary

WorldWideView Rust data-source package for `arcgis.05e3128ea988.l0`.

ArcGIS FeatureServer layer 'system_map_alco_pgh_boundary' from 'system_map_alco_pgh_boundary'. Basemap boundary showing the borders of pittsburgh, Allegheny County, and SW PA (10-county SPC)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=05e3128ea9884d629a7482d5e5c39537
- Service: https://services3.arcgis.com/544gNI3xxlFIWuTc/arcgis/rest/services/basemap_boundary_pgh_AlCo_SWPA/FeatureServer
- Layer: `system_map_alco_pgh_boundary` (`esriGeometryPolygon`)
- Owner: `gisadmin_PRT`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
