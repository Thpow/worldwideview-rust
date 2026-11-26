# 04272011 All Survey Points — 04272011 Survey Points

WorldWideView Rust data-source package for `arcgis.19664b0d7147.l0`.

ArcGIS FeatureServer layer '04272011_SurveyPoints' from '04272011_AllSurveyPoints'. April 27, 2011 Storm Survey points from the National Weather Service.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=19664b0d714749888386165fdd5851ea
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/04272011_AllSurveyPoints/FeatureServer
- Layer: `04272011_SurveyPoints` (`esriGeometryPoint`)
- Owner: `NWS.BMX_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
