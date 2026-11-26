# Housing in Bukit Panjang — Libraries

WorldWideView Rust data-source package for `arcgis.478b56376b10.l4`.

ArcGIS FeatureServer layer 'Libraries' from 'Housing in Bukit Panjang'.  This map shows the distribution of housing, facilities and people across the different subzones in Bukit Panjang.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=478b56376b1042c19df2b4ec9a867734
- Service: https://services5.arcgis.com/XqaKEQIgV03geG0E/arcgis/rest/services/Bukit_Panjang_WFL1/FeatureServer
- Layer: `Libraries` (`esriGeometryPoint`)
- Owner: `GY_admin7`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
