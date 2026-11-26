# Survey Points (a6eec5)

WorldWideView Rust data-source package for `arcgis.e606fbe64a30.l1`.

ArcGIS FeatureServer layer 'Survey Points' from '2019/01/19 - Central AL Tornadoes'. National Weather Service Birmingham, AL Storm Survey information regarding tornadoes from January 19, 2019.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e606fbe64a30411290292eb99b4d7926
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/01192019_Tornadoes/FeatureServer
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
