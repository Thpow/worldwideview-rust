# Currents Prediction Stations

WorldWideView Rust data-source package for `arcgis.e6fb0cf378df.l0`.

ArcGIS FeatureServer layer 'Currents_Prediction_Stations' from 'Currents Prediction Stations'. This feature layer, utilizing National Geospatial Data Asset (NGDA) data from the National Oceanic and Atmospheric Administration, displays the Center for Operational Oceanographic Products and Services (CO-OPS) locations of stations, in the United States, for which tidal current predictions can be generated from historic and active stations. This 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e6fb0cf378df4751bf12032f893c5769
- Service: https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/COOPS_Currents_Prediction_Stations_v1/FeatureServer
- Layer: `Currents_Prediction_Stations` (`esriGeometryPoint`)
- Owner: `Esri_US_Federal_Data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
