# WaterBodies — BDB WB

WorldWideView Rust data-source package for `arcgis.07e44d1cdff5.l0`.

ArcGIS FeatureServer layer 'BDB_WB' from 'WaterBodies'. North Carolina Fisheries Management Waterbodies

- ArcGIS item: https://www.arcgis.com/home/item.html?id=07e44d1cdff544dc8e4f3f3a8bc4df73
- Service: https://services2.arcgis.com/kCu40SDxsCGcuUWO/arcgis/rest/services/WaterBodies/FeatureServer
- Layer: `BDB_WB` (`esriGeometryPolygon`)
- Owner: `mtgriffin1`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
