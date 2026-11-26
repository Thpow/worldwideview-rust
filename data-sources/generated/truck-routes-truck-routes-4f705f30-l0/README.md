# Truck Routes: Truck Routes

WorldWideView Rust data-source package for `arcgis.4f705f309788.l0`.

ArcGIS FeatureServer layer 'Truck Routes' from 'Truck Routes'. Single line representation of truck routes within the Halifax Regional Municipality, derived from the Street Centrelines dataset and segmentation.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4f705f3097884e70a685a8d07463abcc
- Service: https://services2.arcgis.com/11XBiaBYA9Ep0yNJ/arcgis/rest/services/Truck_Routes/FeatureServer
- Layer: `Truck Routes` (`esriGeometryPolyline`)
- Owner: `opendata_HRM`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
