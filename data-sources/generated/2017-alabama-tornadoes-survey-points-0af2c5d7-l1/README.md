# 2017 Alabama Tornadoes — Survey Points

WorldWideView Rust data-source package for `arcgis.0af2c5d77bdb.l1`.

ArcGIS FeatureServer layer 'Survey Points' from '2017 Alabama Tornadoes'. National Weather Service storm survey data for tornadoes throughout the State of Alabama in 2017. Also included are Local Storm Reports throughout 2017 across the State of Alabama.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0af2c5d77bdb42ed92008943487c1cdf
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/2017_AlabamaTornadoes/FeatureServer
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
