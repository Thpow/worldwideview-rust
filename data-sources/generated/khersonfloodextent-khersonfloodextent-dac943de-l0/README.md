# Kherson Flood Extent

WorldWideView Rust data-source package for `arcgis.dac943de5d04.l0`.

ArcGIS FeatureServer layer 'KhersonFloodExtent' from 'KhersonFloodExtent'. Flooding extent for the Nova Kakhovka Dam burst in June 2023 as of June 9, 2023 for the Interactive swipe map. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=dac943de5d044e118427642e3b80549c
- Service: https://services5.arcgis.com/SaBe5HMtmnbqSWlu/arcgis/rest/services/KhersonFloodExtent/FeatureServer
- Layer: `KhersonFloodExtent` (`esriGeometryPolygon`)
- Owner: `gbarros_understandingwar`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
