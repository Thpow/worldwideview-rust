# Road Closures public — Road Blocks (SiskiyouGIS)

WorldWideView Rust data-source package for `arcgis.b2f8293fca6e.l0`.

ArcGIS FeatureServer layer 'Road Blocks' from 'RoadClosures_public'. A public feature layer view used to share current and planned road blocks, road closures with location affected, and detour routes.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b2f8293fca6e4c4aa23a3e1729948a2e
- Service: https://services3.arcgis.com/JmPiYilyU1x5zuxM/arcgis/rest/services/RoadClosures_4ddae7211bba4388a27017a93799bd06_public/FeatureServer
- Layer: `Road Blocks` (`esriGeometryPoint`)
- Owner: `SiskiyouGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
