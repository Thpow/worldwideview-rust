# Hazard - Precipitation - Live - Polygon - Accumulating Snow Next 24 Hours (NWS/Esri) — Amount

WorldWideView Rust data-source package for `arcgis.12188d58e1dc.l0`.

ArcGIS FeatureServer layer 'Amount by Time' from 'Hazard - Precipitation - Live - Polygon - Accumulating Snow Next 24 Hours (NWS/Esri)'. Snowfall forecast for the next 72 hours across the Continental United States. Symbolized to display the snow level of where snow will accumulate over the next 24 hours.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=12188d58e1dc449d9c4c14273734d777
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/NDFD_SnowFall_v1/FeatureServer
- Layer: `Amount by Time` (`esriGeometryPolygon`)
- Owner: `FEMA_Region9_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
