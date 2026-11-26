# Road Closures (Public) — Blocks

WorldWideView Rust data-source package for `arcgis.7b08a34944d2.l0`.

ArcGIS FeatureServer layer 'Blocks' from 'Road Closures (Public)'. A feature layer view used to monitor current, planned, and past road blocks, closures, and detour routes.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7b08a34944d24db6921686d753fca339
- Service: https://services.arcgis.com/aA3snZwJfFkVyDuP/arcgis/rest/services/RoadClosures_dashboard_ab508cef4b51423aa6fde7edfa62743e/FeatureServer
- Layer: `Blocks` (`esriGeometryPoint`)
- Owner: `Allison_Muise`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
