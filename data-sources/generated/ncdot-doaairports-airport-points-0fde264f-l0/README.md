# NCDOT DOAAirports — Airport Points

WorldWideView Rust data-source package for `arcgis.0fde264f76d5.l0`.

ArcGIS FeatureServer layer 'Airport Points' from 'NCDOT_DOAAirports'. NCDOT Division of Aviation Airports.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0fde264f76d5495fbe6f00f294620e32
- Service: https://services.arcgis.com/NuWFvHYDMVmmxMeM/arcgis/rest/services/NCDOT_DOAAirports/FeatureServer
- Layer: `Airport Points` (`esriGeometryPoint`)
- Owner: `Aviation.NCDOT.GOV`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
