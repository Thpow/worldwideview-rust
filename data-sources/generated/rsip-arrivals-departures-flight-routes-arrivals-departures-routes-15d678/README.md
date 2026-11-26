# RSIP - Arrivals & Departures Flight Routes — Arrivals Departures Routes

WorldWideView Rust data-source package for `arcgis.15d678ca7109.l0`.

ArcGIS FeatureServer layer 'Arrivals_Departures_Routes' from 'RSIP - Arrivals & Departures Flight Routes'. This is a line based feature layer displaying the flight arrival and departure routes of both O'Hare and Midway International Airports for a year. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=15d678ca7109482bb6fb6bd17b2ac1d5
- Service: https://services9.arcgis.com/R03h3Eye4i9N1jwC/arcgis/rest/services/Arrivals_Departures_Routes/FeatureServer
- Layer: `Arrivals_Departures_Routes` (`esriGeometryPolyline`)
- Owner: `Joseph.McHugh`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
