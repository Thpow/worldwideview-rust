# Evacuations active public — Evacuation Routes (llflores)

WorldWideView Rust data-source package for `arcgis.82168288dfe9.l1`.

ArcGIS FeatureServer layer 'Evacuation Routes' from 'Evacuations_active_public'. A public feature layer view used to view active evacuation routes, areas, and their status.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=82168288dfe948f5aa6d4cbfcd84677f
- Service: https://services.arcgis.com/xsicuXZ553tglig9/arcgis/rest/services/Evacuations_active_public_07074e59b3644d8b96c26e123a46e4a4/FeatureServer
- Layer: `Evacuation Routes` (`esriGeometryPolyline`)
- Owner: `llflores`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
