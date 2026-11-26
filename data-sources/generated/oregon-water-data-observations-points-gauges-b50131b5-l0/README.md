# Oregon Water Data Observations - Points — Gauges

WorldWideView Rust data-source package for `arcgis.b50131b54781.l0`.

ArcGIS FeatureServer layer 'Gauges' from 'Oregon Water Data Observations - Points'. Water data observation data from Internet of Water's Oregon Water Data Portal data integration pilot using PyGeoAPI. Data Updated Daily. Includes data from Oregon Water Resources Department stream gauges, and Ambient Water Quality Monitoring System (AWQMS) for temperature data.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b50131b5478144488a6cd0b5a4be1502
- Service: https://services.arcgis.com/uUvqNMGPm7axC2dD/arcgis/rest/services/Oregon_Water_Data_Observations/FeatureServer
- Layer: `Gauges` (`esriGeometryPoint`)
- Owner: `oregon_explorer`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
