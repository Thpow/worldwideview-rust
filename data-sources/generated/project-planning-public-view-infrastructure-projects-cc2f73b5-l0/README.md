# Project Planning Public View — Infrastructure Projects

WorldWideView Rust data-source package for `arcgis.cc2f73b59e71.l0`.

ArcGIS FeatureServer layer 'Infrastructure Projects' from 'Project Planning Public View'. A feature layer of capital planning and construction projects that have been funded and are either in the design or construction phase of the project. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cc2f73b59e714fadabcc8be990c664bc
- Service: https://services5.arcgis.com/7WaXTZEsI88qiQGw/arcgis/rest/services/Project_Planning_Public_View/FeatureServer
- Layer: `Infrastructure Projects` (`esriGeometryPolygon`)
- Owner: `wsims6_GTFacilities`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
