# Illinois Gateway Traffic Cameras — Traffic Cameras TM

WorldWideView Rust data-source package for `arcgis.8a885da23dfb.l0`.

ArcGIS FeatureServer layer 'TrafficCamerasTM' from 'Illinois Gateway Traffic Cameras'. Gateway Traveler Information provides camera snapshot images throughout its coverage area in the form of camera icons on its maps and images in its camera report.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8a885da23dfb46caaa1827ad920fb5b1
- Service: https://services2.arcgis.com/aIrBD8yn1TDTEXoz/arcgis/rest/services/TrafficCamerasTM_Public/FeatureServer
- Layer: `TrafficCamerasTM` (`esriGeometryPoint`)
- Owner: `IDOTAdmin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
