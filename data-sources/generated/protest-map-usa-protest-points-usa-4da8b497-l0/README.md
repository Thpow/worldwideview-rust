# Protest Map USA — Protest points USA

WorldWideView Rust data-source package for `arcgis.4da8b497dbdf.l0`.

ArcGIS FeatureServer layer 'Protest_points_USA' from 'Protest Map USA'. Map of point data representing protests in America. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4da8b497dbdf405db1f1cf4693502158
- Service: https://services.arcgis.com/8vL8ZFWfQxhb4uIP/arcgis/rest/services/Protest_Map_USA/FeatureServer
- Layer: `Protest_points_USA` (`esriGeometryPoint`)
- Owner: `madison.roser@g.austincc.edu`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
