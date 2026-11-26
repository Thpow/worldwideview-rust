# NWS Albuquerque - 2024 Monsoon Flash Flood Warning Polygons

WorldWideView Rust data-source package for `arcgis.c63427390d24.l0`.

ArcGIS FeatureServer layer 'Flash_Flood_Warning_Polygons' from 'NWS Albuquerque - 2024 Monsoon Flash Flood Warning Polygons'. Flash Flood Warnings issued in New Mexico during the 2024 North American Monsoon season. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c63427390d2446699ff2fa10ec7770e8
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/Flash_Flood_Warning_Polygons/FeatureServer
- Layer: `Flash_Flood_Warning_Polygons` (`esriGeometryPolygon`)
- Owner: `NWS.ABQ_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
