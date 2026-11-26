# ferry Waypoint

WorldWideView Rust data-source package for `arcgis.6dc5ac03020d.l19`.

ArcGIS FeatureServer layer 'ferryWaypoint' from 'FTRP 07 14 2024_WFL1'. San Francisco Bay Region Ferry Traffic Routing Protocol with Richmond routes added.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6dc5ac03020d43d7b8026b662bf7361d
- Service: https://services6.arcgis.com/7J7xKhWzm5wnlQir/arcgis/rest/services/FTRP_07_14_2024_WFL1/FeatureServer
- Layer: `ferryWaypoint` (`esriGeometryPoint`)
- Owner: `Scotthumphrey`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
