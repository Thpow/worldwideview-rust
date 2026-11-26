# Ambient Weather Station Feeds View — MM weather station

WorldWideView Rust data-source package for `arcgis.f64d5c7af73a.l0`.

ArcGIS FeatureServer layer 'MM_weather_station' from 'Ambient Weather Station Feeds View'. Real-time data from Milanes Manor and Es² Ambient Weather Stations

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f64d5c7af73a4b73b80ea75820f218b4
- Service: https://services1.arcgis.com/Brg1qbmzmFn7JtpX/arcgis/rest/services/Ambient_Weather_Station_Feeds_View/FeatureServer
- Layer: `MM_weather_station` (`esriGeometryPoint`)
- Owner: `amilanes`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
