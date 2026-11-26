# AlertWest Oregon Cameras: AlertWest_Oregon_Cameras

WorldWideView Rust data-source package for `arcgis.18b884017d1b.l0`.

ArcGIS FeatureServer layer 'AlertWest_Oregon_Cameras' from 'AlertWest Oregon Cameras'. AlertWest Wildfire Detection Cameras located within Oregon. This features live images from wildfire detection cameras and the camera direction. Information is updated every 15 minutes via script.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=18b884017d1b4931b93d7bbb16b4326c
- Service: https://services.arcgis.com/uUvqNMGPm7axC2dD/arcgis/rest/services/AlertWest_Oregon/FeatureServer
- Layer: `AlertWest_Oregon_Cameras` (`esriGeometryPoint`)
- Owner: `Oregon_OEM`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
