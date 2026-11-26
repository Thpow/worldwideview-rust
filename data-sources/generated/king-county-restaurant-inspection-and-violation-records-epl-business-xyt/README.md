# King County Restaurant Inspection and Violation Records — EPL Business XY Table To Point

WorldWideView Rust data-source package for `arcgis.d8550f589c13.l0`.

ArcGIS FeatureServer layer 'EPL_Business_XYTableToPoint' from 'King County Restaurant Inspection and Violation Records'. This service offers detailed spatial and tabular data on King County-area restaurant locations, inspections, and violations to support regulatory enforcement and public transparency.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d8550f589c13480590fdbba81e7326d6
- Service: https://services.arcgis.com/Ej0PsM5Aw677QF1W/arcgis/rest/services/EPL_BusinessPoint/FeatureServer
- Layer: `EPL_Business_XYTableToPoint` (`esriGeometryPoint`)
- Owner: `KingCounty`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
