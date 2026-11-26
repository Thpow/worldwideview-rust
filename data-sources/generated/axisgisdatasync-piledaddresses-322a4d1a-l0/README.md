# Axis GIS Data Sync — Piled Addresses

WorldWideView Rust data-source package for `arcgis.322a4d1a74b5.l0`.

ArcGIS FeatureServer layer 'PiledAddresses' from 'AxisGISDataSync'. Data hosted in AxisGIS and synchronized to AGOL

- ArcGIS item: https://www.arcgis.com/home/item.html?id=322a4d1a74b546d9874a0f1579db9a43
- Service: https://services5.arcgis.com/lxjwLyi2Sx6yHvMJ/arcgis/rest/services/AxisGISDataSync/FeatureServer
- Layer: `PiledAddresses` (`esriGeometryPoint`)
- Owner: `CAI_WestportCT`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
