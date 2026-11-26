# Current Wildfires

WorldWideView Rust data-source package for `arcgis.e70a5705a1e3.l0`.

ArcGIS FeatureServer layer 'Current_Wildfires' from 'Current_Wildfires'. Current wildfire of chicken and turkeyfeather as of: July 16th 2025

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e70a5705a1e34cb5a336c3bb0e748395
- Service: https://services1.arcgis.com/yuDfGMaoVTcDkkTj/arcgis/rest/services/Current_Wildfires/FeatureServer
- Layer: `Current_Wildfires` (`esriGeometryPolygon`)
- Owner: `admin_nmdhsem`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
