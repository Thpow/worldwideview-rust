# NWS Albuquerque - 2023 Severe Weather Reports

WorldWideView Rust data-source package for `arcgis.e3916d1456ee.l0`.

ArcGIS FeatureServer layer 'NWS_Albuquerque_2023_Severe_Weather_Reports' from 'NWS Albuquerque - 2023 Severe Weather Reports'. This layer is a collection of local storm reports within New Mexico during 2022.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e3916d1456ee4ee78da8ee4262b4cfed
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/NWS_Albuquerque_2023_Severe_Weather_Reports/FeatureServer
- Layer: `NWS_Albuquerque_2023_Severe_Weather_Reports` (`esriGeometryPoint`)
- Owner: `NWS.ABQ_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
