# USA Wetlands: USA_Wetlands

WorldWideView Rust data-source package for `arcgis.050d4dd33df7.l0`.

ArcGIS FeatureServer layer 'USA_Wetlands' from 'USA Wetlands'. This feature layer displays wetlands of the United States from the National Wetlands Inventory produced by the US Fish and Wildlife Service, updated by Esri annually. (Retiring)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=050d4dd33df7462db3ea3b76c1320462
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/USA_Wetlands/FeatureServer
- Layer: `USA_Wetlands` (`esriGeometryPolygon`)
- Owner: `esri_landscape2`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
