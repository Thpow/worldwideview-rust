# Web Map Auxiliary Features — Terminus Facilities

WorldWideView Rust data-source package for `arcgis.fc60537d5c96.l1`.

ArcGIS FeatureServer layer 'TerminusFacilities' from 'WebMapAuxiliaryFeatures_gdb'. Auxiliary features to support RTD system map cartography. Not meant for download.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fc60537d5c964684a4998c3aa86127e3
- Service: https://services5.arcgis.com/1fZoXlzLW6FCIUcE/arcgis/rest/services/WebMapAuxiliaryFeatures_gdb/FeatureServer
- Layer: `TerminusFacilities` (`esriGeometryPoint`)
- Owner: `Daniel_Eisenberg_rtd_denver`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
