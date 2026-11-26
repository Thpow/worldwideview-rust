# Discovery Points

WorldWideView Rust data-source package for `arcgis.2f3c236000fe.l0`.

ArcGIS FeatureServer layer 'Discovery Points' from 'Discovery Points'. This dataset is part of the HeritageMaps.ie Viewer, a web-based spatial data viewer which focuses on the built, cultural and natural heritage around Ireland and offshore. This data may have originated from a third party, please check the description to establish its origin.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2f3c236000fe4a6a8e897e2d8ec2a305
- Service: https://services-eu1.arcgis.com/v5dOXTEOb7ZHdNyQ/arcgis/rest/services/Discovery_Points/FeatureServer
- Layer: `Discovery Points` (`esriGeometryPoint`)
- Owner: `Heritage_Council_Admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
