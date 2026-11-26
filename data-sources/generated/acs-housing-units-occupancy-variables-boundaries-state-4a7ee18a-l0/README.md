# ACS Housing Units Occupancy Variables - Boundaries — State

WorldWideView Rust data-source package for `arcgis.4a7ee18ac4f7.l0`.

ArcGIS FeatureServer layer 'State' from 'ACS Housing Units Occupancy Variables - Boundaries'. This layer contains the 2019-2023 data from the American Community Survey (ACS) about housing occupancy, tenure, and median rent/housing value. These are 5-year estimates by the U.S. Census Bureau shown by tract, county, and state boundaries. (Retiring)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4a7ee18ac4f7414ca61b8598f3ea2ccd
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/ACS_Housing_Occupancy_and_Tenure_Unit_Value_Boundaries/FeatureServer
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
