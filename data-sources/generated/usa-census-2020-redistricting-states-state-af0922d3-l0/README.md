# USA Census 2020 Redistricting States — State

WorldWideView Rust data-source package for `arcgis.af0922d3cb3a.l0`.

ArcGIS FeatureServer layer 'State' from 'USA Census 2020 Redistricting States'. This layer contains 2020 Decennial Census data at the state level for all states plus DC and Puerto Rico. The attributes come from the 2020 Public Law 94-171 (P.L. 94-171) tables.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=af0922d3cb3a463f9303c1e66e18a4fd
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/Census_2020_Redistricting_States/FeatureServer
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
