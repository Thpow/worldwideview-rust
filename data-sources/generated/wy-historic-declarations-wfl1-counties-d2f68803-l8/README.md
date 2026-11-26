# WY Historic Declarations — Counties

WorldWideView Rust data-source package for `arcgis.d2f68803c206.l8`.

ArcGIS FeatureServer layer 'Counties' from 'WY Historic Declarations_WFL1'. Basemaps for Historic Declarations viewer for Wyoming, intended for use in State Profile

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d2f68803c2064f8eada82ec56aa972af
- Service: https://services.arcgis.com/XG15cJAlne2vxtgt/arcgis/rest/services/WY_Historic_Declarations_WFL1/FeatureServer
- Layer: `Counties` (`esriGeometryPolygon`)
- Owner: `FEMA_Region8_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
