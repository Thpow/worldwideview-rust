# USA Census States — dtl st

WorldWideView Rust data-source package for `arcgis.774019f31f85.l0`.

ArcGIS FeatureServer layer 'dtl_st' from 'USA Census States'. This layer presents the 2020 U.S. Census State boundaries of the United States in the 50 states and the District of Columbia. It includes 2020 U.S. Census codes and population information. U.S. States are polygons containing population totals from the 2020 Census.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=774019f31f8549c39b5c72f149bbe74e
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/USA_Census_States/FeatureServer
- Layer: `dtl_st` (`esriGeometryPolygon`)
- Owner: `esri_dm`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
