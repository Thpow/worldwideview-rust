# Purple Line Plan Data Integration — Purple Line Stations

WorldWideView Rust data-source package for `arcgis.0352503e09a2.l6`.

ArcGIS FeatureServer layer 'Purple_Line_Stations' from 'Purple_Line_Plan_Data_Integration_gdb'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0352503e09a245e4abbcc7128bc793ff
- Service: https://services1.arcgis.com/qTQ6qYkHpxlu0G82/arcgis/rest/services/Purple_Line_Plan_Data_Integration_gdb/FeatureServer
- Layer: `Purple_Line_Stations` (`esriGeometryPoint`)
- Owner: `cchiment_UofMD`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
