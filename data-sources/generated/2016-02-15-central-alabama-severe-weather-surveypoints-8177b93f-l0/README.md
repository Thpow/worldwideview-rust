# Survey Points (309e82)

WorldWideView Rust data-source package for `arcgis.8177b93f4fca.l0`.

ArcGIS FeatureServer layer 'SurveyPoints' from '2016/02/15 -  Central Alabama Severe Weather'. February 15, 2016 Central Alabama Severe Weather

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8177b93f4fca44ceb3d34414ac024da5
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/02152016_CentralALSevereWx/FeatureServer
- Layer: `SurveyPoints` (`esriGeometryPoint`)
- Owner: `NWS.BMX_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
