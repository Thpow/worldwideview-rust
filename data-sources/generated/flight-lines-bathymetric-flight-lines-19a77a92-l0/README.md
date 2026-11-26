# Bathymetric Flight Lines

WorldWideView Rust data-source package for `arcgis.19a77a924715.l0`.

ArcGIS FeatureServer layer 'Bathymetric Flight Lines' from 'Flight Lines'. Topographic and Bathymetric flight lines from 2017 LiDAR Capture

- ArcGIS item: https://www.arcgis.com/home/item.html?id=19a77a9247154d8e9c8718e66b4d536e
- Service: https://services1.arcgis.com/toXrrFSpKBY8ezFk/arcgis/rest/services/Flight_Lines/FeatureServer
- Layer: `Bathymetric Flight Lines` (`esriGeometryPolyline`)
- Owner: `mohammedrahman`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
