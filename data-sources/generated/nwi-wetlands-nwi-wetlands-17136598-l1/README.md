# NWI_Wetlands: NWI Wetlands

WorldWideView Rust data-source package for `arcgis.171365985746.l1`.

ArcGIS FeatureServer layer 'NWI Wetlands' from 'NWI_Wetlands'. National Wetlands Inventory for Clinton County New York, Clipped and reprojected to match County data

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1713659857464a908d0bf26fd378b339
- Service: https://services3.arcgis.com/33FPYaVQYNa7sFJ5/arcgis/rest/services/NWI_Wetlands/FeatureServer
- Layer: `NWI Wetlands` (`esriGeometryPolygon`)
- Owner: `CutterL`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
