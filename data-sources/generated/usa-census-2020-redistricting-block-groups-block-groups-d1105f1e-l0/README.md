# USA Census 2020 Redistricting Block Groups: Block_Groups

WorldWideView Rust data-source package for `arcgis.d1105f1e65a7.l0`.

ArcGIS FeatureServer layer 'Block_Groups' from 'USA Census 2020 Redistricting Block Groups'. This layer contains 2020 Decennial Census data at the block group level for all states plus DC and Puerto Rico. The attributes come from the 2020 Public Law 94-171 (P.L. 94-171) tables. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d1105f1e65a743cc84fc12c034625fc7
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/USA_Census_2020_Redistricting_Block_Groups/FeatureServer
- Layer: `Block_Groups` (`esriGeometryPolygon`)
- Owner: `esri_demographics`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
