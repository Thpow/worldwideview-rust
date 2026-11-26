# USA Airports — 1,000,000 or more

WorldWideView Rust data-source package for `arcgis.5d9335240674.l1`.

ArcGIS FeatureServer layer '1,000,000 or more' from 'USA Airports'. The dataset provides users with information about airport locations and attributes and can be used for national and regional analysis applications.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5d93352406744d658d9c1f43f12b560c
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/USA_Airports_by_scale/FeatureServer
- Layer: `1,000,000 or more` (`esriGeometryPoint`)
- Owner: `esri_dm`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
