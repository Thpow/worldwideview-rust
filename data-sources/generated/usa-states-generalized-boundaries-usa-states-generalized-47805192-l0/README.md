# USA States Generalized Boundaries — USA States Generalized

WorldWideView Rust data-source package for `arcgis.47805192fdcc.l0`.

ArcGIS FeatureServer layer 'USA States Generalized' from 'USA States Generalized Boundaries'. This layer provides 2020 U.S. Census codes and population information, and generalized boundaries of the United States in the 50 States and the District of Columbia. U.S. States Generalized are polygons containing population totals from the 2020 Census.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=47805192fdcc43d9a3c9dc50e26d0a16
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/USA_States_Generalized_Boundaries/FeatureServer
- Layer: `USA States Generalized` (`esriGeometryPolygon`)
- Owner: `sgillan2_GISandData`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
