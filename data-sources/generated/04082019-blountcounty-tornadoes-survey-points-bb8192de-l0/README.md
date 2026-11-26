# Survey Points (7e9465)

WorldWideView Rust data-source package for `arcgis.bb8192de7aee.l0`.

ArcGIS FeatureServer layer 'Survey Points' from '04082019_BlountCounty_Tornadoes'. National Weather Service Birmingham, AL PRELIMINARY Storm Survey information regarding tornadoes from April 8, 2019 in Blount County.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bb8192de7aee4fcd9f9e17fef30f670b
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/04082019_BlountCounty_Tornadoes/FeatureServer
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
