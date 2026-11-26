# Cell Service — CellTowers

WorldWideView Rust data-source package for `arcgis.6d7800e97dc6.l13`.

ArcGIS FeatureServer layer 'CellTowers' from 'Cell Service_WFL1'. A map of cell service coverage in the City of Winter Springs, Florida.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6d7800e97dc64597b3d878d23825bb58
- Service: https://services5.arcgis.com/hbtBppF7t3PpouVf/arcgis/rest/services/Cell_Service_WFL1/FeatureServer
- Layer: `CellTowers` (`esriGeometryPoint`)
- Owner: `WinterSpringsGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
