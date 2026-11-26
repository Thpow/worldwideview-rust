# tsunami hazard — tsunami shinsui

WorldWideView Rust data-source package for `arcgis.0593f1baac78.l0`.

ArcGIS FeatureServer layer 'tsunami_shinsui' from 'tsunami_hazard'. 国土数値情報 津波浸水想定区域データです。

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0593f1baac78434caa6157ff594c3455
- Service: https://services.arcgis.com/wlVTGRSYTzAbjjiC/arcgis/rest/services/Tsunamishinsuisoutei/FeatureServer
- Layer: `tsunami_shinsui` (`esriGeometryPolygon`)
- Owner: `Esri_JP_Content`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
