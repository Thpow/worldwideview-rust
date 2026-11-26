# evacuation Routes (matthewj napierport)

WorldWideView Rust data-source package for `arcgis.a89b73fb35f1.l0`.

ArcGIS FeatureServer layer 'Evacuation Routes' from 'evacuationRoutes'. Tsunami evacuation routes

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a89b73fb35f14e66ba5c1df69d0d644b
- Service: https://services8.arcgis.com/V9zL6jzLdVCgrx6S/arcgis/rest/services/evacuationRoutes/FeatureServer
- Layer: `Evacuation Routes` (`esriGeometryPolyline`)
- Owner: `matthewj_napierport`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
