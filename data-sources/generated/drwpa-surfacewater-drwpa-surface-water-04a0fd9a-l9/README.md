# DrWPA Surface Water

WorldWideView Rust data-source package for `arcgis.04a0fd9a6fd6.l9`.

ArcGIS FeatureServer layer 'DrWPA surface water' from 'DrWPA SurfaceWater'. Drinking Water Protected Areas (DrWPA). Surface Water. Simplified to 50m.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=04a0fd9a6fd6442b9fcde8856602bacc
- Service: https://services1.arcgis.com/JZM7qJpmv7vJ0Hzx/arcgis/rest/services/DrWPA_SurfaceWater/FeatureServer
- Layer: `DrWPA surface water` (`esriGeometryPolygon`)
- Owner: `grant.mcmellin_environment`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
