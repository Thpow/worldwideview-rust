# Town Boundary

WorldWideView Rust data-source package for `arcgis.773179c0da66.l0`.

ArcGIS FeatureServer layer 'TownBoundary' from 'Town Boundary'. This datalayer was created for the purposes of providing an up-to-date polygon version of the town boundaries for the 351 communites of the Commonwealth of Massachusetts. The legislative intent for some boundaries could not be mapped. Boundaries where that is true are identified in the attribute information.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=773179c0da6646f593307d6b7fb2659e
- Service: https://services3.arcgis.com/9eghs4bJoZAGYedu/arcgis/rest/services/Town_Boundary/FeatureServer
- Layer: `TownBoundary` (`esriGeometryPolygon`)
- Owner: `pkavaleski_wb`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
