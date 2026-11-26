# 2023 CPO Projects

WorldWideView Rust data-source package for `arcgis.cc7f975925f9.l0`.

ArcGIS FeatureServer layer 'CPO_Projects' from '2023_CPO_Projects'. ODOT Geometronics 2023 Mobile Lidar Projects (Cyclone Pegasus Office)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cc7f975925f940678c320d871c9e50bb
- Service: https://services.arcgis.com/uUvqNMGPm7axC2dD/arcgis/rest/services/2023_CPO_Projects/FeatureServer
- Layer: `CPO_Projects` (`esriGeometryPolygon`)
- Owner: `david.moehl_ODOT`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
