# MODIS Thermal - Last 48 hours

WorldWideView Rust data-source package for `arcgis.f6331c3c4677.l0`.

ArcGIS FeatureServer layer 'MODIS Thermal (Last 48 hours)' from 'MODIS Thermal - Last 48 hours'. Thermal activity detected by the MODIS sensors on the NASA Aqua and Terra satellites during the last 48 hours.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f6331c3c467744fe97acee501b139f7d
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/MODIS_Thermal_v1/FeatureServer
- Layer: `MODIS Thermal (Last 48 hours)` (`esriGeometryPoint`)
- Owner: `CA_Office_of_Emergency_Services_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
