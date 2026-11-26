# Road Closures public — Road Blocks (cityofcornwall)

WorldWideView Rust data-source package for `arcgis.7d8c29e00943.l0`.

ArcGIS FeatureServer layer 'Road Blocks' from 'RoadClosures_public'. A public view of current and planned road blocks, road closures with location affected, and detour routes.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7d8c29e009434eaf861f51017bfc7a0a
- Service: https://services2.arcgis.com/tPtW2sjE3XOR63A7/arcgis/rest/services/RoadClosures_70121083db1d4fddbe70d7960bd8fabc_public/FeatureServer
- Layer: `Road Blocks` (`esriGeometryPoint`)
- Owner: `cityofcornwall`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
