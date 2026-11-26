# Gulf AIS Monthly Vessel Traffic 2024 — Gulf Clip US Vessel Traffic 2024 01

WorldWideView Rust data-source package for `arcgis.a22043ffee12.l0`.

ArcGIS FeatureServer layer 'Gulf_Clip_US_Vessel_Traffic_2024_01' from 'Gulf AIS Monthly Vessel Traffic 2024'. Generalized AIS tracks of US vessel traffic in 2021. AIS tracks have been clipped to the CETACEAN study boundary.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a22043ffee1249ce9b4b5f0ad392ca5a
- Service: https://services6.arcgis.com/2DGR1sZBUvcPcd8Z/arcgis/rest/services/2024AIS_gdb/FeatureServer
- Layer: `Gulf_Clip_US_Vessel_Traffic_2024_01` (`esriGeometryPolyline`)
- Owner: `GCOOS_Admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
