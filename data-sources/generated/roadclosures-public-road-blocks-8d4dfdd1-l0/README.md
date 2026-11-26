# Road Closures public — Road Blocks (LHfire)

WorldWideView Rust data-source package for `arcgis.8d4dfdd1a839.l0`.

ArcGIS FeatureServer layer 'Road Blocks' from 'RoadClosures_public'. A public feature layer showing road closures and road blocks in the La Honda area.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8d4dfdd1a8394284b61bbfb12638acb9
- Service: https://services.arcgis.com/pmZhCcOkov6jFn1c/arcgis/rest/services/RoadClosures_public_b8ef394d47ef45c3a9b9b35b3b7c1f3e/FeatureServer
- Layer: `Road Blocks` (`esriGeometryPoint`)
- Owner: `LHfire`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
