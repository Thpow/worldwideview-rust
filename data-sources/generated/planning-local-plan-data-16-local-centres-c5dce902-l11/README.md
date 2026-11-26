# planning local plan data 16 — Local Centres

WorldWideView Rust data-source package for `arcgis.c5dce9022a94.l11`.

ArcGIS FeatureServer layer 'Local Centres' from 'planning_local_plan_data_16'. Havering

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c5dce9022a944a7d805f125ddb7e6e1a
- Service: https://services.arcgis.com/drifeOPKLpgnJ8Qa/arcgis/rest/services/planning_local_plan_data_16/FeatureServer
- Layer: `Local Centres` (`esriGeometryPoint`)
- Owner: `GLAGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
