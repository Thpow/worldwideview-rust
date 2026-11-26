# County Health Rankings 2019 — USA Country

WorldWideView Rust data-source package for `arcgis.4dc9f89d893b.l0`.

ArcGIS FeatureServer layer 'USA_Country' from 'County Health Rankings 2019'. This feature service contains USA 2019 County Health Rankings data for nation, state, and county levels.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4dc9f89d893b40cf85e4fd59e5a444f0
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/County_Health_Rankings_2019/FeatureServer
- Layer: `USA_Country` (`esriGeometryPolygon`)
- Owner: `esri_demographics`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
