# Disaster Response - Global Earthquakes and Shake Intensity — Events by Magnitude

WorldWideView Rust data-source package for `arcgis.8d84f5564b61.l0`.

ArcGIS FeatureServer layer 'Events by Magnitude' from 'Disaster Response - Global Earthquakes and Shake Intensity'. Styled after the Classic USGS Shakemap renderer, this service presents recent earthquake information from the USGS Prompt Assessment of Global Earthquakes for Response (PAGER) program.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8d84f5564b6142abb7b62a593f11b5fa
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/USGS_Seismic_Data_v1/FeatureServer
- Layer: `Events by Magnitude` (`esriGeometryPoint`)
- Owner: `esri_observations`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
