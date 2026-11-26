# Hurricane Debby Flash Flood Warnings — Flash Flood Warnings Debby VA

WorldWideView Rust data-source package for `arcgis.7ccc710ff67a.l0`.

ArcGIS FeatureServer layer 'Flash_Flood_Warnings_Debby_VA' from 'Hurricane Debby Flash Flood Warnings: Virginia'. Provides detailed geographic information on flash flood warnings issued by the National Weather Service in Virginia during the Debby storm event, including severity and timing data.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7ccc710ff67a41fba514cd16e83bf5de
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/Flash_Flood_Warnings_Debby_VA/FeatureServer
- Layer: `Flash_Flood_Warnings_Debby_VA` (`esriGeometryPolygon`)
- Owner: `NWS.RHA_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
