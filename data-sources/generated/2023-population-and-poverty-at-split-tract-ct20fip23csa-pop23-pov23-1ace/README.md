# 2023 Population and Poverty at Split Tract

WorldWideView Rust data-source package for `arcgis.1acee4bb0b0b.l0`.

ArcGIS FeatureServer layer 'CT20FIP23CSA_POP23_POV23' from '2023 Population and Poverty at Split Tract'. This split tract with population and poverty data is created by attributing population and poverty information to the split tract geography. Split tract is the product of 2020 census tract boundaries split by LA County legal city boundaries and unincorporated areas (commonly known as CSA) as of July 1, 2023.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1acee4bb0b0b42908ca95a5b9eae85f3
- Service: https://services.arcgis.com/RmCCgQtiZLDCtblq/arcgis/rest/services/2023_Population_and_Poverty_by_Split_Tract/FeatureServer
- Layer: `CT20FIP23CSA_POP23_POV23` (`esriGeometryPolygon`)
- Owner: `DNiraula@isd.lacounty.gov_lacounty`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
