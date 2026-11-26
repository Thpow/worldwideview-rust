# Sea Level Trend Stations

WorldWideView Rust data-source package for `arcgis.b83505fb28f4.l0`.

ArcGIS FeatureServer layer 'Sealevel_Trend_Stations' from 'Sea Level Trend Stations'. This feature layer, utilizing National Geospatial Data Asset (NGDA) data from the National Oceanic and Atmospheric Administration, displays the Center for Operational Oceanographic Products and Services (CO-OPS) locations of all American and International water level stations that have computed sea level trends at that location. This layer is check

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b83505fb28f4406cad22233bc3a06823
- Service: https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/COOPS_Sealevel_Trend_Stations_v1/FeatureServer
- Layer: `Sealevel_Trend_Stations` (`esriGeometryPoint`)
- Owner: `Esri_US_Federal_Data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
