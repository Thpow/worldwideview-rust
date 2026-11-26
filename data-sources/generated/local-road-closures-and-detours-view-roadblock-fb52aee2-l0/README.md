# Local Road Closures and Detours View — RoadBlock

WorldWideView Rust data-source package for `arcgis.fb52aee22cb3.l0`.

ArcGIS FeatureServer layer 'RoadBlock' from 'Local Road Closures and Detours View'. Temporary road closures, detours and road blocks are required for both planned and unplanned activities. This layer is intended to update the Comprehensive Viewer dynamically. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fb52aee22cb34347b6cd31da8974865b
- Service: https://services9.arcgis.com/AzdpqVmJ5GjGWCoI/arcgis/rest/services/Local_Road_Closures_and_Detours_View/FeatureServer
- Layer: `RoadBlock` (`esriGeometryPoint`)
- Owner: `FC.GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
