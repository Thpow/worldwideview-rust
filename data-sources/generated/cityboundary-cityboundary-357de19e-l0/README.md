# City Boundary (GIS Service Center)

WorldWideView Rust data-source package for `arcgis.357de19e02e0.l0`.

ArcGIS FeatureServer layer 'CityBoundary' from 'CityBoundary'. REQUIRED: A summary of the intentions with which the data set was developed.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=357de19e02e04c0f8e32e8795b163ddc
- Service: https://services2.arcgis.com/w657bnjzrjguNyOy/arcgis/rest/services/CityBoundary/FeatureServer
- Layer: `CityBoundary` (`esriGeometryPolygon`)
- Owner: `GISServiceCenter`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
