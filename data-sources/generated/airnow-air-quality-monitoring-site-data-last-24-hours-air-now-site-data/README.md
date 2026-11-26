# AirNow Air Quality Monitoring Site Data (Last 24 hours) — Air Now Site Data

WorldWideView Rust data-source package for `arcgis.394b9bf591e1.l0`.

ArcGIS FeatureServer layer 'Air_Now_Site_Data' from 'AirNow Air Quality Monitoring Site Data (Last 24 hours)'. This US EPA feature layer is updated hourly and reflects the last 24 hours of air quality data received from monitoring sites that report to AirNow.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=394b9bf591e14596bb57b9085b425f7d
- Service: https://services.arcgis.com/cJ9YHowT8TU7DUyn/arcgis/rest/services/Air_Now_Monitor_Data_Public/FeatureServer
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
