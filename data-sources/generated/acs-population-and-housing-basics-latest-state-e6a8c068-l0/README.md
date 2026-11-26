# ACS Population and Housing Basics (Latest) — State

WorldWideView Rust data-source package for `arcgis.e6a8c068ebf2.l0`.

ArcGIS FeatureServer layer 'State' from 'ACS Population and Housing Basics (Latest)'. This layer contains the most current release of data from the American Community Survey (ACS) about basic population and housing context. These are 5-year estimates by the U.S. Census Bureau shown by tract, county, and state boundaries for the 50 states, District of Columbia and Puerto Rico.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e6a8c068ebf248b185b221ebb350b1b4
- Service: https://P3ePLMYs2RVChkJx.svcs.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/ACS_Population_and_Housing_Basics_View_Boundaries/FeatureServer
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
