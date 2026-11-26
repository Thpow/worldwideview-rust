# LVMPD Reported NIBRS Crimes — Reported NIBRS Crime

WorldWideView Rust data-source package for `arcgis.c1ec788896ae.l0`.

ArcGIS FeatureServer layer 'Reported NIBRS Crime' from 'LVMPD Reported NIBRS Crimes'. Reported NIBRS crime incidents for the Las Vegas Metropolitan Police Department area, including location, offense classification, and update information.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c1ec788896ae46e0b896b72cb98e7ae8
- Service: https://services.arcgis.com/jjSk6t82vIntwDbs/arcgis/rest/services/Weekly_Public_Crimes/FeatureServer
- Layer: `Reported NIBRS Crime` (`esriGeometryPoint`)
- Owner: `LVMPD_GIS_ADMIN`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
