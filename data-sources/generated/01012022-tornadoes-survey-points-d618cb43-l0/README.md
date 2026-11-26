# Survey Points

WorldWideView Rust data-source package for `arcgis.d618cb431fa7.l0`.

ArcGIS FeatureServer layer 'Survey Points' from '01012022_Tornadoes'. National Weather Service Storm Survey information regarding tornadoes from January 1, 2022.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d618cb431fa7449bb1c3d2811c3a17b7
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/01012022_Tornadoes/FeatureServer
- Layer: `Survey Points` (`esriGeometryPoint`)
- Owner: `NWS.LMK_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
