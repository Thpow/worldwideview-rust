# MODIS(By Hours) — MODIS Thermal (Last 48 hours)

WorldWideView Rust data-source package for `arcgis.51824776a99a.l0`.

ArcGIS FeatureServer layer 'MODIS Thermal (Last 48 hours)' from 'MODIS(ByHours)'. Thermal activity detected by the MODIS sensors on the NASA Aqua and Terra satellites during the last 48 hours.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=51824776a99a4fd2aa1a5a99efd5583c
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/MODIS_Thermal_v1/FeatureServer
- Layer: `MODIS Thermal (Last 48 hours)` (`esriGeometryPoint`)
- Owner: `dassali_nifc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
