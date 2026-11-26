# ACS Context for Child Well-Being - Boundaries — State

WorldWideView Rust data-source package for `arcgis.b37cdd372b16.l0`.

ArcGIS FeatureServer layer 'State' from 'ACS Context for Child Well-Being - Boundaries'. This layer contains the 2019-2023 data from the American Community Survey (ACS) about demographic context for child well-being work. These are 5-year estimates by the U.S. Census Bureau shown by tract, county, and state boundaries. (Retiring)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b37cdd372b164f70b29f20113480772c
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/ACS_Highlights_Child_Well_Being_Boundaries/FeatureServer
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
