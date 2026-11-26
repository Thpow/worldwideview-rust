# Evacuations active public — Evacuation Routes (tbingham)

WorldWideView Rust data-source package for `arcgis.8c9dbde7bf8e.l1`.

ArcGIS FeatureServer layer 'Evacuation Routes' from 'Evacuations_active_public'. A public feature layer view used to view active evacuation routes, areas, and their status.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8c9dbde7bf8e4098b24bfd7b9fc701fe
- Service: https://services7.arcgis.com/Uwyw37ql2fL8p2wi/arcgis/rest/services/Evacuations_active_public_3a3cf46f86234c4a83c3190200efe22b/FeatureServer
- Layer: `Evacuation Routes` (`esriGeometryPolyline`)
- Owner: `tbingham`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
