# National Forest Boundaries — Administrative Forest

WorldWideView Rust data-source package for `arcgis.ca1758e6a6b4.l0`.

ArcGIS FeatureServer layer 'AdministrativeForest' from 'National Forest Boundaries'. This feature layer, utilizing data from the U.S. Forest Service, depicts National Forest System lands administered by unit. ‎Feature layer by Federal_User_Community 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ca1758e6a6b443ef9307d08b2b6b2a2a
- Service: https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/Administrative_Forest_Boundaries/FeatureServer
- Layer: `AdministrativeForest` (`esriGeometryPolygon`)
- Owner: `layermanager`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
