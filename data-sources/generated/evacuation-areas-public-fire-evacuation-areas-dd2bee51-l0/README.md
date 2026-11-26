# Evacuation Areas Public — Fire Evacuation Areas

WorldWideView Rust data-source package for `arcgis.dd2bee51e300.l0`.

ArcGIS FeatureServer layer 'Fire_Evacuation_Areas' from 'Evacuation Areas Public'. Statewide evacuation layer - showing evacuations across Oregon. Data is populated via local input, integrations with existing evacuation mapping software and applications.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=dd2bee51e3004dc4b1004df34fbd9e29
- Service: https://services.arcgis.com/uUvqNMGPm7axC2dD/arcgis/rest/services/Fire_Evacuation_Areas_Public/FeatureServer
- Layer: `Fire_Evacuation_Areas` (`esriGeometryPolygon`)
- Owner: `Oregon_OEM`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
