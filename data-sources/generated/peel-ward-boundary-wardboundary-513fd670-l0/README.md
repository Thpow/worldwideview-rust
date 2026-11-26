# Peel Ward Boundary

WorldWideView Rust data-source package for `arcgis.513fd6703908.l0`.

ArcGIS FeatureServer layer 'WardBoundary' from 'Peel Ward Boundary'. Delineates the current municipal wards in the Region, each of which serves as a geopolitical boundary. The boundaries include information on Councillors, Mayors, and the Regional Chair.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=513fd67039084e2e987ef209576f7ed6
- Service: https://services6.arcgis.com/ONZht79c8QWuX759/arcgis/rest/services/Peel_Ward_Boundary/FeatureServer
- Layer: `WardBoundary` (`esriGeometryPolygon`)
- Owner: `shahir.alam@peelregion.ca_RegionofPeel`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
