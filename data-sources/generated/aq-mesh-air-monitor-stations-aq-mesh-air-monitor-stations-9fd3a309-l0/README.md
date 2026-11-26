# AQ Mesh Air Monitor Stations

WorldWideView Rust data-source package for `arcgis.9fd3a3093a99.l0`.

ArcGIS FeatureServer layer 'AQ Mesh Air Monitor Stations' from 'AQ Mesh Air Monitor Stations'. This layer includes the locations for the City of Dallas Air Quality Monitoring Stations. The data includes information about the stations' location name as well as their status, which shows if the monitoring station is active or inactive. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9fd3a3093a994f0ba81210abedc4c5b1
- Service: https://services2.arcgis.com/rwnOSbfKSwyTBcwN/arcgis/rest/services/AQ_Mesh_Air_Monitor_Stations/FeatureServer
- Layer: `AQ Mesh Air Monitor Stations` (`esriGeometryPoint`)
- Owner: `carl.green@dallascityhall.com_DallasGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
