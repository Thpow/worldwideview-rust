# Popular Demographics in the United States (2018) — Country

WorldWideView Rust data-source package for `arcgis.2718975e52e2.l0`.

ArcGIS FeatureServer layer 'Country' from 'Popular Demographics in the United States (2018)'. This feature layer provides Esri 2018 demographic estimates for popular variables, including total population, age, income, and more. Data is available from country to block group level. This is a sample and not recommended for general use. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2718975e52e24286acf8c3882b7ceb18
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/AGOL_Base_2018_Final/FeatureServer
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
