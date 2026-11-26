# Cumulative Total — Amount by Time

WorldWideView Rust data-source package for `arcgis.7a25db1a156a.l0`.

ArcGIS FeatureServer layer 'Amount by Time' from 'Cumulative Total'. Precipitation forecast for the next 72 hours across the Continental United States.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7a25db1a156a4812b686c2ab4196c4d7
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/NDFD_Precipitation_v1/FeatureServer
- Layer: `Amount by Time` (`esriGeometryPolygon`)
- Owner: `pwei_BANG`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
