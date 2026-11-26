# 2020 CentralAL Tornadoes — Survey Points

WorldWideView Rust data-source package for `arcgis.5cffa862368d.l0`.

ArcGIS FeatureServer layer 'Survey Points' from '2020_CentralAL_Tornadoes'. 2020 Alabama Tornadoes

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5cffa862368d474587e2d69b51c70d37
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/2020_CentralAL_Tornadoes/FeatureServer
- Layer: `Survey Points` (`esriGeometryPoint`)
- Owner: `NWS.BMX_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
