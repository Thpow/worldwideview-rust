# Built Environment Indicators — Data Hacktoberfest Built Environment Final Data

WorldWideView Rust data-source package for `arcgis.a89e82cf18d2.l0`.

ArcGIS FeatureServer layer 'Data_Hacktoberfest_Built_Environment_Final_Data' from 'Built Environment Indicators'. Developed as part of a 2023 Data Science @ DC Hacktoberfest project: Built Environment Indicators & Health - Data & Interactive Map Tool. The data explores the relationship between the built environment and public health outcomes in the District of Columbia.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a89e82cf18d240d58ba8d7c9ec62a9fa
- Service: https://services.arcgis.com/neT9SoYxizqTHZPH/arcgis/rest/services/Built_Environment_Indicators/FeatureServer
- Layer: `Data_Hacktoberfest_Built_Environment_Final_Data` (`esriGeometryPolygon`)
- Owner: `kareem.ahmed@dc.gov_DCGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
