# ACS Housing Units by Year Built (Latest) — State

WorldWideView Rust data-source package for `arcgis.204f0ea43156.l0`.

ArcGIS FeatureServer layer 'State' from 'ACS Housing Units by Year Built (Latest)'. This layer contains the most current release of data from the American Community Survey (ACS) about housing units by year built by tenure (owner or renter). These are 5-year estimates by the U.S. Census Bureau shown by tract, county, and state boundaries for the 50 states, District of Columbia and Puerto Rico.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=204f0ea4315640fca8c2e0fbefe11a96
- Service: https://P3ePLMYs2RVChkJx.svcs.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/ACS_Housing_Units_by_Year_Built_View_Boundaries/FeatureServer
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
