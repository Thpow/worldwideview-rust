# Trolley Line Path — Low-Stress Street Connections

WorldWideView Rust data-source package for `arcgis.9810f98be3a3.l0`.

ArcGIS FeatureServer layer 'Low-Stress Street Connections' from 'Trolley Line Path_WFL1'. A map showing the favored route for a future Trolley Line Path shared-use trail, as well as affected parcels and low-stress street connectors. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9810f98be3a3436889b231118530fd2e
- Service: https://services3.arcgis.com/j4iUeJBDjMxiPkVg/arcgis/rest/services/Trolley_Line_Path_WFL1/FeatureServer
- Layer: `Low-Stress Street Connections` (`esriGeometryPolyline`)
- Owner: `spage_BenningtonRPC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
