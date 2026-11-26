# NWS Albuquerque - Flash Flood Warnings

WorldWideView Rust data-source package for `arcgis.3d8291bc6b80.l0`.

ArcGIS FeatureServer layer 'NWS_Albuquerque_Flash_Flood_Warnings' from 'NWS Albuquerque - Flash Flood Warnings'. This layer displays flash flood warnings issued within the state of New Mexico during the 2022 monsoon season. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3d8291bc6b804e5b8f18851e80642f79
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/NWS_Albuquerque_Flash_Flood_Warnings/FeatureServer
- Layer: `NWS_Albuquerque_Flash_Flood_Warnings` (`esriGeometryPolygon`)
- Owner: `NWS.ABQ_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
