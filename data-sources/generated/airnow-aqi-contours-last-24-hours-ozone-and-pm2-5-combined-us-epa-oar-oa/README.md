# AirNow – AQI Contours (Last 24 hours, Ozone and PM2.5 combined), US EPA, OAR, OAQPS: AirNow24Hr_Combined

WorldWideView Rust data-source package for `arcgis.ae6bb649e4dd.l0`.

ArcGIS FeatureServer layer 'AirNow24Hr_Combined' from 'AirNow – AQI Contours (Last 24 hours, Ozone and PM2.5 combined), US EPA, OAR, OAQPS'. This feature layer is updated hourly and reflects the latest AirNow AQI contours for the previous 24 hour period. The interpolated surfaces are for Ozone (O3) and Particulate Matter 2.5 (PM2.5) combined, and currently for the US only.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ae6bb649e4dd4b18bac4e5b0c3ba2e8a
- Service: https://services.arcgis.com/cJ9YHowT8TU7DUyn/arcgis/rest/services/AirNow24HrCombined/FeatureServer
- Layer: `AirNow24Hr_Combined` (`esriGeometryPolygon`)
- Owner: `OAR_OSAP_EPA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
