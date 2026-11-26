# ACS Language Spoken at Home Variables - Boundaries — State

WorldWideView Rust data-source package for `arcgis.527ea2b5ba81.l0`.

ArcGIS FeatureServer layer 'State' from 'ACS Language Spoken at Home Variables - Boundaries'. This layer contains the 2019-2023 data from the American Community Survey (ACS) about language group of language spoken at home by age. These are 5-year estimates by the U.S. Census Bureau shown by tract, county, and state boundaries. (Retiring)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=527ea2b5ba814c8ca1c34a2945e1b751
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/ACS_Language_by_Age_Boundaries/FeatureServer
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
