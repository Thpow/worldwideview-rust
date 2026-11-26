# Active Municipal Wildfire Prod — Municipal Wildfire

WorldWideView Rust data-source package for `arcgis.12fe594e28a0.l4`.

ArcGIS FeatureServer layer 'Municipal Wildfire' from 'Active Municipal Wildfire Prod'. Municipal reported wildfires enable consumers to get a more full picture of wildfire activity in the province of Alberta since the Government of Alberta is otherwise only involved in fires within the legislated Forest Protection Area of the province, and with municipal fires that the province has been requested to help with suppression on. This dat

- ArcGIS item: https://www.arcgis.com/home/item.html?id=12fe594e28a0470987f81efc46437a60
- Service: https://services.arcgis.com/Eb8P5h4CJk8utIBz/arcgis/rest/services/Active_Municipal_Wildfire_Prod/FeatureServer
- Layer: `Municipal Wildfire` (`esriGeometryPoint`)
- Owner: `WMBappServices`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
