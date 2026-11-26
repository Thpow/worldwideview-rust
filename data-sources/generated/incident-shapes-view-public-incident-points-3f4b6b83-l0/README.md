# Incident Shapes View (Public) — Incident Points

WorldWideView Rust data-source package for `arcgis.3f4b6b8346da.l0`.

ArcGIS FeatureServer layer 'Incident Points' from 'Incident Shapes View (PUBLIC)'. Points, Lines, and Polygons related to active/ongoing/past incidents that required OES interaction. PUBLIC VIEW dataset.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3f4b6b8346da47b987038bb186a9db42
- Service: https://services9.arcgis.com/u6DhOkbNl0FeW1NE/arcgis/rest/services/Incident_Shapes_(PUBLIC)/FeatureServer
- Layer: `Incident Points` (`esriGeometryPoint`)
- Owner: `RTrapp_OES`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
