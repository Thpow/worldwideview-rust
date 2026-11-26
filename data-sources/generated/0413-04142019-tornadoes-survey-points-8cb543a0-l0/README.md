# Survey Points (0e9109)

WorldWideView Rust data-source package for `arcgis.8cb543a02e3f.l0`.

ArcGIS FeatureServer layer 'Survey Points' from '0413_04142019_Tornadoes'. National Weather Service Birmingham, AL PRELIMINARY Storm Survey information regarding tornadoes from April 13th through April 14th, 2019

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8cb543a02e3f46be98ab449ce7e6474e
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/0413_04142019_Tornadoes/FeatureServer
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
