# AirNow Monitoring Site Data (Latest hour – Ozone and PM only), US EPA, OAR, OAQPS: Air_Now_Current_Site_Data

WorldWideView Rust data-source package for `arcgis.e610745cfbd9.l0`.

ArcGIS FeatureServer layer 'Air_Now_Current_Site_Data' from 'AirNow Monitoring Site Data (Latest hour – Ozone and PM only), US EPA, OAR, OAQPS'. This US EPA feature layer is updated hourly and reflects the latest hour of air quality data received from each monitoring site that reports to AirNow. The concentration and AQI values are for Ozone and Particulate Matter (PM) only.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e610745cfbd9441dbf7d84f55c41448b
- Service: https://services.arcgis.com/cJ9YHowT8TU7DUyn/arcgis/rest/services/Air_Now_Current_Monitors_Ozone_and_PM/FeatureServer
- Layer: `Air_Now_Current_Site_Data` (`esriGeometryPoint`)
- Owner: `OAR_OSAP_EPA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
