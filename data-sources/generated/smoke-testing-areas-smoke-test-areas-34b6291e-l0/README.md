# Smoke Testing Areas — Smoke Test Areas

WorldWideView Rust data-source package for `arcgis.34b6291ebdd4.l0`.

ArcGIS FeatureServer layer 'Smoke Test Areas' from 'Smoke Testing Areas'. A layer that shows the extent of past smoke testing projects.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=34b6291ebdd440fc8eda92ddbe495ec5
- Service: https://services9.arcgis.com/QRmTMEqtRjkZ85qX/arcgis/rest/services/Smoke_Testing_Areas/FeatureServer
- Layer: `Smoke Test Areas` (`esriGeometryPolygon`)
- Owner: `aedmonds_swu`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
