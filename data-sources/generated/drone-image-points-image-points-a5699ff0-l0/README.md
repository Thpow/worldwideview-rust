# Drone Image Points

WorldWideView Rust data-source package for `arcgis.a5699ff0831e.l0`.

ArcGIS FeatureServer layer 'Image_Points' from 'Drone Image Points'. Photos from drone flights conducted by (and on-behalf of) the Iowa DOT in response to 2019 flooding.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a5699ff0831e4ee9ad3f6693de8f281d
- Service: https://services.arcgis.com/8lRhdTsQyJpO52F1/arcgis/rest/services/Drone_Image_Points_View/FeatureServer
- Layer: `Image_Points` (`esriGeometryPoint`)
- Owner: `IowaDOT_HwySysOps`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
