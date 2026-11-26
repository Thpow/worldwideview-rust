# VS RHDV2 Counties Case Count

WorldWideView Rust data-source package for `arcgis.c96c6635bfcf.l0`.

ArcGIS FeatureServer layer 'RHDV2_USCounties_CaseCount_2020_2024' from 'VS RHDV2 Counties Case Count Feature Layer'. Rabbit Hemorrhagic Disease Virus 2 (RHDV2) domestic, wild, and feral cases by county starting in March 2020.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c96c6635bfcf46d68373e9dade56be9e
- Service: https://services7.arcgis.com/2C1NQ7u6M6SXoa8p/arcgis/rest/services/VS_RHDV2_Counties_Case_Count_2024_Feature_Layer/FeatureServer
- Layer: `RHDV2_USCounties_CaseCount_2020_2024` (`esriGeometryPolygon`)
- Owner: `28142016052006037810233_usda_mrp`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
