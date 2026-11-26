# windarea view — windarea

WorldWideView Rust data-source package for `arcgis.1a101535adb8.l0`.

ArcGIS FeatureServer layer 'windarea' from 'windarea_v2_view'. Tropical cyclone wind areas (sourced from the Bureau of Meterology), intersected with the Australian Tree Crop Map and summarised for potential impacts. This layer is available in the Australian Tree Crop Map: Severe Weather App, for full functionality please launch the app here: https://experience.arcgis.com/experience/d05d3a711d32406c8295b4f864c6

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1a101535adb848dd9a261af89ba71336
- Service: https://services5.arcgis.com/3foZbDxfCo9kcPwP/arcgis/rest/services/windarea_v2_view/FeatureServer
- Layer: `windarea` (`esriGeometryPolygon`)
- Owner: `AARSC_UNE`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
