# State (esri demographics)

WorldWideView Rust data-source package for `arcgis.565b129e5f9b.l0`.

ArcGIS FeatureServer layer 'State' from '2010-2014 ACS Context for Emergency Response - Boundaries'. This layer contains 2010-2014 data from the American Community Survey (ACS) about demographic context for emergency response efforts. These are 5-year estimates by the U.S. Census Bureau shown by tract, county, and state boundaries.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=565b129e5f9b43379c38f27fd5569549
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/ACS_10_14_Highlights_Emergency_Response_Boundaries/FeatureServer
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
