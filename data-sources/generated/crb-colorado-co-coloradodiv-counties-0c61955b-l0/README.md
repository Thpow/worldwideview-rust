# CRB Colorado — CO ColoradoDiv Counties

WorldWideView Rust data-source package for `arcgis.0c61955b889a.l0`.

ArcGIS FeatureServer layer 'CO_ColoradoDiv_Counties' from 'CRB_Colorado'. The Colorado dataset was collected as part of the Colorado River Basin Agricultural Water Governance Project through a collaboration between the Environmental Defense Fund and Colorado State University, Fort Collins, CO.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0c61955b889a4c069eb40d78b56f0f93
- Service: https://services1.arcgis.com/KNdRU5cN6ENqCTjk/arcgis/rest/services/CRB_Colorado_gdb/FeatureServer
- Layer: `CO_ColoradoDiv_Counties` (`esriGeometryPolygon`)
- Owner: `jlc4_CSUrams8`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
