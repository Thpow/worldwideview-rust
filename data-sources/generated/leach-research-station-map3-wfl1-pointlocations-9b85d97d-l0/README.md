# Leach Research Station Map3 — Point Locations (cryan HFandG)

WorldWideView Rust data-source package for `arcgis.9b85d97d9ca9.l0`.

ArcGIS FeatureServer layer 'PointLocations' from 'Leach Research Station Map3_WFL1'. Map showing roads, buildings and fencing for the research station. This is the main file for all the infrastrucure at the research station, and is not saved in the Holden GIS Drive. DO NOT DELETE.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9b85d97d9ca94d5f896d33d63d152016
- Service: https://services5.arcgis.com/x1jg9QWjgt5vXEop/arcgis/rest/services/Leach_Research_Station_Map3_WFL1/FeatureServer
- Layer: `PointLocations` (`esriGeometryPoint`)
- Owner: `cryan_HFandG`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
