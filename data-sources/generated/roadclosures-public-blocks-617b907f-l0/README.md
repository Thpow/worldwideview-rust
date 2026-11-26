# Road Closures public — Blocks (Coconino County GIS)

WorldWideView Rust data-source package for `arcgis.617b907ff56c.l0`.

ArcGIS FeatureServer layer 'Blocks' from 'RoadClosures_public'. A public feature layer view used to share current, planned, and past road blocks, closures, and detour routes.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=617b907ff56c408cbc5b157af54d9ade
- Service: https://services1.arcgis.com/Rlvx5g8pKeK13apH/arcgis/rest/services/RoadClosures_public_a0aae2df6349455db16fc3c1b54bb422/FeatureServer
- Layer: `Blocks` (`esriGeometryPoint`)
- Owner: `CoconinoCountyGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
