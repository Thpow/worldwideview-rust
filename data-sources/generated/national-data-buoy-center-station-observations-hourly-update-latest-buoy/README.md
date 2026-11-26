# National Data Buoy Center Station Observations (Hourly Update) — Latest Buoy Observations

WorldWideView Rust data-source package for `arcgis.32fc51f8f3f3.l0`.

ArcGIS FeatureServer layer 'Latest Buoy Observations' from 'National Data Buoy Center Station Observations (Hourly Update)'. Buoys provide meteorological and oceanographic measurements for the marine environment in U.S. waters. This information is made available through the National Data Buoy Center (NDBC) and this layer pulls updates direct from the NDBC hourly (at the top of the hour). The most recent observation data is made available for each of the stations.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=32fc51f8f3f34e19910588ce134070d0
- Service: https://services5.arcgis.com/7weheFjxuNkGGiZi/arcgis/rest/services/National_Data_Buoy_Center_Station_Observations/FeatureServer
- Layer: `Latest Buoy Observations` (`esriGeometryPoint`)
- Owner: `esri_ocean`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
