# ACS Population and Housing Basics - Boundaries — State

WorldWideView Rust data-source package for `arcgis.9ae2ecb9ad4c.l0`.

ArcGIS FeatureServer layer 'State' from 'ACS Population and Housing Basics - Boundaries'. This layer contains the 2019-2023 data from the American Community Survey (ACS) about basic population and housing context. These are 5-year estimates by the U.S. Census Bureau shown by tract, county, and state boundaries. (Retiring)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9ae2ecb9ad4c4a0fbdafa5474f7cbb5e
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/ACS_Highlights_Population_Housing_Basics_Boundaries/FeatureServer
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
