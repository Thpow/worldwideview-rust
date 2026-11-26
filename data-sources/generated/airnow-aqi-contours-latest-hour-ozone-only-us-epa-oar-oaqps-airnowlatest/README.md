# AirNow – AQI Contours (Latest hour, Ozone only), US EPA, OAR, OAQPS — Air Now Latest Ozone

WorldWideView Rust data-source package for `arcgis.46fe3aca4305.l0`.

ArcGIS FeatureServer layer 'AirNowLatest_Ozone' from 'AirNow – AQI Contours (Latest hour, Ozone only), US EPA, OAR, OAQPS'. This feature layer is updated hourly and reflects the latest AirNow AQI contours for the most recent hour available. The interpolated surfaces are for Ozone (O3) and currently for the US only.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=46fe3aca430546f780db68efb2818d05
- Service: https://services.arcgis.com/cJ9YHowT8TU7DUyn/arcgis/rest/services/AirNowLatestContoursOzone/FeatureServer
- Layer: `AirNowLatest_Ozone` (`esriGeometryPolygon`)
- Owner: `OAR_OSAP_EPA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
