# USA States Generalized Boundaries — USA States Generalized (esri dm)

WorldWideView Rust data-source package for `arcgis.8c2d6d7df8fa.l0`.

ArcGIS FeatureServer layer 'USA States Generalized' from 'USA States Generalized Boundaries'. This layer provides 2020 U.S. Census codes and population information, and generalized boundaries of the United States in the 50 States and the District of Columbia. U.S. States Generalized are polygons containing population totals from the 2020 Census.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8c2d6d7df8fa4142b0a1211c8dd66903
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/USA_States_Generalized_Boundaries/FeatureServer
- Layer: `USA States Generalized` (`esriGeometryPolygon`)
- Owner: `esri_dm`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
