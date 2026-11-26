# Flash Flood Warnings

WorldWideView Rust data-source package for `arcgis.fb91074dc2eb.l0`.

ArcGIS FeatureServer layer 'wwa_202106250000_202106270000' from 'Flash Flood Warnings'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fb91074dc2eb4f698f7dc527cbb7e597
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/Flash_Flood_Warnings/FeatureServer
- Layer: `wwa_202106250000_202106270000` (`esriGeometryPolygon`)
- Owner: `NWS.LSX_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
