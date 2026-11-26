# Survey Points (f70e6b)

WorldWideView Rust data-source package for `arcgis.0c636fa272f0.l1`.

ArcGIS FeatureServer layer 'Survey Points' from '03312020_CentralAL_Tornadoes'. National Weather Service Birmingham, AL PRELIMINARY Storm Survey information regarding tornadoes on specific storm dates across Central Alabama.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0c636fa272f04278a2bc88918be742cd
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/03312020_CentralAL_Tornadoes/FeatureServer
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
