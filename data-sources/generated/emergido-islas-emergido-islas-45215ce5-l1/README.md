# Emergido Islas

WorldWideView Rust data-source package for `arcgis.45215ce5e4e6.l1`.

ArcGIS FeatureServer layer 'Emergido Islas' from 'Emergido Islas'. Capa de polígonos de las zonas emergidas oceánicas para delimitar las áreas coralinas de Colombia, multiescala. Usar solo para este propósito.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=45215ce5e4e64ecb85aac241417e0428
- Service: https://services7.arcgis.com/GKny40YX8LUCGYz6/arcgis/rest/services/Emergido_Islas/FeatureServer
- Layer: `Emergido Islas` (`esriGeometryPolygon`)
- Owner: `siam_admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
