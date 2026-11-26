# CRT — Hurricane Tracks

WorldWideView Rust data-source package for `arcgis.935185c9777f.l48`.

ArcGIS FeatureServer layer 'Hurricane Tracks' from 'CRT Web Map_WFL1'. Visualization of data used on the CRT Hurricane Harvey report.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=935185c9777f4081a7202e3c1d83c795
- Service: https://services1.arcgis.com/qr14biwnHA6Vis6l/arcgis/rest/services/CRT_Web_Map_WFL1/FeatureServer
- Layer: `Hurricane Tracks` (`esriGeometryPolyline`)
- Owner: `CTBS2020`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
