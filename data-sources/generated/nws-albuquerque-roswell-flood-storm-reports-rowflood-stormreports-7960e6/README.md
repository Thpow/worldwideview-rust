# NWS Albuquerque - Roswell Flood Storm Reports — ROWFlood Storm Reports

WorldWideView Rust data-source package for `arcgis.7960e6390c38.l0`.

ArcGIS FeatureServer layer 'ROWFlood_StormReports' from 'NWS Albuquerque - Roswell Flood Storm Reports'. Severe weather reports across northern and central NM for October 19th and 20th, with a focus on the flash flooding in Roswell. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7960e6390c3848de85d5f859e7d9c613
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/ROWFlood_StormReports/FeatureServer
- Layer: `ROWFlood_StormReports` (`esriGeometryPoint`)
- Owner: `NWS.ABQ_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
