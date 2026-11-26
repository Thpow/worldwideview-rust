# SEAS Storymap — UM Locations

WorldWideView Rust data-source package for `arcgis.d991ebabc768.l0`.

ArcGIS FeatureServer layer 'UM_Locations' from 'SEAS_Storymap_Web_Map_WFL1'. The web map used to support the SEAS Storymap. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d991ebabc7684b088be6d0b2a0d1d897
- Service: https://services1.arcgis.com/4ezfu5dIwH83BUNL/arcgis/rest/services/SEAS_Storymap_Web_Map_WFL1/FeatureServer
- Layer: `UM_Locations` (`esriGeometryPoint`)
- Owner: `jtallant_umich`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
