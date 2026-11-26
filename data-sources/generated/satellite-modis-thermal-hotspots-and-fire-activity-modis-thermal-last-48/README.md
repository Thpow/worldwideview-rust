# Satellite (MODIS) Thermal Hotspots and Fire Activity — MODIS Thermal (Last 48 hours)

WorldWideView Rust data-source package for `arcgis.b8f4033069f1.l0`.

ArcGIS FeatureServer layer 'MODIS Thermal (Last 48 hours)' from 'Satellite (MODIS) Thermal Hotspots and Fire Activity'. Global thermal activity detected by the MODIS sensor on the NASA Aqua satellite during the last 48 hours and 7 days.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b8f4033069f141729ffb298b7418b653
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/MODIS_Thermal_v1/FeatureServer
- Layer: `MODIS Thermal (Last 48 hours)` (`esriGeometryPoint`)
- Owner: `esri_livefeeds2`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
