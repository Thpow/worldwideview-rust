# State (aloftis)

WorldWideView Rust data-source package for `arcgis.d9eaff52f3b9.l0`.

ArcGIS FeatureServer layer 'State' from 'ACS 2017-2021 Median Income Age and Race (Tract)'. This layer contains the most current release of data from the American Community Survey (ACS) about median household income by race and by age of householder. These are 5-year estimates shown by tract, county, and state boundaries. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d9eaff52f3b9429d87d918d2571d10ab
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/ACS_Median_Income_by_Race_and_Age_Selp_Emp_Boundaries/FeatureServer
- Layer: `State` (`esriGeometryPolygon`)
- Owner: `aloftis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
