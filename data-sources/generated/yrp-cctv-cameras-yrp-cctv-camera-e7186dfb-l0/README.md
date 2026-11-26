# YRP CCTV Cameras — YRP CCTV Camera

WorldWideView Rust data-source package for `arcgis.e7186dfbbc46.l0`.

ArcGIS FeatureServer layer 'YRP CCTV Camera' from 'YRP CCTV Cameras'. This point dataset includes all York Regional Police CCTV Cameras as of the launch date in April 2024.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e7186dfbbc464b628f203a4fb8b79748
- Service: https://services8.arcgis.com/lYI034SQcOoxRCR7/arcgis/rest/services/YRP_CCTV_Cameras/FeatureServer
- Layer: `YRP CCTV Camera` (`esriGeometryPoint`)
- Owner: `YRP_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
