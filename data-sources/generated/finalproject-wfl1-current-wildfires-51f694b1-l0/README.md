# Final Project — Current Wildfires

WorldWideView Rust data-source package for `arcgis.51f694b17c64.l0`.

ArcGIS FeatureServer layer 'Current Wildfires' from 'FinalProject_WFL1'. Wildfires in 2022 and current wildfires in the United States, and specifically Tennessee. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=51f694b17c6444adb553dfd75e4a962c
- Service: https://services1.arcgis.com/HLC8bAygObK4fhPW/arcgis/rest/services/FinalProject_WFL1/FeatureServer
- Layer: `Current Wildfires` (`esriGeometryPoint`)
- Owner: `kash1_myUTK`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
