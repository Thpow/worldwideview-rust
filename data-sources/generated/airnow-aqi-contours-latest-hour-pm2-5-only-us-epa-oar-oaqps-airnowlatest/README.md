# AirNow – AQI Contours (Latest hour, PM2.5 only), US EPA, OAR, OAQPS — Air Now Latest PM25

WorldWideView Rust data-source package for `arcgis.47d857fe6dae.l0`.

ArcGIS FeatureServer layer 'AirNowLatest_PM25' from 'AirNow – AQI Contours (Latest hour, PM2.5 only), US EPA, OAR, OAQPS'. This feature layer is updated hourly and reflects the latest AirNow AQI contours for the most recent hour available. The interpolated surfaces are for Particulate Matter 2.5 (PM2.5) and currently for the US only.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=47d857fe6dae45c08fd7f8bbfb6c5a57
- Service: https://services.arcgis.com/cJ9YHowT8TU7DUyn/arcgis/rest/services/AirNowLatestContoursPM25/FeatureServer
- Layer: `AirNowLatest_PM25` (`esriGeometryPolygon`)
- Owner: `OAR_OSAP_EPA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
