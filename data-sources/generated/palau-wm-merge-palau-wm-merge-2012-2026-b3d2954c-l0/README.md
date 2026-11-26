# Palau WM Merge

WorldWideView Rust data-source package for `arcgis.b3d2954c0d49.l0`.

ArcGIS FeatureServer layer 'Palau_WM_Merge_2012_2026' from 'Palau_WM_Merge'. Polygons representing wildfire burn scars on a number of Pacific Islands. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b3d2954c0d494c7eb922980eb972b302
- Service: https://services6.arcgis.com/7hTZShp5nVZINCvl/arcgis/rest/services/Palau_WM_Merge_2024/FeatureServer
- Layer: `Palau_WM_Merge_2012_2026` (`esriGeometryPolygon`)
- Owner: `firetracking_HWMO`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
