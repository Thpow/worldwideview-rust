# Proposed Emergency Routes in Kentucky — Emergency Routes

WorldWideView Rust data-source package for `arcgis.50757f4962b3.l0`.

ArcGIS FeatureServer layer 'Emergency_Routes' from 'Proposed Emergency Routes in Kentucky'. This feature layer represents road segments for reviewing changes to snow and ice priority routes in Kentucky.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=50757f4962b340c480b4c0a2f74cf79b
- Service: https://services2.arcgis.com/CcI36Pduqd0OR4W9/arcgis/rest/services/Emergency_Routes/FeatureServer
- Layer: `Emergency_Routes` (`esriGeometryPolyline`)
- Owner: `KYTCGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
