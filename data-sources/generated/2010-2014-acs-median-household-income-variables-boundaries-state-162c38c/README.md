# State (esri demographics)

WorldWideView Rust data-source package for `arcgis.162c38c27d42.l0`.

ArcGIS FeatureServer layer 'State' from '2010-2014 ACS Median Household Income Variables - Boundaries'. This layer contains 2010-2014 data from the American Community Survey (ACS) about median household income by race and by age of householder. These are 5-year estimates by the U.S. Census Bureau shown by tract, county, and state boundaries.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=162c38c27d4247238256e3f806ae330d
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/ACS_10_14_Median_Income_by_Race_and_Age_Selp_Emp_Boundaries/FeatureServer
- Layer: `State` (`esriGeometryPolygon`)
- Owner: `esri_demographics`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
