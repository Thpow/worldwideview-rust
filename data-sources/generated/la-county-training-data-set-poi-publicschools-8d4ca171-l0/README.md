# LA County Training Data Set — POI Public Schools

WorldWideView Rust data-source package for `arcgis.8d4ca171b8f0.l0`.

ArcGIS FeatureServer layer 'POI_PublicSchools' from 'LA_County_Training_Data_Set'. Municipal data for Los Angeles County, California.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8d4ca171b8f04fcea6814776094a56f3
- Service: https://services.arcgis.com/aY6P1IjnU1hzETf0/arcgis/rest/services/LA_County_Training_Dataset/FeatureServer
- Layer: `POI_PublicSchools` (`esriGeometryPoint`)
- Owner: `tmgadmin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
