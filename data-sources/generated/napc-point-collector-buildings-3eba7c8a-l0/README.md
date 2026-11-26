# NAPC Point Collector — Buildings

WorldWideView Rust data-source package for `arcgis.3eba7c8a66f5.l0`.

ArcGIS FeatureServer layer 'Buildings' from 'NAPC_Point_Collector'. Coral Gables *NAPC-based Points Map for use in ESRI Collector application. Collector for ArcGIS is a mobile data collection tool used to capture accurate data in the field. Fieldworkers use web maps on mobile devices to capture and edit data.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3eba7c8a66f54e0ba651d5d9a3ff22a7
- Service: https://services1.arcgis.com/ug7Y0GY6kYE0tf0p/arcgis/rest/services/NAPC_Point_Collector/FeatureServer
- Layer: `Buildings` (`esriGeometryPoint`)
- Owner: `mhebert`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
