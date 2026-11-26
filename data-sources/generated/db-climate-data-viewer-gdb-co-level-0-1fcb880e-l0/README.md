# db_climate_data_viewer_gdb: co_level_0

WorldWideView Rust data-source package for `arcgis.1fcb880e50ee.l0`.

ArcGIS FeatureServer layer 'co_level_0' from 'db_climate_data_viewer_gdb'. Climate Database with processed CRU (Climatic Research Unit) temperature and precipitation data for Inter-American Development Bank (IDB) countries, developed to support the Climate Data Viewer platform.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1fcb880e50ee49cb8936f477666f54fd
- Service: https://services6.arcgis.com/sROlVM0rATIYgC6a/arcgis/rest/services/db_climate_data_viewer_gdb/FeatureServer
- Layer: `co_level_0` (`esriGeometryPolygon`)
- Owner: `WALTERCO@iadb.org_IDB_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
