# ODOT Traffic Construction — TripCheck Construction Data Upload

WorldWideView Rust data-source package for `arcgis.3acbc4f948ea.l0`.

ArcGIS FeatureServer layer 'TripCheck_Construction_Data_Upload' from 'ODOT Traffic Construction'. ODOT traffic construction areas courtesy of the ODOT TripCheck mapping application. Data updates every 5 minutes via Velocity.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3acbc4f948ea45258c93745b176f447c
- Service: https://services.arcgis.com/uUvqNMGPm7axC2dD/arcgis/rest/services/ODOT_Traffic_Construction/FeatureServer
- Layer: `TripCheck_Construction_Data_Upload` (`esriGeometryPoint`)
- Owner: `Oregon_OEM`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
