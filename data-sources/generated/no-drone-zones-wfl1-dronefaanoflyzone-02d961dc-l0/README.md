# No Drone Zones — Drone FAA No Fly Zone

WorldWideView Rust data-source package for `arcgis.02d961dca0a6.l0`.

ArcGIS FeatureServer layer 'DroneFAANoFlyZone' from 'No Drone Zones_WFL1'. areas where drones are not allowed

- ArcGIS item: https://www.arcgis.com/home/item.html?id=02d961dca0a6405ebc2ec460c3a808f6
- Service: https://services1.arcgis.com/wmY050uFnMPcgSCc/arcgis/rest/services/No_Drone_Zones_WFL1/FeatureServer
- Layer: `DroneFAANoFlyZone` (`esriGeometryPolygon`)
- Owner: `devin.boyle`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
