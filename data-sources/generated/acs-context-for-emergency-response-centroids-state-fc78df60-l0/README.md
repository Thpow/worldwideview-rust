# ACS Context for Emergency Response - Centroids — State

WorldWideView Rust data-source package for `arcgis.fc78df60f499.l0`.

ArcGIS FeatureServer layer 'State' from 'ACS Context for Emergency Response - Centroids'. This layer contains the 2019-2023 data from the American Community Survey (ACS) about demographic context for emergency response efforts. These are 5-year estimates by the U.S. Census Bureau shown by tract, county, and state centroids. (Retiring)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fc78df60f499456b8a39119d486fbdc8
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/ACS_Highlights_Emergency_Response_Centroids/FeatureServer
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
