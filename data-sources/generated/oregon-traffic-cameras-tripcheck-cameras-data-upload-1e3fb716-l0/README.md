# Oregon Traffic Cameras — TripCheck Cameras Data Upload

WorldWideView Rust data-source package for `arcgis.1e3fb7169cd7.l0`.

ArcGIS FeatureServer layer 'TripCheck_Cameras_Data_Upload' from 'Oregon Traffic Cameras'. TripCheck Camera locations showing current images from ODOT cameras stationed across Oregon.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1e3fb7169cd74127b9c1707258a6e6e9
- Service: https://services.arcgis.com/uUvqNMGPm7axC2dD/arcgis/rest/services/TripCheck_Cameras/FeatureServer
- Layer: `TripCheck_Cameras_Data_Upload` (`esriGeometryPoint`)
- Owner: `Oregon_OEM`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
