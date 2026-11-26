# Operations - Reports - Live - Point - USA Storm Reports (NWS/Esri) — NOAA Tornado Storm Reports

WorldWideView Rust data-source package for `arcgis.9227bacad204.l1`.

ArcGIS FeatureServer layer 'NOAA TORNADO Storm Reports (24 hours)' from 'Operations - Reports - Live - Point - USA Storm Reports (NWS/Esri)'. This layer contains continuously updated U.S. tornado, wind, hail, and 12 other storm reports from NOAA's National Weather Service Storm Prediction Center.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9227bacad2044a88bec66cd433cc77bc
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/NOAA_storm_reports_v1/FeatureServer
- Layer: `NOAA TORNADO Storm Reports (24 hours)` (`esriGeometryPoint`)
- Owner: `FEMA_Region9_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
