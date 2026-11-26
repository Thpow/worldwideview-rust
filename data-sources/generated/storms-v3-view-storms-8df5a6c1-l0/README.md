# storms view — storms

WorldWideView Rust data-source package for `arcgis.8df5a6c1dfe2.l0`.

ArcGIS FeatureServer layer 'storms' from 'storms_v3 view'. Detected severe thunderstorm cells (sourced from the Bureau of Meterology), intersected with the Australian Tree Crop Map and summarised for potential impacts. This layer is available in the Australian Tree Crop Map: Severe Weather App, for full functionality please launch the app here: https://experience.arcgis.com/experience/d05d3a711d32406c8295b

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8df5a6c1dfe2467e95502861d64f551b
- Service: https://services5.arcgis.com/3foZbDxfCo9kcPwP/arcgis/rest/services/storms_v3_view/FeatureServer
- Layer: `storms` (`esriGeometryPolygon`)
- Owner: `AARSC_UNE`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
