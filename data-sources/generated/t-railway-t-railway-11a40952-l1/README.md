# T Railway

WorldWideView Rust data-source package for `arcgis.11a40952abfb.l1`.

ArcGIS FeatureServer layer 'T'Railway' from 'T_Railway'. Centerline of Trailway within cbs

- ArcGIS item: https://www.arcgis.com/home/item.html?id=11a40952abfb44d19500d5c8f939d25a
- Service: https://services5.arcgis.com/4cgpd6caJYuDiTSW/arcgis/rest/services/T_Railway/FeatureServer
- Layer: `T'Railway` (`esriGeometryPolyline`)
- Owner: `cbs_gisplanning`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
