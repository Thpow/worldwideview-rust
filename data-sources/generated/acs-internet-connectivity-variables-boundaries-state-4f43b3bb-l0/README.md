# ACS Internet Connectivity Variables - Boundaries — State

WorldWideView Rust data-source package for `arcgis.4f43b3bb1e27.l0`.

ArcGIS FeatureServer layer 'State' from 'ACS Internet Connectivity Variables - Boundaries'. This layer contains the 2019-2023 data from the American Community Survey (ACS) about computer ownership and type of internet subscription. These are 5-year estimates by the U.S. Census Bureau shown by tract, county, and state boundaries. (Retiring)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4f43b3bb1e274795b14e5da42dea95d5
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/ACS_Internet_Connectivity_Boundaries/FeatureServer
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
