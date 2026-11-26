# Planning Office Data Service2 — County Boundary (Line)

WorldWideView Rust data-source package for `arcgis.b1fa77f6e79f.l35`.

ArcGIS FeatureServer layer 'County Boundary (Line)' from 'Planning Office Data Service2'. Official Santa Clara County Planning Office data provided as a web-based Service.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b1fa77f6e79f4ccbbc34e737e1bc113d
- Service: https://services2.arcgis.com/tcv2cMrq63AgvbHF/arcgis/rest/services/PlanningOfficeDataService2/FeatureServer
- Layer: `County Boundary (Line)` (`esriGeometryPolyline`)
- Owner: `SCC.Planning.Office`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
