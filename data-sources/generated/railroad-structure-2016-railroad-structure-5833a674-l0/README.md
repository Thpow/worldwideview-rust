# Railroad Structure 2016 — Railroad Structure

WorldWideView Rust data-source package for `arcgis.5833a674c46d.l0`.

ArcGIS FeatureServer layer 'RAILROAD_STRUCTURE' from 'Railroad Structure 2016'. A primary goal of the NYC Citywide GIS is to maintain the accuracy and quality of the base data which includes the orthophotography and planimetrics, collectively known as NYC Map. This base is the foundation upon which virtually all other GIS information within the City of New York is built. Ensuring its completeness and accuracy is fundamental to

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5833a674c46d4c608ab0284f6a4dbf32
- Service: https://services6.arcgis.com/yG5s3afENB5iO9fj/arcgis/rest/services/RAILROAD_STRUCTURE_2016/FeatureServer
- Layer: `RAILROAD_STRUCTURE` (`esriGeometryPolygon`)
- Owner: `maps.nyc.data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
