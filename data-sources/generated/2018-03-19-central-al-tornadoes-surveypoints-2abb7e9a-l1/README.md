# Survey Points (c1189f)

WorldWideView Rust data-source package for `arcgis.2abb7e9ab1a8.l1`.

ArcGIS FeatureServer layer 'SurveyPoints' from '2018/03/19 - Central AL Tornadoes'. National Weather Service Birmingham, AL Storm Survey information regarding tornadoes from March 19, 2018.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2abb7e9ab1a84867b4909d8f55cd5ca2
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/03192018/FeatureServer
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
