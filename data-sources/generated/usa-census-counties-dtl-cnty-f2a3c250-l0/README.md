# USA Census Counties — dtl cnty (layermanager)

WorldWideView Rust data-source package for `arcgis.f2a3c250ba98.l0`.

ArcGIS FeatureServer layer 'dtl_cnty' from 'USA Census Counties'. This layer presents the U.S. Census County (or County Equivalent) boundaries of the United States in the 50 states and the District of Columbia, sourced from 2023 Census TIGER/Line data and includes the estimated annual population total of each County.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f2a3c250ba9841149f7d317dfa17302c
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/USA_Census_Counties/FeatureServer
- Layer: `dtl_cnty` (`esriGeometryPolygon`)
- Owner: `layermanager`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
