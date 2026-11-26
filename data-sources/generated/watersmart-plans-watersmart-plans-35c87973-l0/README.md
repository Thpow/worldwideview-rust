# WaterSMART Plans

WorldWideView Rust data-source package for `arcgis.35c87973d8e0.l0`.

ArcGIS FeatureServer layer 'WaterSMART Plans' from 'WaterSMART Plans'. Feature class depicts the WaterSMART polygon features for following programs: Basin Studies, Impact Assessments, Drought Contingency Plans, and Cooperative Watershed Management Program.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=35c87973d8e04db9b8c975c25affe734
- Service: https://services1.arcgis.com/ixD30sld6F8MQ7V5/arcgis/rest/services/2018_WaterSMART_Projects_(POLYGONS)/FeatureServer
- Layer: `WaterSMART Plans` (`esriGeometryPolygon`)
- Owner: `Reclamation_Public`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
