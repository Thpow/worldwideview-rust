# Kilauea Hazard Zones — Fire Stations

WorldWideView Rust data-source package for `arcgis.28f5c7c4fc76.l0`.

ArcGIS FeatureServer layer 'Fire Stations' from 'Kilauea Hazard Zones_WFL1'. Depicts the various types of hazardous zones produced by the shield volcano, Kilauea on the Island of Hawaii 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=28f5c7c4fc76441a997ef498e95b1a92
- Service: https://services.arcgis.com/EEOLw7FvbUFCdg7T/arcgis/rest/services/Kilauea_Hazard_Zones_WFL1/FeatureServer
- Layer: `Fire Stations` (`esriGeometryPoint`)
- Owner: `B00736057_GIS_Core`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
