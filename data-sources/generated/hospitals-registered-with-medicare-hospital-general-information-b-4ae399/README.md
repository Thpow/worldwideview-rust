# Hospitals Registered with Medicare — Hospital General Information B

WorldWideView Rust data-source package for `arcgis.4ae399a6db49.l0`.

ArcGIS FeatureServer layer 'Hospital_General_Information_B' from 'Hospitals Registered with Medicare'. This feature layer, utilizing data from the Centers of Medicare and Medicaid Services, depicts all hospitals that are currently registered with Medicare in the United States. This layer is checked annually for updates. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4ae399a6db4944998812765397e72c5e
- Service: https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/Medicare_Hospitals/FeatureServer
- Layer: `Hospital_General_Information_B` (`esriGeometryPoint`)
- Owner: `Federal_User_Community`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
