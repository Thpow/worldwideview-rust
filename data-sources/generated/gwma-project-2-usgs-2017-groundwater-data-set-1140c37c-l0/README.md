# GWMA Project 2 — USGS 2017 Groundwater Data Set

WorldWideView Rust data-source package for `arcgis.1140c37cecf0.l0`.

ArcGIS FeatureServer layer 'USGS 2017 Groundwater Data Set' from 'GWMA_Project_2'. Data used for GWMA Analysis.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1140c37cecf0415a943108b9df1b27a5
- Service: https://services3.arcgis.com/9Qz94N8Zml9hnG84/arcgis/rest/services/GWMA_Project_2/FeatureServer
- Layer: `USGS 2017 Groundwater Data Set` (`esriGeometryPoint`)
- Owner: `YakimaGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
