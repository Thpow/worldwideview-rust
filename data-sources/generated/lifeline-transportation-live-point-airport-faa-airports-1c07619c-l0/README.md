# Lifeline - Transportation - Live - Point - Airport (FAA) — Airports

WorldWideView Rust data-source package for `arcgis.1c07619c38d4.l0`.

ArcGIS FeatureServer layer 'Airports' from 'Lifeline - Transportation - Live - Point - Airport (FAA)'. Location of airport as as provided by the Homeland Infrastructure Foundation-Level Data (HIFLD) database. Data filtered to FEMA Region 6 states. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1c07619c38d44967a2456e0c5ecef897
- Service: https://services6.arcgis.com/ssFJjBXIUyZDrSYZ/arcgis/rest/services/US_Airport/FeatureServer
- Layer: `Airports` (`esriGeometryPoint`)
- Owner: `FEMA_Region_6_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
