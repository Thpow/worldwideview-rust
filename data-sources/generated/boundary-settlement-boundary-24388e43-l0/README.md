# Settlement Boundary

WorldWideView Rust data-source package for `arcgis.24388e438b59.l0`.

ArcGIS FeatureServer layer 'Settlement Boundary' from 'Boundary'. Settlement and Municipal boundaries

- ArcGIS item: https://www.arcgis.com/home/item.html?id=24388e438b59434995da6c278ba4f43a
- Service: https://services.arcgis.com/ExP11I9o3OS7Krz9/arcgis/rest/services/Boundary/FeatureServer
- Layer: `Settlement Boundary` (`esriGeometryPolygon`)
- Owner: `WoolwichGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
