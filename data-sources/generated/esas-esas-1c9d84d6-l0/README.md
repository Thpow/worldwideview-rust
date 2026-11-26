# ESAs

WorldWideView Rust data-source package for `arcgis.1c9d84d63ab7.l0`.

ArcGIS FeatureServer layer 'ESAs' from 'ESAs'. The primary intended use of the ESA report and associated mapping products is to inform land-use and watershed planning for those areas identified as having high environmental significance, based on the best information available. It should be recognized that there may be environmentally significant areas that have not been identified in this asses

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1c9d84d63ab74b77a731230ddb1d1713
- Service: https://services2.arcgis.com/8GWppU9LKGziPUdG/arcgis/rest/services/ESAs/FeatureServer
- Layer: `ESAs` (`esriGeometryPolygon`)
- Owner: `MKartusch`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
