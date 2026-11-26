# ACS Employment Status Variables - Centroids — State

WorldWideView Rust data-source package for `arcgis.82d8d8213afc.l0`.

ArcGIS FeatureServer layer 'State' from 'ACS Employment Status Variables - Centroids'. This layer contains the 2019-2023 data from the American Community Survey (ACS) about hours worked, and those unemployed and not in labor force. These are 5-year estimates by the U.S. Census Bureau shown by tract, county, and state centroids. (Retiring)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=82d8d8213afc4bb380bb16083735f573
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/ACS_Employment_Status_Centroids/FeatureServer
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
