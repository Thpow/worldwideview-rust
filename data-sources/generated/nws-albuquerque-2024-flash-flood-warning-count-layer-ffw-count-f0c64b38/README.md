# NWS Albuquerque - 2024 Flash Flood Warning Count Layer — FFW Count

WorldWideView Rust data-source package for `arcgis.f0c64b3873ca.l0`.

ArcGIS FeatureServer layer 'FFW_Count' from 'NWS Albuquerque - 2024 Flash Flood Warning Count Layer'. This feature layer shows the number of Flash Flood Warnings issued for a particular location in New Mexico during the 2024 North American Monsoon season. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f0c64b3873ca4ab9a2f5bbb4f9d38df2
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/FFW_Count/FeatureServer
- Layer: `FFW_Count` (`esriGeometryPolygon`)
- Owner: `NWS.ABQ_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
