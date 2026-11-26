# USA Current Wildfires - Personnel Assigned — Current Incidents

WorldWideView Rust data-source package for `arcgis.aaceaa13d552.l0`.

ArcGIS FeatureServer layer 'Current_Incidents' from 'USA Current Wildfires - Personnel Assigned'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=aaceaa13d55240af90c93d5b4b0622c5
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/USA_Wildfires_v1/FeatureServer
- Layer: `Current_Incidents` (`esriGeometryPoint`)
- Owner: `esri_observations`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
