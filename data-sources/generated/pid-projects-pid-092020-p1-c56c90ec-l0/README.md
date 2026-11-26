# PID Projects — PID 092020 P1

WorldWideView Rust data-source package for `arcgis.c56c90ece5ed.l0`.

ArcGIS FeatureServer layer 'PID_092020_P1' from 'PID Projects'. PID projects based on PID Delivery Plan (FY 20/21). Data current as of 09232020.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c56c90ece5ed45c98160a3dab555def9
- Service: https://services1.arcgis.com/8CpMUd3fdw6aXef7/arcgis/rest/services/PID_Projects/FeatureServer
- Layer: `PID_092020_P1` (`esriGeometryMultipoint`)
- Owner: `Caltrans.Planning`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
