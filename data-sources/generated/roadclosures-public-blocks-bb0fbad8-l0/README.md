# Road Closures public — Blocks (ericqueller)

WorldWideView Rust data-source package for `arcgis.bb0fbad8f954.l0`.

ArcGIS FeatureServer layer 'Blocks' from 'RoadClosures_public'. A public feature layer view used to share current, planned, and past road blocks, closures, and detour routes.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bb0fbad8f954467dbfef89d43654693a
- Service: https://services2.arcgis.com/Rj8QhN9Wb2hxHgpN/arcgis/rest/services/RoadClosures_public_913eb0fb75d849f5aceff5fe6ffcf4bd/FeatureServer
- Layer: `Blocks` (`esriGeometryPoint`)
- Owner: `ericqueller`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
