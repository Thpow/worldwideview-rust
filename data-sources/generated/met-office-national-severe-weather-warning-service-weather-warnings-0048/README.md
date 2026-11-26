# Met Office National Severe Weather Warning Service — Weather Warnings

WorldWideView Rust data-source package for `arcgis.0048401f0ef0.l0`.

ArcGIS FeatureServer layer 'Weather_Warnings' from 'Met Office National Severe Weather Warning Service'. National Severe Weather Warning Service Data (Public Beta Service). Shows current and upcoming risks of UK hazardous weather conditions.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0048401f0ef042d9bd5693a8a2e9db09
- Service: https://services.arcgis.com/Lq3V5RFuTBC9I7kv/arcgis/rest/services/Met_Office_National_Severe_Weather_Warning_Service_Live/FeatureServer
- Layer: `Weather_Warnings` (`esriGeometryPolygon`)
- Owner: `ArwynHarris`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
