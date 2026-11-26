# Roads - DCRRA — asset road

WorldWideView Rust data-source package for `arcgis.85b984587819.l22`.

ArcGIS FeatureServer layer 'asset_road' from 'Roads - DCRRA'. Roads in BC with navigation class, surface type, and traffic information.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=85b98458781943809d6805b6161e5e91
- Service: https://services1.arcgis.com/xeMpV7tU1t4KD3Ei/arcgis/rest/services/asset_road/FeatureServer
- Layer: `asset_road` (`esriGeometryPolyline`)
- Owner: `PX.DCRRA.Edit`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
