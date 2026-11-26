# Routes: Routes

WorldWideView Rust data-source package for `arcgis.cac39bef197b.l0`.

ArcGIS FeatureServer layer 'Routes' from 'Routes'. End-of-2025 Legacy Routes. Originated from GRDMS_Pub_Trial.Routes_Legacy feature class. _DEC records (secondary directions) were removed from this feature class.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cac39bef197b46be8a6e8efa46af61f3
- Service: https://services.arcgis.com/yzB9WM8W0BO3Ql7d/arcgis/rest/services/Routes_gdb/FeatureServer
- Layer: `Routes` (`esriGeometryPolyline`)
- Owner: `ColoradoDOT_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
