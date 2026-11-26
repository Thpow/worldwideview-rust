# Public Emergency Map Genasys Alert and Warning Notification Area — Genasys Alert Warning Area

WorldWideView Rust data-source package for `arcgis.e8285c6509ec.l0`.

ArcGIS FeatureServer layer 'GENASYS_Alert_Warning_Area' from 'Public Emergency Map GENASYS Alert and Warning Notification Area'. This is the hosted feature layer view of the current Evacuation Warning and Order zone information from the Genasys system. The view is filtered to only show Evacuation Warning and Evacuation Order records. Updates are checked every 10 minutes. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e8285c6509ec4269b5cd2aef02f41c8f
- Service: https://services.arcgis.com/RmCCgQtiZLDCtblq/arcgis/rest/services/Public_Emergency_Map_GENASYS_Alert_Warning_Area/FeatureServer
- Layer: `GENASYS_Alert_Warning_Area` (`esriGeometryPolygon`)
- Owner: `laco_eoc_services`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
