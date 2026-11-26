# County Health Rankings 2023 — Nation

WorldWideView Rust data-source package for `arcgis.b103fc10c752.l0`.

ArcGIS FeatureServer layer 'Nation' from 'County Health Rankings 2023'. This feature layer contains USA 2023 County Health Rankings data for nation, states, and counties. Includes measures of health factors (e.g., uninsured, children in poverty, physical inactivity) &amp; health outcomes (e.g., life expectancy, low birth weight).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b103fc10c7524cecb17e5f3bbc7205f5
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/County_Health_Rankings_2023/FeatureServer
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
