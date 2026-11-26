# Road Closures public — Road Blocks

WorldWideView Rust data-source package for `arcgis.355772591d84.l0`.

ArcGIS FeatureServer layer 'Road Blocks' from 'RoadClosures_public'. A public feature layer view used to share current and planned road blocks, road closures with location affected, and detour routes.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=355772591d844fabbb20d7a647f39935
- Service: https://services.arcgis.com/HYLRafMc4Ux6DA8c/arcgis/rest/services/RoadClosures_c05582234b6f4b3f982d0ae879c93db5_public/FeatureServer
- Layer: `Road Blocks` (`esriGeometryPoint`)
- Owner: `zhangc019616`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
