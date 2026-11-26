# ODOT Traffic Incidents — TripCheck Incidents Data Upload

WorldWideView Rust data-source package for `arcgis.c1fa1a093d0a.l0`.

ArcGIS FeatureServer layer 'TripCheck_Incidents_Data_Upload' from 'ODOT Traffic Incidents'. Oregon Department of Transportation reported traffic incidents across the state of Oregon. Data is updated via script every 5 minutes.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c1fa1a093d0a4bee9196cedd78e9e997
- Service: https://services.arcgis.com/uUvqNMGPm7axC2dD/arcgis/rest/services/ODOT_Traffic_Incidents/FeatureServer
- Layer: `TripCheck_Incidents_Data_Upload` (`esriGeometryPoint`)
- Owner: `Oregon_OEM`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
