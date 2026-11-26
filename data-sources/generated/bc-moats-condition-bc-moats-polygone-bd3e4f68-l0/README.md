# BC Moats condition — BC Moats polygone

WorldWideView Rust data-source package for `arcgis.bd3e4f68c2c0.l0`.

ArcGIS FeatureServer layer 'BC_Moats_polygone' from 'BC Moats condition'. Polygons representing the condition of the inner Iya in Benin City. Data is based on RGB drone LiDAR and a ground survey.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bd3e4f68c2c049e1a69826c5ab34f1cb
- Service: https://services2.arcgis.com/QkOAoxrOMDrLxoNk/arcgis/rest/services/BC_Moats_condition/FeatureServer
- Layer: `BC_Moats_polygone` (`esriGeometryPolygon`)
- Owner: `IT_ADMIN_MOWAA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
