# 2018 Alabama Tornadoes — Survey Points

WorldWideView Rust data-source package for `arcgis.756c3c66ab91.l1`.

ArcGIS FeatureServer layer 'Survey Points' from '2018 Alabama Tornadoes'. 2018 Alabama Tornadoes

- ArcGIS item: https://www.arcgis.com/home/item.html?id=756c3c66ab914427b4efe8d7f0bfba59
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/2018_AlabamaTornadoes/FeatureServer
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
