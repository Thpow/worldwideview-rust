# USA Current Wildfire Incidents — Current Incidents

WorldWideView Rust data-source package for `arcgis.f801d623d48c.l0`.

ArcGIS FeatureServer layer 'Current_Incidents' from 'USA_Current_Wildfire_Incidents'. USA_Current_Wildfire_Incidents (New Past 24 Hours)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f801d623d48c4426bca4987395cb1899
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/USA_Wildfires_v1/FeatureServer
- Layer: `Current_Incidents` (`esriGeometryPoint`)
- Owner: `DCSBGI`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
