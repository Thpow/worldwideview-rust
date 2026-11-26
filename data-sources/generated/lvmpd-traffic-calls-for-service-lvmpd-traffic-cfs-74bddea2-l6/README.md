# LVMPD Traffic Calls for Service — LVMPD Traffic CFS

WorldWideView Rust data-source package for `arcgis.74bddea2eab5.l6`.

ArcGIS FeatureServer layer 'LVMPD_Traffic_CFS' from 'LVMPD Traffic Calls for Service'. Traffic-related calls for service recorded by the Las Vegas Metropolitan Police Department, including incident locations, event details, and timing information.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=74bddea2eab54ab9b7102039fb4c8914
- Service: https://services.arcgis.com/jjSk6t82vIntwDbs/arcgis/rest/services/LVMPD_Traffic_CFS/FeatureServer
- Layer: `LVMPD_Traffic_CFS` (`esriGeometryPoint`)
- Owner: `LVMPD_GIS_ADMIN`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
