# CO Flood TTX18 BaseData NCR Cell Towers — Base Data Cell Tower

WorldWideView Rust data-source package for `arcgis.0c1366f04ac5.l0`.

ArcGIS FeatureServer layer 'Base Data Cell Tower' from 'COFloodTTX18_BaseData_NCRCellTowers'. This is an extract of the HIFLD Cell Tower layer, clipped by the NCR Region. Date of data April 9th 2018. We did this to mitigate an issue with the HIFLD layer. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0c1366f04ac542c3b11c12556bc267c5
- Service: https://services.arcgis.com/0ZRg6WRC7mxSLyKX/arcgis/rest/services/COFloodTTX18_BaseData_NCRCellTowers/FeatureServer
- Layer: `Base Data Cell Tower` (`esriGeometryPoint`)
- Owner: `pdoherty_napsg`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
