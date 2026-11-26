# Hazard - Tsunami - Live - Point - Tsunami Threat Earthquakes / Last 7 Days (USGS/Esri) — Events

WorldWideView Rust data-source package for `arcgis.43470d5c2a9b.l0`.

ArcGIS FeatureServer layer 'Events by Magnitude' from 'Hazard - Tsunami - Live - Point - Tsunami Threat Earthquakes / Last 7 Days (USGS/Esri)'. This service presents recent earthquake information from the USGS Prompt Assessment of Global Earthquakes for Response (PAGER) program. This layer is filtered and styled to display earthquakes flagged for tsunami in the last 168 hours.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=43470d5c2a9b4c959c284cb4e0ea4989
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/USGS_Seismic_Data_v1/FeatureServer
- Layer: `Events by Magnitude` (`esriGeometryPoint`)
- Owner: `FEMA_Region9_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
