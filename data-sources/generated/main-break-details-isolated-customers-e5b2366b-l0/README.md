# MAIN BREAK Details — Isolated Customers

WorldWideView Rust data-source package for `arcgis.e5b2366bf78f.l0`.

ArcGIS FeatureServer layer 'Isolated Customers' from 'MAIN BREAK DETAILS'. Enables water utilities to share outage information with their staff and customers.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e5b2366bf78f485ca4a3928cbcd88780
- Service: https://services.arcgis.com/p44fQSGBTnSRR4hh/arcgis/rest/services/MAIN_BREAK_DETAILS/FeatureServer
- Layer: `Isolated Customers` (`esriGeometryPoint`)
- Owner: `GIS-Department`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
