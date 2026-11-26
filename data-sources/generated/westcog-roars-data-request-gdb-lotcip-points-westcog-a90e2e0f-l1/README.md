# WestCOG ROARs Data Request — Lotcip Points westCOG

WorldWideView Rust data-source package for `arcgis.a90e2e0f3ac1.l1`.

ArcGIS FeatureServer layer 'LOTCIP_Points_westCOG' from 'WestCOG_ROARs_Data_Request_gdb'. From WestCOG, June 2022

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a90e2e0f3ac1471faa5d28721d584aa7
- Service: https://services1.arcgis.com/6ItOFXGFmdtfeOZb/arcgis/rest/services/WestCOG_ROARs_Data_Request_gdb/FeatureServer
- Layer: `LOTCIP_Points_westCOG` (`esriGeometryPoint`)
- Owner: `CIRCA_uconn`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
