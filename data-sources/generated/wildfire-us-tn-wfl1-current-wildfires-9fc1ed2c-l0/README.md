# Wildfire US TN — Current Wildfires

WorldWideView Rust data-source package for `arcgis.9fc1ed2c7b16.l0`.

ArcGIS FeatureServer layer 'Current Wildfires' from 'Wildfire_US_TN_WFL1'. Wildfires in 2022 and current wildfires in the United States, and specifically Tennessee. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9fc1ed2c7b1645abb7ae371d48029b5b
- Service: https://services1.arcgis.com/HLC8bAygObK4fhPW/arcgis/rest/services/Wildfire_US_TN_WFL1/FeatureServer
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
