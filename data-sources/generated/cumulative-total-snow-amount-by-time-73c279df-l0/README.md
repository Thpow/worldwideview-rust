# Cumulative Total SNOW — Amount by Time

WorldWideView Rust data-source package for `arcgis.73c279df652c.l0`.

ArcGIS FeatureServer layer 'Amount by Time' from 'Cumulative Total_SNOW'. Snowfall forecast for the next 72 hours across the Continental United States.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=73c279df652c481bb407c6aebf037213
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/NDFD_SnowFall_v1/FeatureServer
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
