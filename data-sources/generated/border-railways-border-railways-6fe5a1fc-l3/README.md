# Border Railways

WorldWideView Rust data-source package for `arcgis.6fe5a1fc9063.l3`.

ArcGIS FeatureServer layer 'Border Railways' from 'Border Railways'. To display the Bordering Railways of Pittsylvania County for Pittsylvania County E-911, Pittsylvania County Departments and the Pittsylvania County GIS Website for Public Use.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6fe5a1fc9063487491224ca0df8bc17b
- Service: https://services2.arcgis.com/mTpBDvIjv8OhMDVd/arcgis/rest/services/Border_Railways/FeatureServer
- Layer: `Border Railways` (`esriGeometryPolyline`)
- Owner: `barryguidry`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
