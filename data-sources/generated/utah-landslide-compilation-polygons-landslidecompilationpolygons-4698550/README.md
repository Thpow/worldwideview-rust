# Utah Landslide Compilation Polygons

WorldWideView Rust data-source package for `arcgis.4698550fd2aa.l0`.

ArcGIS FeatureServer layer 'LandslideCompilationPolygons' from 'Utah Landslide Compilation Polygons'. Landslide deposit information of Utah compiled by the Utah Geological Survey (UGS).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4698550fd2aa4029bc295f7e0051780e
- Service: https://services1.arcgis.com/99lidPhWCzftIe9K/arcgis/rest/services/LandslideCompilationPolygons/FeatureServer
- Layer: `LandslideCompilationPolygons` (`esriGeometryPolygon`)
- Owner: `UtahAGRC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
