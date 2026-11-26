# Survey Points (f2f880)

WorldWideView Rust data-source package for `arcgis.f0c6110501fc.l1`.

ArcGIS FeatureServer layer 'SurveyPoints' from '2016/02/23 - Central Alabama Severe Weather'. February 23, 2016 Central Alabama Severe Weather

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f0c6110501fc43319dec6ec55ff490bc
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/02232016_CentralALSevereWx/FeatureServer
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
