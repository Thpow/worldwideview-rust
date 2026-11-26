# Part 8 PublicView — Part 8 Data

WorldWideView Rust data-source package for `arcgis.a717f8525f20.l1`.

ArcGIS FeatureServer layer 'Part 8 Data' from 'Part 8 PublicView'. Local authorities must give public notice, under Part 8 of the planning laws, when they propose to build housing, roads, bridges, tunnels, fire stations, libraries or public swimming pools. You can have an input into the proposal through consultation.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a717f8525f204cd9bbb3ac22233ac553
- Service: https://services-eu1.arcgis.com/1cOXMgl48vVRhreT/arcgis/rest/services/Part_8_PublicView/FeatureServer
- Layer: `Part 8 Data` (`esriGeometryPolygon`)
- Owner: `pti-algo-dmin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
