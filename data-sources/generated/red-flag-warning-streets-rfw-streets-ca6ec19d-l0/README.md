# Red FLag Warning Streets — RFW Streets

WorldWideView Rust data-source package for `arcgis.ca6ec19d7a52.l0`.

ArcGIS FeatureServer layer 'RFW_Streets' from 'Red FLag Warning Streets'. Streets that have restricted parking during severe fire weather conditions. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ca6ec19d7a524582b615387d4b6758e3
- Service: https://services5.arcgis.com/7nsPwEMP38bSkCjy/arcgis/rest/services/RFW_Streets/FeatureServer
- Layer: `RFW_Streets` (`esriGeometryPolyline`)
- Owner: `JamesZ@LAFD`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
