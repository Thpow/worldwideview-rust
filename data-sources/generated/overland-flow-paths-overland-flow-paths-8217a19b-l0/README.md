# Overland Flow Paths: Overland Flow Paths

WorldWideView Rust data-source package for `arcgis.8217a19b1079.l0`.

ArcGIS FeatureServer layer 'Overland Flow Paths' from 'Overland Flow Paths'. This dataset is derived from the Overland Flow Paths and has been dissolved to create a simplified featureclass to be used for the Auckland Councils Geomaps Data Extract output. Overland flow paths predict the natural flow of water over the ground when the stormwater network is overloaded. The OverlandFlowPaths layer is based on Auckland Council’s 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8217a19b1079402bbd026f5a869e8eed
- Service: https://services1.arcgis.com/n4yPwebTjJCmXB6W/arcgis/rest/services/Overland_Flow_Paths/FeatureServer
- Layer: `Overland Flow Paths` (`esriGeometryPolyline`)
- Owner: `OpenDataUser`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
