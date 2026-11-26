# Waypoint — Visual reporting point

WorldWideView Rust data-source package for `arcgis.13508050799b.l2`.

ArcGIS FeatureServer layer 'Visual reporting point' from 'Waypoint'. Waypoints within the Dutch FIR.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=13508050799b4c85b0e7b7d00de77a85
- Service: https://services-eu1.arcgis.com/OtUwzhpKSdeXgRIB/arcgis/rest/services/Waypoints_data/FeatureServer
- Layer: `Visual reporting point` (`esriGeometryPoint`)
- Owner: `LVNL_algemeen`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
