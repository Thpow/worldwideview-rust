# PRT Routes - Current (by route) — PRT routes current route

WorldWideView Rust data-source package for `arcgis.aa9a0291d107.l0`.

ArcGIS FeatureServer layer 'PRT_routes_current_route' from 'PRT Routes - Current (by route)'. Pittsburgh Regional Transit bus, rail, and incline routes and basic service information for the full system and by individual route.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=aa9a0291d107413ba08f6d9e5b110696
- Service: https://services3.arcgis.com/544gNI3xxlFIWuTc/arcgis/rest/services/PRT_Routes_Current_by_route/FeatureServer
- Layer: `PRT_routes_current_route` (`esriGeometryPolyline`)
- Owner: `gisadmin_PRT`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
