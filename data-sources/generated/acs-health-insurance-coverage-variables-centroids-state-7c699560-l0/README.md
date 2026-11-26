# ACS Health Insurance Coverage Variables - Centroids — State

WorldWideView Rust data-source package for `arcgis.7c69956008bb.l0`.

ArcGIS FeatureServer layer 'State' from 'ACS Health Insurance Coverage Variables - Centroids'. This layer contains the 2019-2023 data from the American Community Survey (ACS) about health insurance coverage by type and by age group. These are 5-year estimates by the U.S. Census Bureau shown by tract, county, and state centroids. (Retiring)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7c69956008bb4019bbbe67ed9fb05dbb
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/ACS_Health_Insurance_Centroids/FeatureServer
- Layer: `State` (`esriGeometryPoint`)
- Owner: `esri_demographics`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
