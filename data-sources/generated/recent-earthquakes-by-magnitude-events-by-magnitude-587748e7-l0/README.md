# Recent Earthquakes by Magnitude — Events by Magnitude

WorldWideView Rust data-source package for `arcgis.587748e73bb2.l0`.

ArcGIS FeatureServer layer 'Events by Magnitude' from 'Recent Earthquakes by Magnitude'. This service presents recent earthquake information from the USGS Prompt Assessment of Global Earthquakes for Response (PAGER) program.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=587748e73bb24b9796a0f7ac1b5736ff
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/USGS_Seismic_Data_v1/FeatureServer
- Layer: `Events by Magnitude` (`esriGeometryPoint`)
- Owner: `esri_dashboardpub`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
