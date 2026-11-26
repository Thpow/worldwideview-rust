# edm map data view — edm map data

WorldWideView Rust data-source package for `arcgis.7832ff93ee14.l0`.

ArcGIS FeatureServer layer 'edm_map_data' from 'edm_map_data view'. Near real-time storm overflow event duration monitor (EDM) activity from Anglian Water Services. This dataset shows the locations of the monitors themselves and not the point of overflow discharge.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7832ff93ee1448db81a89b0b4b519f95
- Service: https://services3.arcgis.com/VCOY1atHWVcDlvlJ/arcgis/rest/services/edm_map_data_view/FeatureServer
- Layer: `edm_map_data` (`esriGeometryPoint`)
- Owner: `aParsons_ANG`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
