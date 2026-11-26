# California Active Evacuation Zones — CA Evacuations

WorldWideView Rust data-source package for `arcgis.c0dd2a877976.l0`.

ArcGIS FeatureServer layer 'CA_EVACUATIONS' from 'California Active Evacuation Zones'. This feature service consolidates active Evacuation Warning and Order zone information from various California county services and Genasys. The service is updated every 5 minutes. This data is provided as-is and is for reference only. For detailed information on Evacuation Warning and Order zones, please contact the respective county directly.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c0dd2a8779764c26910b83a7e974ee66
- Service: https://services.arcgis.com/BLN4oKB0N1YSgvY8/arcgis/rest/services/CA_EVACUATIONS_CalOESHosted_view/FeatureServer
- Layer: `CA_EVACUATIONS` (`esriGeometryPolygon`)
- Owner: `CalOESLaw_DM`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
