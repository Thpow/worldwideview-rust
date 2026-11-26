# USFS Region06 - Fire Closure Orders — Region6 Fire Closure Point

WorldWideView Rust data-source package for `arcgis.36c4aea0ce70.l0`.

ArcGIS FeatureServer layer 'Region6FireClosurePoint' from 'USFS Region06 - Fire Closure Orders'. Current closures on US Forest Service lands within the Pacific Northwest Region. Includes closure points, lines and polygons. Filtered to Closure Status is Active.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=36c4aea0ce7047de85f2c75c2a028e3d
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/ArcGIS/rest/services/R06_FireClosureOrders_PublicView/FeatureServer
- Layer: `Region6FireClosurePoint` (`esriGeometryPoint`)
- Owner: `Marion_County`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
