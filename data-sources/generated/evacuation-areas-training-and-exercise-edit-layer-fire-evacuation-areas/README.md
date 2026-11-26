# Evacuation Areas Training and Exercise (Edit Layer) — Fire Evacuation Areas

WorldWideView Rust data-source package for `arcgis.bc28bd99051e.l0`.

ArcGIS FeatureServer layer 'Fire_Evacuation_Areas' from 'Evacuation Areas Training and Exercise (Edit Layer)'. Training and exercise version of the evacuation layer. This service edits the training and exercise version of the statewide evacuation layer for Oregon.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bc28bd99051e4978baf49bb5246cfbc8
- Service: https://services.arcgis.com/uUvqNMGPm7axC2dD/arcgis/rest/services/Evacuation_Areas_Test/FeatureServer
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
