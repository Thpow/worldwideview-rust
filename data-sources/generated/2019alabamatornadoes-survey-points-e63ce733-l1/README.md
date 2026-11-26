# 2019 Alabama Tornadoes — Survey Points

WorldWideView Rust data-source package for `arcgis.e63ce733888e.l1`.

ArcGIS FeatureServer layer 'Survey Points' from '2019AlabamaTornadoes'. 2019 Alabama Tornadoes

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e63ce733888e4ad6b457f02b4e58f527
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/2019AlabamaTornadoes/FeatureServer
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
