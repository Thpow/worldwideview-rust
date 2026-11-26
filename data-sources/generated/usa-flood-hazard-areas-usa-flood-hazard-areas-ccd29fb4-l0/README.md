# USA Flood Hazard Areas: USA_Flood_Hazard_Areas

WorldWideView Rust data-source package for `arcgis.ccd29fb4bd5e.l0`.

ArcGIS FeatureServer layer 'USA_Flood_Hazard_Areas' from 'USA Flood Hazard Areas'. This feature layer displays Flood Hazard Areas from the Flood Insurance Rate Map created by the Federal Emergency Management Agency, updated annually. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ccd29fb4bd5e4b44a2d61638829a5d7e
- Service: https://services5.arcgis.com/7weheFjxuNkGGiZi/arcgis/rest/services/USA_Flood_Hazard_Areas_view/FeatureServer
- Layer: `USA_Flood_Hazard_Areas` (`esriGeometryPolygon`)
- Owner: `esri_landscapes`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
