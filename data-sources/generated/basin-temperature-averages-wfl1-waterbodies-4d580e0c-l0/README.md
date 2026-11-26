# Basin Temperature Averages — WaterBodies

WorldWideView Rust data-source package for `arcgis.4d580e0c1574.l0`.

ArcGIS FeatureServer layer 'WaterBodies' from 'Basin Temperature Averages_WFL1'. This map depicts the temperature averages by basin. Data reported from live weather stations. Temperatures for basins with no reporting stations were averaged using the temperatures reported by nearby stations. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4d580e0c15744954bcb0352cfcb876f8
- Service: https://services1.arcgis.com/wQnFk5ouCfPzTlPw/arcgis/rest/services/Basin_Temperature_Averages_WFL1/FeatureServer
- Layer: `WaterBodies` (`esriGeometryPolygon`)
- Owner: `scondon@esri.com_prof_services`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
