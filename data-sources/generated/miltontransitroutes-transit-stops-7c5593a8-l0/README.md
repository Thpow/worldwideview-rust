# Milton Transit Routes — Transit STOPS

WorldWideView Rust data-source package for `arcgis.7c5593a83cb2.l0`.

ArcGIS FeatureServer layer 'TRANSIT STOPS' from 'MiltonTransitRoutes'. Milton transit stops and routes created based of GTFS feed

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7c5593a83cb2416abe98fefa4cc012e7
- Service: https://services6.arcgis.com/FAgEZRLybpkpIX4O/arcgis/rest/services/MiltonTransitRoutes/FeatureServer
- Layer: `TRANSIT STOPS` (`esriGeometryPoint`)
- Owner: `Milton_Maps`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
