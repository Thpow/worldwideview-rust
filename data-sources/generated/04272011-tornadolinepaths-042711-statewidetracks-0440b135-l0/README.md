# 042711 Statewide Tracks

WorldWideView Rust data-source package for `arcgis.0440b135b8f5.l0`.

ArcGIS FeatureServer layer '042711_StatewideTracks' from '04272011_TornadoLinePaths'. April 27, 2011 Statewide Tornado Line Paths from the National Weather Service.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0440b135b8f54757a5867246f9900bb1
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/04272011_TornadoLinePaths/FeatureServer
- Layer: `042711_StatewideTracks` (`esriGeometryPolyline`)
- Owner: `NWS.BMX_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
