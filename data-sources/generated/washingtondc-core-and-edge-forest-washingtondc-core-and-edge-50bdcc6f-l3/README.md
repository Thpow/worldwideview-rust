# Washington DC Core and Edge Forest — Washington DC Core and Edge

WorldWideView Rust data-source package for `arcgis.50bdcc6fe076.l36`.

ArcGIS FeatureServer layer 'WashingtonDC_Core_and_Edge' from 'WashingtonDC_Core_and_Edge_Forest'. This layer displays the core and edge forests related to the Urban Forest Patch Viewer app. The app displays these forests for Washington, D.C.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=50bdcc6fe07644aabeba824fb2539c49
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/arcgis/rest/services/WashingtonDC_Core_and_Edge/FeatureServer
- Layer: `WashingtonDC_Core_and_Edge` (`esriGeometryPolygon`)
- Owner: `USFSNorthResearchStation`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
