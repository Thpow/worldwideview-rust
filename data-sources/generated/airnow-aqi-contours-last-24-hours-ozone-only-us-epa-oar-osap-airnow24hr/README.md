# AirNow – AQI Contours (Last 24 hours, Ozone only), US EPA, OAR, OSAP — AirNow24Hr Ozone

WorldWideView Rust data-source package for `arcgis.865da054330a.l0`.

ArcGIS FeatureServer layer 'AirNow24Hr_Ozone' from 'AirNow – AQI Contours (Last 24 hours, Ozone only), US EPA, OAR, OSAP'. This feature layer is updated hourly and reflects the latest AirNow AQI contours for the previous 24 hour period. The interpolated surfaces are for Ozone (O3) and currently for the US only.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=865da054330a4ac7a4c9442bcf00e01d
- Service: https://services.arcgis.com/cJ9YHowT8TU7DUyn/arcgis/rest/services/AirNow24HrOzone/FeatureServer
- Layer: `AirNow24Hr_Ozone` (`esriGeometryPolygon`)
- Owner: `OAR_OSAP_EPA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
