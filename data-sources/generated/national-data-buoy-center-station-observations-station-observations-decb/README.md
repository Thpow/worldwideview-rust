# National Data Buoy Center Station Observations

WorldWideView Rust data-source package for `arcgis.decbc06b7a09.l0`.

ArcGIS FeatureServer layer 'Station Observations' from 'National Data Buoy Center Station Observations'. Buoys provide meteorological and oceanographic measurements for the marine environment. This information is made available through the National Data Buoy Center (NDBC) and this layer pulls updates direct from the NDBC hourly (at the top of the hour). The most recent observation data is made available for each of the stations. (Retiring)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=decbc06b7a094fd2a24ae0dc80d51c81
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/Latest_Station_Observations/FeatureServer
- Layer: `Station Observations` (`esriGeometryPoint`)
- Owner: `esri_oceans`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
