# IL DOT Winter Road Conditions — Wrc Maintenance Section Routes

WorldWideView Rust data-source package for `arcgis.4120fe1943d9.l2`.

ArcGIS FeatureServer layer 'WrcMaintenanceSectionRoutes' from 'IL DOT Winter Road Conditions'. Winter road conditions based on maintenance section routes. Originates from year-end Roads data where maintenance section routes are divided by District. Several road segments have been transferred to adjacent District that plow them. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4120fe1943d9414bba20756391aa13d9
- Service: https://services2.arcgis.com/aIrBD8yn1TDTEXoz/arcgis/rest/services/IL_DOT_Winter_Road_Conditions_/FeatureServer
- Layer: `WrcMaintenanceSectionRoutes` (`esriGeometryPolyline`)
- Owner: `IDOTAdmin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
