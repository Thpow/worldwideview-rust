# Survey Points (304d77)

WorldWideView Rust data-source package for `arcgis.c25f91615db4.l1`.

ArcGIS FeatureServer layer 'SurveyPoints' from '2016/03/01 - Central Alabama Severe Weather'. March 1, 2016 Central Alabama Severe Weather

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c25f91615db447ab9e5b1d74e2b36f4c
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/03012016_CentralALSevereWx/FeatureServer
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
