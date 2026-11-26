# OC Food Landscape First Layers — Combined Pantries

WorldWideView Rust data-source package for `arcgis.617d3cf21088.l0`.

ArcGIS FeatureServer layer 'Combined_Pantries' from 'OC Food Landscape First Layers'. Layers include food pantries, SNAP stores, Orange County cities, Needs Index, unemployed, families receiving SNAP benefits, poverty, and Hispanic, Asian, and Black population percentages.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=617d3cf210884cb6b0924a6e011808ff
- Service: https://services3.arcgis.com/kBkwjVOhc0QonEjP/arcgis/rest/services/OC_Food_Landscape_Layers/FeatureServer
- Layer: `Combined_Pantries` (`esriGeometryPoint`)
- Owner: `justintucker_CSUF`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
