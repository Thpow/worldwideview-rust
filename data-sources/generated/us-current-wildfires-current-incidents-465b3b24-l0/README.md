# US Current Wildfires — Current Incidents

WorldWideView Rust data-source package for `arcgis.465b3b241f58.l0`.

ArcGIS FeatureServer layer 'Current_Incidents' from 'US Current Wildfires'. This layer shows wildfires that have been updated within the past 7 days in the United States from IRWIN and NIFC information. ‎Feature layer from Esri Managed by esri_livefeeds2 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=465b3b241f5848bda21e303fc4c143c5
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/USA_Wildfires_v1/FeatureServer
- Layer: `Current_Incidents` (`esriGeometryPoint`)
- Owner: `cupernicus25`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
