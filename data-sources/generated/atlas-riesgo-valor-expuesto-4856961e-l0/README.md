# ATLAS Riesgo — Valor Expuesto

WorldWideView Rust data-source package for `arcgis.4856961ea93f.l0`.

ArcGIS FeatureServer layer 'Valor Expuesto' from 'ATLAS_RIESGO'. Este archivo contine los mapas de riesgo y amenaza a nivel nacional.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4856961ea93f485a9fa972c6be0b6ccc
- Service: https://services2.arcgis.com/YVLx8xYoDXKccDfJ/arcgis/rest/services/ATLAS_RIESGO/FeatureServer
- Layer: `Valor Expuesto` (`esriGeometryPolygon`)
- Owner: `andres.sanabria_UNGRD`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
