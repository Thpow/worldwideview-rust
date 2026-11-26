# Buckeye Water Logged Area

WorldWideView Rust data-source package for `arcgis.1e9e115f00bd.l0`.

ArcGIS FeatureServer layer 'Buckeye_WaterLogged_Area' from 'BuckeyeWaterLoggedArea'. Polygon depicting the Buckeye Waterlogged Area. As much as 30,000 acre-feet of groundwater per year is pumped by Buckeye Irrigation Company from dewatering wells located in the Buckeye Waterlogged Area to allow crops to be grown.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1e9e115f00bd44a0a737d2555a53d625
- Service: https://services3.arcgis.com/0OPQIK59PJJqLK0A/arcgis/rest/services/BuckeyeWaterLoggedArea/FeatureServer
- Layer: `Buckeye_WaterLogged_Area` (`esriGeometryPolygon`)
- Owner: `KylCenter`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
