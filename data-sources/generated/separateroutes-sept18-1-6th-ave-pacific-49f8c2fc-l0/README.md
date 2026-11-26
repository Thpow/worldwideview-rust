# Separate Routes Sept18 — 1 6th Ave-Pacific

WorldWideView Rust data-source package for `arcgis.49f8c2fcc4ce.l0`.

ArcGIS FeatureServer layer '1 6th Ave-Pacific' from 'SeparateRoutes_Sept18'. Pierce Transit routes. Every route as a separate feature class

- ArcGIS item: https://www.arcgis.com/home/item.html?id=49f8c2fcc4ce48df82ebbd3dda174ca6
- Service: https://services2.arcgis.com/fBDXdj7Zh91YF2mv/arcgis/rest/services/SeparateRoutes_Mar18/FeatureServer
- Layer: `1 6th Ave-Pacific` (`esriGeometryPolyline`)
- Owner: `joperez_piercetransit`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
