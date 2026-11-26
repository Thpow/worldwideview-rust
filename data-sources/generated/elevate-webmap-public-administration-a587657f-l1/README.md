# Elevate Webmap — Public Administration

WorldWideView Rust data-source package for `arcgis.a587657fc393.l1`.

ArcGIS FeatureServer layer 'Public_Administration' from 'Elevate_Webmap'. The "Elevate Market Finder" is a multilayered geospatial database that helps business owners make data-driven decisions to develop their business plan.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a587657fc393412b9f074687dd1891e8
- Service: https://services1.arcgis.com/hiovbjLDyGQZm4LO/arcgis/rest/services/Elevate_Webmap/FeatureServer
- Layer: `Public_Administration` (`esriGeometryPoint`)
- Owner: `rudy88`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
