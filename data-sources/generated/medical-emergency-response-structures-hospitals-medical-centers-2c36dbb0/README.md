# Medical Emergency Response Structures — Hospitals Medical Centers

WorldWideView Rust data-source package for `arcgis.2c36dbb00884.l0`.

ArcGIS FeatureServer layer 'Hospitals_Medical_Centers' from 'Medical Emergency Response Structures'. This feature layer, utilizing National Geospatial Data Asset (NGDA) data from the U.S. Geological Survey, displays hospitals, medical centers, ambulance services, fire stations and EMS stations in the U.S. This layer is checked weekly for updates

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2c36dbb008844081b017da6fd3d0d28b
- Service: https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/Structures_Medical_Emergency_Response_v1/FeatureServer
- Layer: `Hospitals_Medical_Centers` (`esriGeometryPoint`)
- Owner: `Esri_US_Federal_Data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
