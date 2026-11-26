# Emergency Animal Shelter (Public) — Emergency Shelters

WorldWideView Rust data-source package for `arcgis.3d6738b500f0.l0`.

ArcGIS FeatureServer layer 'Emergency Shelters' from 'Emergency Animal Shelter (Public)'. Current Emergency Animal Shelters open due to active event.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3d6738b500f0488297416bb6dafc30e9
- Service: https://services1.arcgis.com/P5Mv5GY5S66M8Z1Q/arcgis/rest/services/Emergency_Animal_Shelter_(public)/FeatureServer
- Layer: `Emergency Shelters` (`esriGeometryPoint`)
- Owner: `eocgisfc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
