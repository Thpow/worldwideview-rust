# USA Census 2020 Redistricting Tracts: Tracts

WorldWideView Rust data-source package for `arcgis.e3a7d2d3e583.l0`.

ArcGIS FeatureServer layer 'Tracts' from 'USA Census 2020 Redistricting Tracts'. This layer contains 2020 Decennial Census data at the census tract level for all states plus DC and Puerto Rico. The attributes come from the 2020 Public Law 94-171 (P.L. 94-171) tables.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e3a7d2d3e5834b7eb6b1c2943141ced6
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/USA_Census_2020_Redistricting_Tracts/FeatureServer
- Layer: `Tracts` (`esriGeometryPolygon`)
- Owner: `esri_demographics`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
