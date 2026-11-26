# Avalanche Data Accidents 2000 — Points

WorldWideView Rust data-source package for `arcgis.42d3264f4fd9.l1`.

ArcGIS FeatureServer layer 'Points' from 'AvalancheData_Accidents_2000'. Avalanche accidents in Idaho since the year 2000. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=42d3264f4fd94f6eb0483b10da92024c
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/arcgis/rest/services/AvalancheData_Accidents_2000/FeatureServer
- Layer: `Points` (`esriGeometryPoint`)
- Owner: `28172015100706218614401_usfs`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
