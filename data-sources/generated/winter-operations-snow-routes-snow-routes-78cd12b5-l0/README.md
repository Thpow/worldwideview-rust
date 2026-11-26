# Winter Operations Snow Routes

WorldWideView Rust data-source package for `arcgis.78cd12b509a3.l0`.

ArcGIS FeatureServer layer 'Snow Routes' from 'Winter Operations Snow Routes'. A feature layer used to store and display winter operations information. To be used in Public Snow Map starting October 2025.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=78cd12b509a348f38c2165e28fcd9079
- Service: https://services6.arcgis.com/bdPqSfflsdgFRVVM/arcgis/rest/services/Winter_Operations_Snow_Routes/FeatureServer
- Layer: `Snow Routes` (`esriGeometryPolyline`)
- Owner: `jbailey_syr`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
