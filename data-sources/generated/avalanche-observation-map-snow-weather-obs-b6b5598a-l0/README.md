# Avalanche Observation Map — Snow Weather OBS

WorldWideView Rust data-source package for `arcgis.b6b5598a5eac.l0`.

ArcGIS FeatureServer layer 'Snow_Weather_OBS' from 'Avalanche Observation Map'. Forecast collection map for avalanches and snow/weather observations.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b6b5598a5eac458aa06ddbad4d8380e2
- Service: https://services.arcgis.com/9ecg2KpMLcsUv1Oh/arcgis/rest/services/Avalanche_Observation_Map/FeatureServer
- Layer: `Snow_Weather_OBS` (`esriGeometryPoint`)
- Owner: `Bailey_ES`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
