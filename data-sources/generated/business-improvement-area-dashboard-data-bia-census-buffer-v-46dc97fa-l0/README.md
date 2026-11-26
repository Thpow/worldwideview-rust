# Business Improvement Area Dashboard Data — BIA CENSUS Buffer V

WorldWideView Rust data-source package for `arcgis.46dc97fa5418.l0`.

ArcGIS FeatureServer layer 'BIA_CENSUS_BUFFER_V' from 'Business Improvement Area Dashboard Data'. Business Improvement Area (BIA) dashboard data containing demographic and household information from the 2021 Census of Canada.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=46dc97fa541846669ab65cabbbbf90c8
- Service: https://services1.arcgis.com/AVP60cs0Q9PEA8rH/arcgis/rest/services/Business_Improvement_Area_Dashboard_Data/FeatureServer
- Layer: `BIA_CENSUS_BUFFER_V` (`esriGeometryPolygon`)
- Owner: `calgary.ca`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
