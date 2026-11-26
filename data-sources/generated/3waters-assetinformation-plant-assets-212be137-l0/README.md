# 3Waters Asset Information — Plant Assets

WorldWideView Rust data-source package for `arcgis.212be1377b31.l0`.

ArcGIS FeatureServer layer 'Plant Assets' from '3Waters_AssetInformation'. TCDC 3WATERS information

- ArcGIS item: https://www.arcgis.com/home/item.html?id=212be1377b3140f39e9e26dccb8deea5
- Service: https://services5.arcgis.com/MYtLmLEStmKgdmln/arcgis/rest/services/3Waters_AssetInformation/FeatureServer
- Layer: `Plant Assets` (`esriGeometryPoint`)
- Owner: `geospatialadmin@tcdc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
