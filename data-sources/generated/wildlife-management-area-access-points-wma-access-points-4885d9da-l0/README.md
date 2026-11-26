# Wildlife Management Area Access Points — WMA Access Points

WorldWideView Rust data-source package for `arcgis.4885d9da3289.l0`.

ArcGIS FeatureServer layer 'WMA Access Points' from 'Wildlife Management Area Access Points'. Wildlife Management Area access points are intersections between roads, or entrances, and Wildlife Management Area boundaries.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4885d9da3289434bb8d3244448be22c4
- Service: https://services1.arcgis.com/RbMX0mRVOFNTdLzd/arcgis/rest/services/WMA_AccessPoints/FeatureServer
- Layer: `WMA Access Points` (`esriGeometryPoint`)
- Owner: `Dacey.Mercer@maine.gov_maine`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
