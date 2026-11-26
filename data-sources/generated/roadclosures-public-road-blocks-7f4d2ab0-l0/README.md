# Road Closures public — Road Blocks (jriskegomez)

WorldWideView Rust data-source package for `arcgis.7f4d2ab08aa4.l0`.

ArcGIS FeatureServer layer 'Road Blocks' from 'RoadClosures_public'. A public view of current and planned road blocks, road closures with location affected, and detour routes.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7f4d2ab08aa44d6ba7534cf6cc8e40fa
- Service: https://services2.arcgis.com/3iNbxbY9zhyxPvde/arcgis/rest/services/RoadClosures_39edc79747314e1198a7d84e05792150_public/FeatureServer
- Layer: `Road Blocks` (`esriGeometryPoint`)
- Owner: `jriskegomez`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
