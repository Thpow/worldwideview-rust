# USA Forest Service Lands — USA Federal Lands

WorldWideView Rust data-source package for `arcgis.7cd3434b31e8.l0`.

ArcGIS FeatureServer layer 'USA Federal Lands' from 'USA Forest Service Lands'. Lands managed by the United States Forest Service including National Forests and National Grasslands. (Retiring)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7cd3434b31e84e3293ec302958f95f6c
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/USA_Forest_Service_Lands/FeatureServer
- Layer: `USA Federal Lands` (`esriGeometryPolygon`)
- Owner: `esri_landscape2`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
