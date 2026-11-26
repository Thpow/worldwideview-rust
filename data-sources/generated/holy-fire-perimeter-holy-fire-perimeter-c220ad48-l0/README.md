# Holy Fire Perimeter

WorldWideView Rust data-source package for `arcgis.c220ad484372.l0`.

ArcGIS FeatureServer layer 'Holy Fire Perimeter' from 'Holy Fire Perimeter'. Unofficial 2018 Holy Fire Perimeter CACNF002664, updated August 11th 1227PM. This will be the last update for this service. Please use the USGS GeoMAC service, details provided below.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c220ad484372485882aaade93339d2f9
- Service: https://services.arcgis.com/0ZRg6WRC7mxSLyKX/arcgis/rest/services/Holy_Fire_Perimeter/FeatureServer
- Layer: `Holy Fire Perimeter` (`esriGeometryPolygon`)
- Owner: `pdoherty_napsg`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
