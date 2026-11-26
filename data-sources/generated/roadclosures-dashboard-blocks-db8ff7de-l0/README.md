# Road Closures dashboard — Blocks

WorldWideView Rust data-source package for `arcgis.db8ff7de2013.l0`.

ArcGIS FeatureServer layer 'Blocks' from 'RoadClosures_dashboard'. A feature layer view used to monitor current, planned, and past road blocks, closures, and detour routes.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=db8ff7de20134144b2adad0569ee1475
- Service: https://services2.arcgis.com/Rj8QhN9Wb2hxHgpN/arcgis/rest/services/RoadClosures_dashboard_913eb0fb75d849f5aceff5fe6ffcf4bd/FeatureServer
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
