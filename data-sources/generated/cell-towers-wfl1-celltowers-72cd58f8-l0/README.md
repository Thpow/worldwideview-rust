# Cell Towers (Winter Springs GIS)

WorldWideView Rust data-source package for `arcgis.72cd58f8344d.l0`.

ArcGIS FeatureServer layer 'CellTowers' from 'Cell Towers_WFL1'. Cell Towers around the City of Winter Springs

- ArcGIS item: https://www.arcgis.com/home/item.html?id=72cd58f8344d4549a2b13c6b0cb8c605
- Service: https://services5.arcgis.com/hbtBppF7t3PpouVf/arcgis/rest/services/Cell_Towers_WFL1/FeatureServer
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
