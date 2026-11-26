# Cumulative Precipitation Forecast (72 hour) — Amount by Time (esri observations)

WorldWideView Rust data-source package for `arcgis.f61158754aac.l0`.

ArcGIS FeatureServer layer 'Amount by Time' from 'Cumulative Precipitation Forecast (72 hour)'. Precipitation forecast for the next 72 hours across the Continental United States.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f61158754aac420294b9db8bb101d1ac
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/NDFD_Precipitation_v1/FeatureServer
- Layer: `Amount by Time` (`esriGeometryPolygon`)
- Owner: `esri_observations`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
