# edm outfall map data view — edm outfall map data

WorldWideView Rust data-source package for `arcgis.41f63441c5f7.l0`.

ArcGIS FeatureServer layer 'edm_outfall_map_data' from 'edm_outfall_map_data view'. Near real-time storm overflow event duration monitor (EDM) activity from Anglian Water Services. The purpose of this dataset is for display on the Anglian Water's spill map and for use internally.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=41f63441c5f740a886e043264f5c9179
- Service: https://services3.arcgis.com/VCOY1atHWVcDlvlJ/arcgis/rest/services/edm_outfall_map_data_view/FeatureServer
- Layer: `edm_outfall_map_data` (`esriGeometryPoint`)
- Owner: `aParsons_ANG`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
