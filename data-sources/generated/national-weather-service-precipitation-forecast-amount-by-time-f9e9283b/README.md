# National Weather Service Precipitation Forecast — Amount by Time (esri livefeeds2)

WorldWideView Rust data-source package for `arcgis.f9e9283b9c97.l0`.

ArcGIS FeatureServer layer 'Amount by Time' from 'National Weather Service Precipitation Forecast'. Precipitation forecast for the next 72 hours across the Contiguous United States, Alaska, Hawaii, and Puerto Rico.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f9e9283b9c9741d09aad633f68758bf6
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/NDFD_Precipitation_v1/FeatureServer
- Layer: `Amount by Time` (`esriGeometryPolygon`)
- Owner: `esri_livefeeds2`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
