# Exercise ONLY (0.1) - National Weather Service Snowfall Forecast

WorldWideView Rust data-source package for `arcgis.3cee6adf2b23.l0`.

ArcGIS FeatureServer layer 'Total_Snow_20030316_sm' from 'EXERCISE ONLY (0.1) - National Weather Service Snowfall Forecast'. EXERCISE ONLY - Snowfall forecast for the next 72 hours across the Continental United States. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3cee6adf2b23486b98e0df5c4a7516e0
- Service: https://services.arcgis.com/0ZRg6WRC7mxSLyKX/arcgis/rest/services/20030316_72hr_Snowfall_Forcast_Simulated/FeatureServer
- Layer: `Total_Snow_20030316_sm` (`esriGeometryPolygon`)
- Owner: `jdoke_napsg`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
