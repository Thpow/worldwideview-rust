# Socioeconomic Risk Assessment with Food Shuttle Site Locations — Senior Grocery Bags

WorldWideView Rust data-source package for `arcgis.6b1ca7e7cad6.l0`.

ArcGIS FeatureServer layer 'Senior Grocery Bags' from 'Socioeconomic Risk Assessment with Food Shuttle Site Locations_WFL1'. This map shows the vulnerability of each census tract in Chatham, Durham, Johnston, Nash, Edgecombe, Orange, and Wake counties to food insecurity following a natural disaster. It also overlays the point locations of Food Shuttle programs in each county.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6b1ca7e7cad64e86ba31acf9d4245f0e
- Service: https://services.arcgis.com/ycIuRaoIC4UuCDAS/arcgis/rest/services/Socioeconomic_Risk_Assessment_with_Food_Shuttle_Site_Locations_WFL1/FeatureServer
- Layer: `Senior Grocery Bags` (`esriGeometryPoint`)
- Owner: `colbym8_UNC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
