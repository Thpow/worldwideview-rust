# County Health Rankings 2021 — Nation

WorldWideView Rust data-source package for `arcgis.c736859b2e08.l0`.

ArcGIS FeatureServer layer 'Nation' from 'County Health Rankings 2021'. This feature layer contains USA 2021 County Health Rankings data for nation, states, and counties. Includes measures of health factors (e.g., uninsured, child poverty, physical inactivity) and health outcomes (e.g., life expectancy, low birth weight).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c736859b2e0849878023c58f31f77c30
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/2021_County_Health_Rankings/FeatureServer
- Layer: `Nation` (`esriGeometryPolygon`)
- Owner: `esri_demographics`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
