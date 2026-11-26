# Survey Points (98b810)

WorldWideView Rust data-source package for `arcgis.52ed21217104.l0`.

ArcGIS FeatureServer layer 'Survey Points' from '03142019_Tornadoes'. National Weather Service Birmingham, AL PRELIMINARY Storm Survey information regarding tornadoes from March 14, 2019

- ArcGIS item: https://www.arcgis.com/home/item.html?id=52ed2121710444bf9f5a4370325e3f37
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/03142019_Tornadoes/FeatureServer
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
