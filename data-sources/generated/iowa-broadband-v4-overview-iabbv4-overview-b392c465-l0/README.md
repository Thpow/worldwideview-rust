# Iowa Broadband (Overview) — iabbv4 overview

WorldWideView Rust data-source package for `arcgis.b392c46525c1.l0`.

ArcGIS FeatureServer layer 'iabbv4_overview' from 'Iowa Broadband V4 (Overview)'. Iowa Broadband Version 4 Overview Feature Layer. Blocks dissolved on county and tier to reduce # of geometries. No detailed information.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b392c46525c14773ab54da1cf7811eaf
- Service: https://services.arcgis.com/vPD5PVLI6sfkZ5E4/arcgis/rest/services/iabbv4_overview/FeatureServer
- Layer: `iabbv4_overview` (`esriGeometryPolygon`)
- Owner: `pwilkebrown_iowa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
