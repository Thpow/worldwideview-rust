# National Weather Service 3-Day Min/Max Temperature Forecast — Minimum

WorldWideView Rust data-source package for `arcgis.0ae7cf18df0a.l0`.

ArcGIS FeatureServer layer 'Minimum' from 'National Weather Service 3-Day Min/Max Temperature Forecast'. Daily Min and Max Temperature forecast for the next 3 days across the Contiguous United States, Alaska, Hawaii, Guam, and Puerto Rico.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0ae7cf18df0a4b4d9e7eea665f00500d
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/NDFD_DailyTemperature_v1/FeatureServer
- Layer: `Minimum` (`esriGeometryPolygon`)
- Owner: `esri_livefeeds2`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
