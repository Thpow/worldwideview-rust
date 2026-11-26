# Buffer Layers — Oil Gas Pipeline Buffer

WorldWideView Rust data-source package for `arcgis.c5c8945eb957.l23`.

ArcGIS FeatureServer layer 'Oil_Gas_Pipeline_Buffer' from 'BUFFER_LAYERS_WFL1'. This buffer creates a polygon layer that represents a specific distance or radius around a given feature. This is useful for analyzing spatial relationships and identifying intersecting features. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c5c8945eb957456f89cbfe506c175a76
- Service: https://services2.arcgis.com/LNyGjxxQBXWW0vo0/arcgis/rest/services/BUFFER_LAYERS_WFL1/FeatureServer
- Layer: `Oil_Gas_Pipeline_Buffer` (`esriGeometryPolygon`)
- Owner: `boddeps_CU`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
