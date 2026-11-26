# Survey Points (f0575a)

WorldWideView Rust data-source package for `arcgis.404c02dd507c.l1`.

ArcGIS FeatureServer layer 'SurveyPoints' from '2016/11/29 - Alabama Severe Weather'. November 29-30, 2016 Alabama Severe Weather

- ArcGIS item: https://www.arcgis.com/home/item.html?id=404c02dd507c4107847c213805a39911
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/1129_1130_2017ALSevereWx/FeatureServer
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
