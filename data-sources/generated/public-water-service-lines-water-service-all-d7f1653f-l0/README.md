# Public Water Service Lines — WATER Service ALL

WorldWideView Rust data-source package for `arcgis.d7f1653f2d95.l0`.

ArcGIS FeatureServer layer 'WATER_SERVICE_ALL' from 'Public Water Service Lines'. Indicates existence and approximate location of the Water Services. For use in the UEP Data Viewer.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d7f1653f2d95414e88af1b60ddfecdbd
- Service: https://services1.arcgis.com/AVP60cs0Q9PEA8rH/arcgis/rest/services/Public_Water_Service_Lines/FeatureServer
- Layer: `WATER_SERVICE_ALL` (`esriGeometryPolyline`)
- Owner: `calgary.ca`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
