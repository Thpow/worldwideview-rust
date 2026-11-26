# Survey Points (df3d34)

WorldWideView Rust data-source package for `arcgis.4d664e9407f5.l0`.

ArcGIS FeatureServer layer 'Survey Points' from '2018/02/07 - Central Alabama Tornadoes'. National Weather Service Storm Survey information regarding tornadoes from February 7, 2018.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4d664e9407f547ddadf763033bf1a67e
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/02072018/FeatureServer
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
