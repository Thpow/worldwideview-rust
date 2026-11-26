# NYC Neighborhood Tabulation Areas 2020

WorldWideView Rust data-source package for `arcgis.f262ae2935a0.l0`.

ArcGIS FeatureServer layer 'NYC_Neighborhood_Tabulation_Areas_2020' from 'NYC_Neighborhood_Tabulation_Areas_2020'. Neighborhood Tabulation Areas (NTA) are medium-sized statistical geographies for reporting Decennial Census and American Community Survey (ACS). NTAs are created by aggregating census tracts and nest within Community District Tabulation Areas (CDTA). NTAs were created with the need for both geographic specificity and statistical reliability in mind

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f262ae2935a04f1e83d5e58e0a834785
- Service: https://services5.arcgis.com/GfwWNkhOj9bNBqoJ/arcgis/rest/services/NYC_Neighborhood_Tabulation_Areas_2020/FeatureServer
- Layer: `NYC_Neighborhood_Tabulation_Areas_2020` (`esriGeometryPolygon`)
- Owner: `DCP_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
