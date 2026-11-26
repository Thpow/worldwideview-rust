# BLCMP GIS Viewer FFSL — Local Noxious Weed Points

WorldWideView Rust data-source package for `arcgis.84b9b3f7f0be.l12`.

ArcGIS FeatureServer layer 'Local Noxious Weed Points' from 'BLCMP_GIS_Viewer_FFSL'. Layers for the Bear Lake CMP GIS Data Viewer map and web app.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=84b9b3f7f0be449a8c72c12f1a714b54
- Service: https://services.arcgis.com/ZzrwjTRez6FJiOq4/arcgis/rest/services/BLCMP_GIS_Viewer_FFSL/FeatureServer
- Layer: `Local Noxious Weed Points` (`esriGeometryPoint`)
- Owner: `rjohnson_swca`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
