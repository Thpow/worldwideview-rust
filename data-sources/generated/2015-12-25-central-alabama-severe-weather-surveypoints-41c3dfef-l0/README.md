# Survey Points (17baab)

WorldWideView Rust data-source package for `arcgis.41c3dfefd90b.l0`.

ArcGIS FeatureServer layer 'SurveyPoints' from '2015/12/25 - Central Alabama Severe Weather'. December 25, 2015 Central Alabama Severe Weather

- ArcGIS item: https://www.arcgis.com/home/item.html?id=41c3dfefd90b4c2aa686caca384dabb4
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/12252015_CentralALSevereWx/FeatureServer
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
