# Heat Networks — EPC data

WorldWideView Rust data-source package for `arcgis.535523a375cf.l21`.

ArcGIS FeatureServer layer 'EPC_data' from 'Heat Networks V4_WFL1'. Heat Networks V4 with all datasets from data register.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=535523a375cf4cdeaebb4d7c0b79c10a
- Service: https://services2.arcgis.com/GuFwwtqhGQWFkVMI/arcgis/rest/services/Heat_Networks_V4_WFL1/FeatureServer
- Layer: `EPC_data` (`esriGeometryPoint`)
- Owner: `sreilly_wcc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
