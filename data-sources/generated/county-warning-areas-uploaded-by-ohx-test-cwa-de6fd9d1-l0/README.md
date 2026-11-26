# County Warning Areas (uploaded by OHX) — Test CWA

WorldWideView Rust data-source package for `arcgis.de6fd9d17cd7.l0`.

ArcGIS FeatureServer layer 'Test_CWA' from 'County Warning Areas (uploaded by OHX)'. This hosted feature layer for County Warning Areas was uploaded by WFO Nashville, TN from weather.gov/gis/CWABounds. An associated shapefile supports this hosted feature layer.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=de6fd9d17cd7452092efd60a5bb5c362
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/Test_CWA/FeatureServer
- Layer: `Test_CWA` (`esriGeometryPolygon`)
- Owner: `NWS.OHX_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
