# ACS Educational Attainment Variables - Boundaries — State

WorldWideView Rust data-source package for `arcgis.84e3022a376e.l0`.

ArcGIS FeatureServer layer 'State' from 'ACS Educational Attainment Variables - Boundaries'. This layer contains the 2019-2023 data from the American Community Survey (ACS) about education level for adults 25+. Counts broken down by sex. These are 5-year estimates by the U.S. Census Bureau shown by tract, county, and state boundaries. (Retiring)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=84e3022a376e41feb4dd8addf25835a3
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/ACS_Educational_Attainment_Boundaries/FeatureServer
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
