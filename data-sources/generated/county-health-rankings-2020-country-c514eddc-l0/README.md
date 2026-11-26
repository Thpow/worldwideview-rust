# County Health Rankings 2020 — Country

WorldWideView Rust data-source package for `arcgis.c514eddc6d58.l0`.

ArcGIS FeatureServer layer 'Country' from 'County Health Rankings 2020'. This feature layer contains USA 2020 County Health Rankings data for nation, states, and counties. Includes measures of health factors (e.g., uninsured, child poverty, physical inactivity); health outcomes (e.g., life expectancy, low birth weight).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c514eddc6d584e85bc2f90be25305fc8
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/CountyHealthRankings2020_WFL1/FeatureServer
- Layer: `Country` (`esriGeometryPolygon`)
- Owner: `esri_demographics`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
