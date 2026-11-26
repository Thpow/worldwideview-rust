# AirNow Monitoring Site Data (Last 24 hours – Ozone and PM only), US EPA, OAR, OAQPS — Air Now

WorldWideView Rust data-source package for `arcgis.6568bde34140.l0`.

ArcGIS FeatureServer layer 'Air_Now_Site_Data' from 'AirNow Monitoring Site Data (Last 24 hours – Ozone and PM only), US EPA, OAR, OAQPS'. This US EPA feature layer is updated hourly and reflects the last 24 hours of air quality data received for each monitoring site that reports to AirNow. The concentration and AQI values are for Ozone and Particulate Matter (PM) only.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6568bde341404076b13898381f383c43
- Service: https://services.arcgis.com/cJ9YHowT8TU7DUyn/arcgis/rest/services/Air_Now_Monitors_Ozone_and_PM/FeatureServer
- Layer: `Air_Now_Site_Data` (`esriGeometryPoint`)
- Owner: `OAR_OSAP_EPA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
