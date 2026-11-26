# QFD RPAS Data Capture Locations - Severe Weather North QLD Jan 2026 — RPAs Media Items

WorldWideView Rust data-source package for `arcgis.c53aa5054053.l0`.

ArcGIS FeatureServer layer 'RPAs Media Items' from 'QFD RPAS Data Capture Locations - Severe Weather North QLD Jan 2026'. This dataset provides real-time locations of Remote Piloted Aircraft System (RPAS) operations conducted by the Queensland Fire Department (QFD). The data is updated every 30 minutes through FME automation, ensuring that users have access to the most current information regarding RPAS deployment across Queensland. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c53aa505405341a88e9f1ff0b7fb3dee
- Service: https://services1.arcgis.com/vkTwD8kHw2woKBqV/arcgis/rest/services/QFD_RPAS_Data_Capture_Locations_Cyclone_Alfred/FeatureServer
- Layer: `RPAs Media Items` (`esriGeometryPoint`)
- Owner: `CommSafety`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
