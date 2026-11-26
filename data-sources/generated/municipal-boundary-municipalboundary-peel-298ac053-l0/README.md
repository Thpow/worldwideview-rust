# Municipal Boundary — Municipal Boundary Peel

WorldWideView Rust data-source package for `arcgis.298ac053a250.l0`.

ArcGIS FeatureServer layer 'MunicipalBoundary_Peel' from 'Municipal Boundary'. The boundaries of the municipalities within the Region of Peel for mapping purposes, policy formulation, and analysis.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=298ac053a25041098fcde24bd7ef95ef
- Service: https://services6.arcgis.com/ONZht79c8QWuX759/arcgis/rest/services/Municipal_Boundary/FeatureServer
- Layer: `MunicipalBoundary_Peel` (`esriGeometryPolygon`)
- Owner: `shahir.alam@peelregion.ca_RegionofPeel`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
