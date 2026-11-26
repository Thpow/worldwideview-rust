# Infrastructure of Kazbegi area — checkpoint

WorldWideView Rust data-source package for `arcgis.98a7ae8c6898.l8`.

ArcGIS FeatureServer layer 'checkpoint' from 'Infrastructure of Kazbegi area'. infrastructure of Kazbegi area: pipeline, checkpoints, powerplants etc.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=98a7ae8c6898478791ddff106ae73a45
- Service: https://services2.arcgis.com/bPof4zdpMvLOb5zt/arcgis/rest/services/infrastructure/FeatureServer
- Layer: `checkpoint` (`esriGeometryPoint`)
- Owner: `CGS_storymap`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
