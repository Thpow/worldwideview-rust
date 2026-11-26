# Roads (sworsley eismanrusso)

WorldWideView Rust data-source package for `arcgis.ceb164798d31.l0`.

ArcGIS FeatureServer layer 'Roads' from 'Roads'. fdot d2 offsystem and onsystem roads 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ceb164798d314195836fe89a8b1db4bc
- Service: https://services6.arcgis.com/eXdFvmkR7OZ7t7xd/arcgis/rest/services/Roads/FeatureServer
- Layer: `Roads` (`esriGeometryPolyline`)
- Owner: `sworsley_eismanrusso`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
