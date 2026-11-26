# Canada USA Drought Monitoring — Drought Impact

WorldWideView Rust data-source package for `arcgis.608656aa8172.l0`.

ArcGIS FeatureServer layer 'Drought_Impact' from 'Canada_USA_Drought_Monitoring'. Feature layers showing areas of drought as reported by the Canadian Drought Monitor and the United States Drought Monitor. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=608656aa81724ea790906c4bf20ecba4
- Service: https://services.arcgis.com/mMUesHYPkXjaFGfS/arcgis/rest/services/Canada_USA_Drought_Monitoring/FeatureServer
- Layer: `Drought_Impact` (`esriGeometryPoint`)
- Owner: `Manitoba_Government`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
