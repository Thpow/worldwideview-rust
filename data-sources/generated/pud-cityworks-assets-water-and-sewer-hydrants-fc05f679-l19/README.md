# PUD Cityworks Assets Water and Sewer — Hydrants

WorldWideView Rust data-source package for `arcgis.fc05f679ed5d.l19`.

ArcGIS FeatureServer layer 'Hydrants' from 'PUD Cityworks Assets Water and Sewer'. ACCPUD Public Portal water & sanitary sewer features.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fc05f679ed5d42aa9d8aecab5cf3395c
- Service: https://services2.arcgis.com/xSEULKvB31odt3XQ/arcgis/rest/services/PUD_Cityworks_Assets_Water_and_Sewer/FeatureServer
- Layer: `Hydrants` (`esriGeometryPoint`)
- Owner: `ACC.publicutilities`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
