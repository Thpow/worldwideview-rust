# HawkesBay Flood Extent Observations

WorldWideView Rust data-source package for `arcgis.674a0badb228.l0`.

ArcGIS FeatureServer layer 'HawkesBay_FloodExtentObservations' from 'Flood_Extent_Observations_gdb'. This layer indicates the extent of major weather event flooding from analysis based on information such as photographs, videos, satellite photos, local council building inspection information and ground contours. The extents have been prepared based on the best information available to the councils and may be subject to change at any time as new in

- ArcGIS item: https://www.arcgis.com/home/item.html?id=674a0badb22848c7a1af09159d8bcd26
- Service: https://services1.arcgis.com/hWByVnSkh6ElzHkf/arcgis/rest/services/Flood_Extent_Observations_gdb/FeatureServer
- Layer: `HawkesBay_FloodExtentObservations` (`esriGeometryPolygon`)
- Owner: `HBRC_GISAdmin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
