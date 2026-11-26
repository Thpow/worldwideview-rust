# Environment Agency — Eng Current Flood Temp

WorldWideView Rust data-source package for `arcgis.398dbf650530.l0`.

ArcGIS FeatureServer layer 'EngCurrentFloodTemp' from 'Environment Agency: England Flood Areas with Current Severity'. Live Flood Alerts, for England, retrieved from the Environment Agency Flood Monitoring API every 60 mins

- ArcGIS item: https://www.arcgis.com/home/item.html?id=398dbf6505304bd2a681f90de226a085
- Service: https://services-eu1.arcgis.com/HmXX14BUtsRH0WH5/arcgis/rest/services/Environment_Agency_England_Flood_Areas_with_Current_Severity_view/FeatureServer
- Layer: `EngCurrentFloodTemp` (`esriGeometryPolygon`)
- Owner: `GIS_IM_Team`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
