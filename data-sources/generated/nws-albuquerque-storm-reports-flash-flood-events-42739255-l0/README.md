# NWS Albuquerque - Storm Reports — Flash Flood Events

WorldWideView Rust data-source package for `arcgis.42739255659a.l0`.

ArcGIS FeatureServer layer 'Flash_Flood_Events' from 'NWS Albuquerque - Storm Reports'. This layer features all severe weather local storm reports within the state of New Mexico during the 2022 monsoon season. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=42739255659a4cbc84b5d45933a6624f
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/Flash_Flood_Events/FeatureServer
- Layer: `Flash_Flood_Events` (`esriGeometryPoint`)
- Owner: `NWS.ABQ_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
