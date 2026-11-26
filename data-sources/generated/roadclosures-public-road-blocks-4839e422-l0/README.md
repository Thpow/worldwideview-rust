# Road Closures public — Road Blocks (belcogis)

WorldWideView Rust data-source package for `arcgis.4839e422b621.l0`.

ArcGIS FeatureServer layer 'Road Blocks' from 'RoadClosures_public'. A public view of current and planned road blocks, road closures with location affected, and detour routes.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4839e422b621440bbcb76c7388148a79
- Service: https://services7.arcgis.com/GfbqZj5EAUgRd4ES/arcgis/rest/services/RoadClosures_fa72848dd33f42949fa249f39a27114d_public/FeatureServer
- Layer: `Road Blocks` (`esriGeometryPoint`)
- Owner: `belcogis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
