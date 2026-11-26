# HFD Dashboard Incidents Layer — Fire Incidents

WorldWideView Rust data-source package for `arcgis.bebb9923e0b8.l0`.

ArcGIS FeatureServer layer 'Fire_Incidents' from 'HFD Dashboard Incidents Layer'. Populated by FME on 5 minute Intervals from FireCAD System

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bebb9923e0b84e3db16415e6609282e3
- Service: https://services.arcgis.com/rYz782eMbySr2srL/arcgis/rest/services/Fire_Incidents_by_coordinates/FeatureServer
- Layer: `Fire_Incidents` (`esriGeometryPoint`)
- Owner: `SSS_Coordinator`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
