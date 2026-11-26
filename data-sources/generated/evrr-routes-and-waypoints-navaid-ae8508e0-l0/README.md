# EVRR routes and waypoints — Navaid

WorldWideView Rust data-source package for `arcgis.ae8508e046e5.l0`.

ArcGIS FeatureServer layer 'NAVAID' from 'EVRR_routes_and_waypoints'. NOTAM datas and airspaces

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ae8508e046e54a74983ca3b861d2c6ce
- Service: https://services.arcgis.com/k6qYKnqZtsY84sqK/arcgis/rest/services/EVRR_routes_and_waypoints/FeatureServer
- Layer: `NAVAID` (`esriGeometryPoint`)
- Owner: `GPetersons`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
