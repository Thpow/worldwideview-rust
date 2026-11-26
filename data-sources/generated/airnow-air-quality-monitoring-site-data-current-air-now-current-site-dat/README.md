# AirNow Air Quality Monitoring Site Data (Current) — Air Now Current Site Data

WorldWideView Rust data-source package for `arcgis.b8f2764f1e3d.l0`.

ArcGIS FeatureServer layer 'Air_Now_Current_Site_Data' from 'AirNow Air Quality Monitoring Site Data (Current)'.  This US EPA feature layer is updated hourly and reflects the latest hour of air quality data received from monitoring sites that report to AirNow.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b8f2764f1e3d4a07aa1489112abd1d83
- Service: https://services.arcgis.com/cJ9YHowT8TU7DUyn/arcgis/rest/services/Air%20Now%20Current%20Monitor%20Data%20Public/FeatureServer
- Layer: `Air_Now_Current_Site_Data` (`esriGeometryPoint`)
- Owner: `egp_admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
