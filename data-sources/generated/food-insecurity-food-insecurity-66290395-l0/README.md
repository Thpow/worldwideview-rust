# Food Insecurity

WorldWideView Rust data-source package for `arcgis.66290395ddfa.l0`.

ArcGIS FeatureServer layer 'Food Insecurity' from 'Food Insecurity '. The U.S. Census Tracts feature class provides detailed boundaries that are consistent with the tract and county data sets and are effective at the national level.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=66290395ddfa48ea938db301f9152115
- Service: https://services1.arcgis.com/oASeSX1dVztKCgUc/arcgis/rest/services/US_Census_Tracts_Food_Insecurity_Designation_2024/FeatureServer
- Layer: `Food Insecurity` (`esriGeometryPolygon`)
- Owner: `DatastoryLibrary`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
