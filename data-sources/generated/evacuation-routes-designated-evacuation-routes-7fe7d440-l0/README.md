# Evacuation Routes: Designated Evacuation Routes

WorldWideView Rust data-source package for `arcgis.7fe7d4404562.l0`.

ArcGIS FeatureServer layer 'Designated Evacuation Routes' from 'Evacuation Routes'. Designated Evacuation Routes feature layer derived from the Statewide Regional Evacuation Studies.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7fe7d440456240ac8b10f75314c7a779
- Service: https://services.arcgis.com/3wFbqsFPLeKqOlIK/arcgis/rest/services/Evacuation_Routes_Hosted/FeatureServer
- Layer: `Designated Evacuation Routes` (`esriGeometryPolyline`)
- Owner: `FDEMLibrarian`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
