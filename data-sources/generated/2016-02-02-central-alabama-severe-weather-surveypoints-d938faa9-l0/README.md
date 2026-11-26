# Survey Points (9e7d33)

WorldWideView Rust data-source package for `arcgis.d938faa9a983.l0`.

ArcGIS FeatureServer layer 'SurveyPoints' from '2016/02/02 - Central Alabama Severe Weather'. February 2, 2016 Central Alabama Severe Weather

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d938faa9a9834dc4898f777a2a73bc21
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/02022016_CentralALSevereWx/FeatureServer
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
