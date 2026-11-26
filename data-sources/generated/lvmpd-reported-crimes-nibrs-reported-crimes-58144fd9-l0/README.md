# LVMPD Reported Crimes (NIBRS) — Reported Crimes

WorldWideView Rust data-source package for `arcgis.58144fd99a08.l0`.

ArcGIS FeatureServer layer 'Reported Crimes' from 'LVMPD Reported Crimes (NIBRS)'. Test

- ArcGIS item: https://www.arcgis.com/home/item.html?id=58144fd99a0842f4a67b684810f47d9f
- Service: https://services.arcgis.com/jjSk6t82vIntwDbs/arcgis/rest/services/LVMPD_Weekly_NIBRS_Crimes/FeatureServer
- Layer: `Reported Crimes` (`esriGeometryPoint`)
- Owner: `LVMPD_GIS_ADMIN`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
