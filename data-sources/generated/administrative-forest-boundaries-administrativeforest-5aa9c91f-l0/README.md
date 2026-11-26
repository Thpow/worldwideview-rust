# Administrative Forest Boundaries — Administrative Forest

WorldWideView Rust data-source package for `arcgis.5aa9c91f37da.l0`.

ArcGIS FeatureServer layer 'AdministrativeForest' from 'Administrative Forest Boundaries'. This feature layer, utilizing data from the U.S. Forest Service, depicts National Forest System in the lands administered by unit. This layer is checked weekly for updates. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5aa9c91f37da4d2c96f5c406fe2c3081
- Service: https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/Administrative_Forest_Boundaries/FeatureServer
- Layer: `AdministrativeForest` (`esriGeometryPolygon`)
- Owner: `Federal_User_Community`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
