# Water Level Prediction Stations

WorldWideView Rust data-source package for `arcgis.ee034ccaf462.l0`.

ArcGIS FeatureServer layer 'Waterlevel_Prediction_Stations' from 'Water Level Prediction Stations'. This feature layer, utilizing National Geospatial Data Asset (NGDA) data from the National Oceanic and Atmospheric Administration, displays the Center for Operational Oceanographic Products and Services (CO-OPS) locations of U.S. and international stations at which tide predictions can be generated from historic and active water level stations. Thi

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ee034ccaf4624de698013c15f15517d7
- Service: https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/COOPS_Waterlevel_Prediction_Stations_v1/FeatureServer
- Layer: `Waterlevel_Prediction_Stations` (`esriGeometryPoint`)
- Owner: `Esri_US_Federal_Data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
