# AirNow – AQI Contours (Latest hour, Ozone and PM2.5 combined), US EPA, OAR, OAQPS: AirNowLatest_Combined

WorldWideView Rust data-source package for `arcgis.ad7046a2b385.l0`.

ArcGIS FeatureServer layer 'AirNowLatest_Combined' from 'AirNow – AQI Contours (Latest hour, Ozone and PM2.5 combined), US EPA, OAR, OAQPS'. This feature layer is updated hourly and reflects the latest AirNow AQI contours for the most recent hour available. The interpolated surfaces are for Ozone (O3) and Particulate Matter 2.5 (PM2.5) combined, and currently for the US only.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ad7046a2b3854c25aea8945b3baac0a7
- Service: https://services.arcgis.com/cJ9YHowT8TU7DUyn/arcgis/rest/services/AirNowLatestContoursCombined/FeatureServer
- Layer: `AirNowLatest_Combined` (`esriGeometryPolygon`)
- Owner: `OAR_OSAP_EPA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
