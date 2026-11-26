# USA 2020 Census Population Characteristics — Nation

WorldWideView Rust data-source package for `arcgis.ebeb65deb5c1.l0`.

ArcGIS FeatureServer layer 'Nation' from 'USA 2020 Census Population Characteristics'. This layer contains the U.S. Census Bureau’s 2020 Census Demographic and Housing Characteristics information about total population counts by sex, age, and race groups for Nation, State, County, Census Tract, Block Group in the United States and Puerto Rico. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ebeb65deb5c14f4d8849fd68944b7ee6
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/USA_Census_2020_DHC_Total_Population/FeatureServer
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
