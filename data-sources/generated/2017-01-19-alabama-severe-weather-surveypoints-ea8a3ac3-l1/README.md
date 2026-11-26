# Survey Points (b42ed6)

WorldWideView Rust data-source package for `arcgis.ea8a3ac3b6e8.l1`.

ArcGIS FeatureServer layer 'SurveyPoints' from '2017/01/19 - Alabama Severe Weather'. January 19-22, 2017 Alabama Severe Weather

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ea8a3ac3b6e842fe9b7d88b4c559a25c
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/0119_0122_2017ALSevereWx/FeatureServer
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
