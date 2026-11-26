# National Weather Service 72 Hour Temperature Forecast — Apparent

WorldWideView Rust data-source package for `arcgis.1c8e963bc94c.l0`.

ArcGIS FeatureServer layer 'Apparent' from 'National Weather Service 72 Hour Temperature Forecast'. Hourly Apparent and Expected Temperature forecast for the next 72 hours across the Continental United States, Alaska, Hawaii, Guam, and Puerto Rico.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1c8e963bc94c4026bc67488e954d1cb7
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/NDFD_HourlyTemperature_v1/FeatureServer
- Layer: `Apparent` (`esriGeometryPolygon`)
- Owner: `esri_livefeeds2`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
