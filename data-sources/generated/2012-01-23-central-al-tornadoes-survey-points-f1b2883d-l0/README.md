# Survey Points (d46814)

WorldWideView Rust data-source package for `arcgis.f1b2883db90f.l0`.

ArcGIS FeatureServer layer 'Survey Points' from '2012/01/23 - Central AL Tornadoes'. National Weather Service Birmingham, AL Storm Survey information regarding tornadoes from January 23, 2012

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f1b2883db90f475aa04f3a484db5e3cc
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/01232012_Tornadoes/FeatureServer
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
